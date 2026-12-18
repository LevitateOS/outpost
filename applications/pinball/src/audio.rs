use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;

#[derive(Clone, Copy)]
pub enum AudioCue {
    Bumper,
    Flipper,
    Launch,
    Drain,
    Switch,
    Kicker,
    Signal,
    Shield,
    Multiball,
    Skylink,
    PowerUp,
    Servo,
    Three,
    Two,
    One,
}

const THREE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/three.wav"));
const TWO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/two.wav"));
const ONE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/one.wav"));
const SKYLINK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/skylink.wav"));
const POWER_UP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/power-up.wav"));
const SERVO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/servo.wav"));
const BUMPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/bumper.wav"));
const FLIPPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/flipper.wav"));
const LAUNCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/launch.wav"));
const DRAIN: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/drain.wav"));
const SWITCH: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/switch.wav"));
const KICKER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kicker.wav"));
const SHIELD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/shield.wav"));
const MULTIBALL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/multiball.wav"));
const SIGNAL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/signal.wav"));

pub struct Audio {
    player: PathBuf,
    available: Arc<AtomicBool>,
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
        let available = probe(&player);
        Self {
            player,
            available: Arc::new(AtomicBool::new(available)),
        }
    }

    pub fn is_available(&self) -> bool {
        self.available.load(Ordering::Relaxed)
    }

    pub fn retry(&self) -> bool {
        let available = probe(&self.player);
        self.available.store(available, Ordering::Relaxed);
        available
    }

    pub fn play(&self, cue: AudioCue) -> bool {
        if !self.is_available() {
            return false;
        }
        let bytes = match cue {
            AudioCue::Bumper => BUMPER,
            AudioCue::Flipper => FLIPPER,
            AudioCue::Launch => LAUNCH,
            AudioCue::Drain => DRAIN,
            AudioCue::Switch => SWITCH,
            AudioCue::Kicker => KICKER,
            AudioCue::Signal => SIGNAL,
            AudioCue::Skylink => SKYLINK,
            AudioCue::PowerUp => POWER_UP,
            AudioCue::Servo => SERVO,
            AudioCue::Three => THREE,
            AudioCue::Two => TWO,
            AudioCue::One => ONE,
            AudioCue::Shield => SHIELD,
            AudioCue::Multiball => MULTIBALL,
        };
        let Ok(mut child) = Command::new(&self.player)
            .args(["-q", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            eprintln!("Outpost Pinball could not start the audio player");
            self.available.store(false, Ordering::Relaxed);
            return false;
        };
        let Some(mut input) = child.stdin.take() else {
            self.available.store(false, Ordering::Relaxed);
            return false;
        };
        let available = Arc::clone(&self.available);
        thread::spawn(move || {
            let wrote = input.write_all(bytes).is_ok();
            drop(input);
            let played = child.wait().is_ok_and(|status| status.success());
            if !wrote || !played {
                available.store(false, Ordering::Relaxed);
            }
        });
        true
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
        let audio = Audio::with_player("/definitely/missing/outpost-aplay");
        assert!(!audio.is_available());
        assert!(!audio.retry());
        assert!(!audio.play(AudioCue::Launch));
    }

    #[test]
    fn callouts_and_servo_have_audible_pcm() {
        for wav in [SKYLINK, POWER_UP, SERVO, THREE, TWO, ONE] {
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
