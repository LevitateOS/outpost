//! Private line protocol between the compositor and its remote desktop service.
//!
//! The compositor spawns the service and hands it one socket and one shared
//! frame, so no other process can reach either end. Pixels travel in the shared
//! frame; every message is one bounded line of text.
use std::{collections::BTreeSet, fmt::Write as _};

/// Descriptor numbers the service inherits.
pub const SOCKET_FD: i32 = 3;
pub const FRAME_FD: i32 = 4;
pub const ALLOW_FILE: &str = "remote-desktop.allow";
pub const MAX_LINE: usize = 1024 * 1024;
const MAX_CURSOR_SIDE: u32 = 256;
const MAX_RECTS: usize = 64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn fits(&self, width: u32, height: u32) -> bool {
        self.width > 0
            && self.height > 0
            && self.x.checked_add(self.width).is_some_and(|x| x <= width)
            && self.y.checked_add(self.height).is_some_and(|y| y <= height)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursorImage {
    pub width: u32,
    pub height: u32,
    pub hot_x: i32,
    pub hot_y: i32,
    /// Tightly packed premultiplied BGRA.
    pub pixels: Vec<u8>,
}

/// Compositor to service.
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    /// These parts of the shared frame are new. The compositor does not write
    /// to the frame again until the service answers `Request::FrameDone`.
    Frame(Vec<Rect>),
    Cursor {
        x: i32,
        y: i32,
    },
    CursorHidden,
    CursorImage(CursorImage),
}

/// Service to compositor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    Start,
    Stop,
    FrameDone,
    /// Position as a fraction of the output.
    Motion {
        x: f64,
        y: f64,
    },
    Button {
        code: u32,
        pressed: bool,
    },
    /// Linux evdev key code.
    Key {
        code: u32,
        pressed: bool,
    },
    /// 1/120ths of a wheel notch.
    Wheel {
        x: i32,
        y: i32,
    },
    Scroll {
        x: f64,
        y: f64,
    },
}

impl Update {
    pub fn encode(&self) -> String {
        match self {
            Self::Frame(rects) => {
                let mut line = "frame".to_owned();
                for r in rects {
                    let _ = write!(line, " {} {} {} {}", r.x, r.y, r.width, r.height);
                }
                line.push('\n');
                line
            }
            Self::Cursor { x, y } => format!("cursor {x} {y}\n"),
            Self::CursorHidden => "cursor-hidden\n".to_owned(),
            Self::CursorImage(image) => {
                let mut line = format!(
                    "cursor-image {} {} {} {} ",
                    image.width, image.height, image.hot_x, image.hot_y
                );
                for byte in &image.pixels {
                    let _ = write!(line, "{byte:02x}");
                }
                line.push('\n');
                line
            }
        }
    }

    pub fn parse(line: &str) -> Option<Self> {
        let mut words = line.split_ascii_whitespace();
        let update = match words.next()? {
            "frame" => {
                let numbers = words
                    .by_ref()
                    .map(|word| word.parse().ok())
                    .collect::<Option<Vec<u32>>>()?;
                let (rects, rest) = numbers.as_chunks::<4>();
                if rects.is_empty() || !rest.is_empty() || rects.len() > MAX_RECTS {
                    return None;
                }
                Self::Frame(
                    rects
                        .iter()
                        .map(|&[x, y, width, height]| Rect {
                            x,
                            y,
                            width,
                            height,
                        })
                        .collect(),
                )
            }
            "cursor" => Self::Cursor {
                x: words.next()?.parse().ok()?,
                y: words.next()?.parse().ok()?,
            },
            "cursor-hidden" => Self::CursorHidden,
            "cursor-image" => {
                let width = words.next()?.parse().ok()?;
                let height = words.next()?.parse().ok()?;
                let hot_x = words.next()?.parse().ok()?;
                let hot_y = words.next()?.parse().ok()?;
                let hex = words.next()?.as_bytes();
                if !(1..=MAX_CURSOR_SIDE).contains(&width)
                    || !(1..=MAX_CURSOR_SIDE).contains(&height)
                    || hex.len() != (width * height * 8) as usize
                {
                    return None;
                }
                let pixels = hex
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| {
                        let digit = |b: u8| char::from(b).to_digit(16);
                        Some((digit(pair[0])? * 16 + digit(pair[1])?) as u8)
                    })
                    .collect::<Option<Vec<_>>>()?;
                Self::CursorImage(CursorImage {
                    width,
                    height,
                    hot_x,
                    hot_y,
                    pixels,
                })
            }
            _ => return None,
        };
        words.next().is_none().then_some(update)
    }
}

impl Request {
    pub fn encode(&self) -> String {
        match self {
            Self::Start => "start\n".to_owned(),
            Self::Stop => "stop\n".to_owned(),
            Self::FrameDone => "frame-done\n".to_owned(),
            Self::Motion { x, y } => format!("motion {x} {y}\n"),
            Self::Button { code, pressed } => format!("button {code} {}\n", u8::from(*pressed)),
            Self::Key { code, pressed } => format!("key {code} {}\n", u8::from(*pressed)),
            Self::Wheel { x, y } => format!("wheel {x} {y}\n"),
            Self::Scroll { x, y } => format!("scroll {x} {y}\n"),
        }
    }

    /// Rejects anything outside the ranges real devices produce.
    pub fn parse(line: &str) -> Option<Self> {
        let mut words = line.split_ascii_whitespace();
        let name = words.next()?;
        let mut word = || words.next();
        let request = match name {
            "start" => Self::Start,
            "stop" => Self::Stop,
            "frame-done" => Self::FrameDone,
            "motion" => Self::Motion {
                x: number(word()?, 0.0, 1.0)?,
                y: number(word()?, 0.0, 1.0)?,
            },
            "button" => Self::Button {
                code: word()?
                    .parse()
                    .ok()
                    .filter(|c| (0x110..=0x117).contains(c))?,
                pressed: flag(word()?)?,
            },
            "key" => Self::Key {
                code: word()?.parse().ok().filter(|c| (1..=0x2ff).contains(c))?,
                pressed: flag(word()?)?,
            },
            "wheel" => Self::Wheel {
                x: word()?
                    .parse()
                    .ok()
                    .filter(|v| (-12_000..=12_000).contains(v))?,
                y: word()?
                    .parse()
                    .ok()
                    .filter(|v| (-12_000..=12_000).contains(v))?,
            },
            "scroll" => Self::Scroll {
                x: number(word()?, -10_000.0, 10_000.0)?,
                y: number(word()?, -10_000.0, 10_000.0)?,
            },
            _ => return None,
        };
        words.next().is_none().then_some(request)
    }
}

fn number(word: &str, low: f64, high: f64) -> Option<f64> {
    word.parse()
        .ok()
        .filter(|value: &f64| (low..=high).contains(value))
}

fn flag(word: &str) -> Option<bool> {
    match word {
        "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

/// Reassembles lines from a stream socket.
#[derive(Default)]
pub struct Lines {
    buffer: Vec<u8>,
}

impl Lines {
    /// Returns the completed lines, or `None` when the peer broke the framing.
    pub fn push(&mut self, bytes: &[u8]) -> Option<Vec<String>> {
        self.buffer.extend_from_slice(bytes);
        let Some(end) = self.buffer.iter().rposition(|byte| *byte == b'\n') else {
            return (self.buffer.len() <= MAX_LINE).then(Vec::new);
        };
        let rest = self.buffer.split_off(end + 1);
        let complete = std::mem::replace(&mut self.buffer, rest);
        let text = String::from_utf8(complete).ok()?;
        Some(text.lines().map(str::to_owned).collect())
    }
}

/// Application IDs the person allows to see and control the desktop.
/// No file, or a file without IDs, keeps remote desktop off.
pub fn allowed_applications(contents: &str) -> BTreeSet<String> {
    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_round_trip() {
        let rect = Rect {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        };
        for update in [
            Update::Frame(vec![rect, rect]),
            Update::Cursor { x: -4, y: 9 },
            Update::CursorHidden,
            Update::CursorImage(CursorImage {
                width: 2,
                height: 1,
                hot_x: 1,
                hot_y: 0,
                pixels: vec![0, 1, 2, 255, 16, 32, 64, 128],
            }),
        ] {
            let line = update.encode();
            assert!(line.ends_with('\n'));
            assert_eq!(Update::parse(&line), Some(update));
        }
    }

    #[test]
    fn requests_round_trip() {
        for request in [
            Request::Start,
            Request::Stop,
            Request::FrameDone,
            Request::Motion { x: 0.25, y: 1.0 },
            Request::Button {
                code: 0x110,
                pressed: true,
            },
            Request::Key {
                code: 30,
                pressed: false,
            },
            Request::Wheel { x: 0, y: -120 },
            Request::Scroll { x: 1.5, y: -2.0 },
        ] {
            assert_eq!(Request::parse(&request.encode()), Some(request));
        }
    }

    #[test]
    fn malformed_messages_are_rejected() {
        for line in [
            "",
            "motion 1.1 0",
            "motion NaN 0",
            "button 30 1",
            "key 0 1",
            "key 30 2",
            "key 30 1 1",
            "wheel 99999999 0",
            "reboot",
        ] {
            assert_eq!(Request::parse(line), None, "{line}");
        }
        for line in [
            "frame",
            "frame 1 2 3",
            "frame 1 2 3 -4",
            "cursor 1",
            "cursor-image 1 1 0 0 00",
            "cursor-image 999 1 0 0 00",
            "cursor-image 1 1 0 0 zz000000",
        ] {
            assert_eq!(Update::parse(line), None, "{line}");
        }
    }

    #[test]
    fn rectangles_stay_inside_the_frame() {
        let rect = |x, width| Rect {
            x,
            y: 0,
            width,
            height: 1,
        };
        assert!(rect(0, 10).fits(10, 1));
        assert!(!rect(1, 10).fits(10, 1));
        assert!(!rect(0, 0).fits(10, 1));
        assert!(!rect(u32::MAX, 2).fits(10, 1));
    }

    #[test]
    fn lines_survive_any_split() {
        let mut lines = Lines::default();
        assert_eq!(lines.push(b"sta"), Some(vec![]));
        assert_eq!(
            lines.push(b"rt\nstop\nfra"),
            Some(vec!["start".to_owned(), "stop".to_owned()])
        );
        assert_eq!(
            lines.push(b"me-done\n"),
            Some(vec!["frame-done".to_owned()])
        );
        assert_eq!(lines.push(&vec![b'x'; MAX_LINE + 1]), None);
    }

    #[test]
    fn remote_desktop_is_off_without_an_application() {
        assert!(allowed_applications("").is_empty());
        assert!(allowed_applications("# org.example.App\n\n").is_empty());
        assert_eq!(
            allowed_applications(" org.kde.krdpserver \n")
                .into_iter()
                .collect::<Vec<_>>(),
            ["org.kde.krdpserver"]
        );
    }
}
