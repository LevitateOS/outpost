use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

#[derive(Clone, Copy, PartialEq)]
pub enum AudioCue {
    PowerBumper,
    Bumper,
    Flipper,
    Launch,
    Drain,
    Switch,
    Ratchet,
    Kicker,
    Signal,
    Shield,
    Multiball,
    Skylink,
    PowerUp,
    Servo,
}

const SKYLINK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/skylink.wav"));
const POWER_UP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power-up.wav"));
const SERVO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/servo.wav"));
const BUMPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bumper.wav"));
const FLIPPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/flipper.wav"));
const LAUNCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/launch.wav"));
const DRAIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/drain.wav"));
const RATCHET: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/ratchet.wav"));
const SWITCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/switch.wav"));
const KICKER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kicker.wav"));
const SHIELD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shield.wav"));
const MULTIBALL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/multiball.wav"));
const SIGNAL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/signal.wav"));

#[derive(Clone, Copy)]
struct Voice {
    samples: &'static [u8],
    index: usize,
    pan: f32,
}
impl Voice {
    fn new(cue: AudioCue, pan: f32) -> Self {
        let wave = match cue {
            AudioCue::PowerBumper => {
                include_bytes!(concat!(env!("OUT_DIR"), "/power-pop.wav")).as_slice()
            }
            AudioCue::Bumper => BUMPER,
            AudioCue::Flipper => FLIPPER,
            AudioCue::Launch => LAUNCH,
            AudioCue::Drain => DRAIN,
            AudioCue::Switch => SWITCH,
            AudioCue::Ratchet => RATCHET,
            AudioCue::Kicker => KICKER,
            AudioCue::Signal => SIGNAL,
            AudioCue::Skylink => SKYLINK,
            AudioCue::PowerUp => POWER_UP,
            AudioCue::Servo => SERVO,
            AudioCue::Shield => SHIELD,
            AudioCue::Multiball => MULTIBALL,
        };
        Self {
            samples: &wave[44..],
            index: 0,
            pan: pan.clamp(-1., 1.) * 0.72,
        }
    }
}
const FRAMES: usize = 441;
// A single ALSA stream avoids starting one process per impact. Leave
// headroom for simultaneous hits and compress peaks without wrapping.
fn mix(voices: &mut Vec<Voice>, out: &mut [u8; FRAMES * 4]) {
    let mut stereo = [[0.; 2]; FRAMES];
    for voice in voices.iter_mut() {
        let gains = [(1. - voice.pan).sqrt(), (1. + voice.pan).sqrt()];
        for frame in &mut stereo {
            let Some(s) = voice.samples.get(voice.index..voice.index + 2) else {
                break;
            };
            let a = i16::from_le_bytes([s[0], s[1]]) as f32;
            voice.index += 2;
            for side in 0..2 {
                frame[side] += a * gains[side];
            }
        }
    }
    voices.retain(|v| v.index < v.samples.len());
    for (sample, bytes) in stereo.iter().flatten().zip(out.as_chunks_mut::<2>().0) {
        let v = sample / (1. + sample.abs() / 32767.);
        bytes.copy_from_slice(&(v as i16).to_le_bytes());
    }
}

pub struct Audio {
    player: PathBuf,
    available: Arc<AtomicBool>,
    send: std::sync::mpsc::SyncSender<Voice>,
}
impl Default for Audio {
    fn default() -> Self {
        Self::from_player(PathBuf::from("aplay"))
    }
}
impl Audio {
    #[cfg(test)]
    fn with_player(player: impl AsRef<Path>) -> Self {
        Self::from_player(player.as_ref().to_owned())
    }
    fn from_player(player: PathBuf) -> Self {
        let (send, rx) = std::sync::mpsc::sync_channel::<Voice>(40);
        let available = Arc::new(AtomicBool::new(probe(&player)));
        let exe = player.clone();
        let status = available.clone();
        if status.load(Ordering::Relaxed) {
            thread::spawn(move || {
                while let Ok(first) = rx.recv() {
                    let Ok(mut child) = Command::new(&exe)
                        .args([
                            "-q",
                            "-t",
                            "raw",
                            "-f",
                            "S16_LE",
                            "-r",
                            "44100",
                            "-c",
                            "2",
                            "--buffer-time=50000",
                            "--period-time=10000",
                            "-",
                        ])
                        .stdin(Stdio::piped())
                        .stdout(Stdio::null())
                        .spawn()
                    else {
                        break;
                    };
                    let mut input = child.stdin.take().unwrap();
                    let mut voices = vec![first];
                    let mut idle = 0;
                    let mut pcm = [0; FRAMES * 4];
                    while idle < 80 {
                        for event in rx.try_iter() {
                            if voices.len() >= 16 {
                                voices.remove(0);
                            }
                            voices.push(event);
                        }
                        if voices.is_empty() {
                            idle += 1;
                        } else {
                            idle = 0;
                        }
                        mix(&mut voices, &mut pcm);
                        if input.write_all(&pcm).is_err() {
                            break;
                        }
                    }
                    drop(input);
                    if !child.wait().is_ok_and(|s| s.success()) {
                        break;
                    }
                }
                status.store(false, Ordering::Relaxed);
            });
        }
        Self {
            player,
            available,
            send,
        }
    }
    pub fn is_available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }
    pub fn retry(&mut self) -> bool {
        if !self.is_available() {
            *self = Self::from_player(self.player.clone());
        }
        self.is_available()
    }
    pub fn play(&self, cue: AudioCue, pan: f32) -> bool {
        self.is_available() && self.send.try_send(Voice::new(cue, pan)).is_ok()
    }
}
fn probe(player: &Path) -> bool {
    Command::new(player)
        .arg("-l")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_audio_player_degrades_without_panicking() {
        let mut audio = Audio::with_player("/definitely/missing/outpost-aplay");
        assert!(!audio.is_available());
        assert!(!audio.retry());
        assert!(!audio.play(AudioCue::Launch, 0.));
    }

    #[test]
    fn callouts_and_servo_have_audible_pcm() {
        for wav in [SKYLINK, POWER_UP, SERVO] {
            assert_eq!(&wav[..4], b"RIFF");
            let loud = wav[44..]
                .as_chunks::<2>()
                .0
                .iter()
                .filter(|s| i16::from_le_bytes(**s).unsigned_abs() > 800)
                .count();
            assert!(loud > 2000);
        }
        assert_ne!(SKYLINK, POWER_UP);
    }

    #[test]
    fn bonus_music_has_distinct_audible_phrases() {
        for wav in [SHIELD, MULTIBALL] {
            assert_eq!(&wav[..4], b"RIFF");
            assert!(wav.len() > 44 + 44100 * 2);
            for beat in wav[44..].as_chunks::<11024>().0.iter().take(8) {
                assert!(
                    beat.as_chunks::<2>()
                        .0
                        .iter()
                        .any(|s| i16::from_le_bytes(*s).unsigned_abs() > 600)
                );
            }
        }
        assert_ne!(SHIELD, MULTIBALL);
    }

    #[test]
    fn bumper_sample_is_a_short_mechanical_impact() {
        assert_eq!(&BUMPER[0..4], b"RIFF");
        assert_eq!(&BUMPER[8..12], b"WAVE");
        assert_eq!(
            u32::from_le_bytes(BUMPER[24..28].try_into().unwrap()),
            44_100
        );
        let samples = u32::from_le_bytes(BUMPER[40..44].try_into().unwrap()) / 2;
        assert!((6_900..=7_100).contains(&samples));
        assert_ne!(BUMPER, SIGNAL);
    }
}

#[test]
fn stereo_tail_and_pan() {
    let mut v = vec![Voice::new(AudioCue::Bumper, -1.)];
    let mut out = [0; FRAMES * 4];
    mix(&mut v, &mut out);
    let energy = |i: usize| {
        out.as_chunks::<4>()
            .0
            .iter()
            .map(|f| i16::from_le_bytes([f[i], f[i + 1]]).unsigned_abs() as u32)
            .sum::<u32>()
    };
    assert!(energy(0) > energy(2) * 2);
    v.extend([Voice::new(AudioCue::Multiball, 0.); 15]);
    for _ in 0..220 {
        mix(&mut v, &mut out);
    }
    assert!(v.is_empty());
    assert_eq!(out, [0; FRAMES * 4]);
}
