// Synthesized paper friction followed by a short, damped contact with the felt.
use std::{
    io::Write,
    process::{Command, Stdio},
};

pub const DEAL_INTERVAL: f64 = 0.032;
pub const DRAW_INTERVAL: f64 = 0.067;
const RATE: usize = 44100;

#[derive(Clone, Copy)]
pub enum Cue {
    Deal,
    Draw(usize),
    Recycle,
    Place,
    Flip,
    Home,
    Win,
}
fn samples(cue: Cue) -> Vec<i16> {
    let (count, spacing, level, pitch) = match cue {
        Cue::Deal => (28, DEAL_INTERVAL, 0.38, 195.),
        Cue::Draw(n) => (n, DRAW_INTERVAL, 0.64, 235.),
        Cue::Recycle => (6, 0.023, 0.35, 167.),
        Cue::Place => (1, 0., 0.52, 155.),
        Cue::Flip => (1, 0., 0.62, 330.),
        Cue::Home => (1, 0., 0.55, 405.),
        Cue::Win => return fanfare(),
    };
    let mut mix = vec![0.; ((spacing * (count - 1) as f64 + 0.117) * RATE as f64) as usize];
    let mut rng = fastrand::Rng::with_seed(857);
    for i in 0..count {
        let start = (spacing * i as f64 * RATE as f64) as usize;
        let impact = 0.038 + rng.f64() * 0.014;
        let hz = pitch * (0.9 + 0.2 * rng.f64());
        let (mut slow, mut fast) = (0., 0.);
        for (j, v) in mix[start..].iter_mut().take(RATE / 9).enumerate() {
            let t = j as f64 / RATE as f64;
            let noise = 2. * rng.f64() - 1.;
            slow += 0.1 * (noise - slow);
            fast += 0.58 * (noise - fast);
            let rustle = (fast - slow) * (t * 95.).min(1.) * (-32. * t).exp();
            let dt = (t - impact).max(0.);
            let tap = if dt > 0. {
                (0.53 * (dt * hz * std::f64::consts::TAU).sin() + 0.32 * noise) * (-115. * dt).exp()
            } else {
                0.
            };
            *v += level * (rustle + tap);
        }
    }
    mix.into_iter().map(|v| (v * 27500.) as i16).collect()
}

// Four rising plucks lead into a wider IV - V - I cadence as the aces open.
fn fanfare() -> Vec<i16> {
    use std::f64::consts::TAU;
    let mut mix = vec![0.; RATE * 11 / 2];
    let chords: &[(f64, &[i32])] = &[
        (0., &[48, 60]),
        (0.14, &[64]),
        (0.28, &[67]),
        (0.42, &[72]),
        (0.85, &[41, 57, 65, 72]),
        (1.35, &[43, 59, 67, 74]),
        (1.9, &[45, 60, 69, 76]),
        (2.38, &[43, 62, 67, 71]),
        (2.9, &[41, 57, 65, 72]),
        (3.25, &[43, 59, 67, 74]),
        (3.92, &[36, 55, 64, 67, 72, 76]),
        (4.45, &[79, 84]),
    ];
    let mut rng = fastrand::Rng::with_seed(45);
    for &(start, notes) in chords {
        let offset = (start * RATE as f64) as usize;
        for &note in notes {
            let hz = 440. * 2f64.powf((note - 69) as f64 / 12.);
            for (i, v) in mix[offset..].iter_mut().take(RATE).enumerate() {
                let t = i as f64 / RATE as f64;
                let phase = TAU * hz * t;
                let env = (t * 140.).min(1.) * (-4.2 * t).exp() * ((1. - t) * 10.).min(1.);
                *v += env
                    * (phase.sin()
                        + 0.38 * (phase * 2.003).sin()
                        + 0.22 * (phase * 3.).sin() * (-9. * t).exp());
            }
        }
        if notes.len() > 1 {
            let mut rumble = 0.;
            for (i, v) in mix[offset..].iter_mut().take(RATE / 3).enumerate() {
                let t = i as f64 / RATE as f64;
                rumble += 0.045 * (rng.f64() * 2. - 1. - rumble);
                *v += (1.6 * (TAU * (89. - 90. * t) * t).sin() + rumble * 5.) * (-14. * t).exp();
            }
        }
    }
    mix.into_iter()
        .map(|v| (19500. * (v * 0.29).tanh()) as i16)
        .collect()
}

#[test]
fn victory_cue_has_a_final_chord_and_fades_out() {
    let wave = samples(Cue::Win);
    assert!(wave[4 * RATE..].iter().any(|s| s.abs() > 4000));
    assert_eq!(wave.last(), Some(&0));
}

pub fn sound(cue: Cue) {
    if !cfg!(target_os = "linux") {
        return;
    }
    std::thread::spawn(move || {
        let bytes: Vec<_> = samples(cue)
            .into_iter()
            .flat_map(i16::to_le_bytes)
            .collect();
        if let Ok(mut proc) = Command::new("aplay")
            .args([
                "-q",
                "-t",
                "raw",
                "-f",
                "S16_LE",
                "-r",
                "44100",
                "-c",
                "1",
                "--buffer-time=50000",
                "--period-time=10000",
                "-",
            ])
            .stdin(Stdio::piped())
            .spawn()
        {
            if let Some(mut input) = proc.stdin.take() {
                let _ = input.write_all(&bytes);
            }
            let _ = proc.wait();
        }
    });
}
#[test]
fn audible_swipes_follow_card_count() {
    for (cue, n, interval) in [
        (Cue::Deal, 28, DEAL_INTERVAL),
        (Cue::Draw(1), 1, DRAW_INTERVAL),
        (Cue::Draw(2), 2, DRAW_INTERVAL),
        (Cue::Draw(3), 3, DRAW_INTERVAL),
    ] {
        let wave = samples(cue);
        assert_eq!(
            wave.len(),
            (((n - 1) as f64 * interval + 0.117) * RATE as f64) as usize
        );
        for i in 0..n {
            let j = (i as f64 * interval * RATE as f64) as usize;
            assert!(wave[j..j + 900].iter().any(|a| a.unsigned_abs() > 1500))
        }
    }
}
