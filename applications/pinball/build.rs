use std::env;
use std::f32::consts::TAU;
use std::fs;
use std::path::Path;

fn main() {
    let output = env::var_os("OUT_DIR").expect("Cargo did not provide OUT_DIR");
    let output = Path::new(&output);
    write_strike(&output.join("power-pop.wav"), 110., 0.24, 0.46);
    write_bumper(&output.join("bumper.wav"));
    write_voice(&output.join("skylink.wav"), "skailink");
    write_voice(&output.join("power-up.wav"), "pauR Ap");
    write_servo(&output.join("servo.wav"));
    write_fanfare(&output.join("shield.wav"), &[0, 7, 12, 16, 19], 0.145);
    write_fanfare(
        &output.join("multiball.wav"),
        &[0, 3, 7, 10, 12, 10, 15, 19, 24],
        0.125,
    );
    write_strike(&output.join("flipper.wav"), 180.0, 0.055, 0.30);
    write_strike(&output.join("launch.wav"), 420.0, 0.55, 0.28);
    write_strike(&output.join("drain.wav"), 110.0, 0.34, 0.30);
    write_strike(&output.join("ratchet.wav"), 1380., 0.029, 0.17);
    write_strike(&output.join("switch.wav"), 510.0, 0.07, 0.25);
    write_strike(&output.join("kicker.wav"), 285.0, 0.13, 0.34);
    write_strike(&output.join("signal.wav"), 880.0, 0.42, 0.24);
    println!("cargo:rerun-if-changed=build.rs");
}

fn write_servo(path: &Path) {
    let mut phase = 0.;
    write_samples(path, 44100, 14553, |index| {
        let t = index as f32 / 44100.;
        let sweep = (t * 11.).sin().max(0.);
        phase += TAU * (290. + 1180. * sweep.powi(2) + 85. * (TAU * 42. * t).sin()) / 44100.;
        let squeal = phase.sin() + 0.36 * (2.07 * phase).sin() + 0.15 * (phase * 3.8).sin();
        let thunk = (TAU * 105. * t).sin() * (-30. * t).exp();
        0.35 * thunk + 0.14 * squeal * sweep * (1. - t / 0.33)
    });
}

// A pulse train drives three moving vocal resonances. Stops and sibilants
// use short bursts of filtered noise from the same repeatable source.
fn write_voice(path: &Path, phrase: &str) {
    const RATE: f32 = 44100.;
    let mut samples = Vec::new();
    let mut seed = 1234567_u32;
    let mut phase = 0_f32;
    let mut history = [[0_f32; 2]; 3];
    let mut previous = [400., 1200., 2400.];
    for phone in phrase.chars() {
        let (ms, pitch, formants, gain) = match phone {
            's' => (155, 0., [3900., 5300., 7200.], 0.24),
            'k' => (74, 0., [1450., 2600., 3400.], 0.35),
            'p' => (75, 0., [450., 1100., 2300.], 0.48),
            'a' => (165, 91., [720., 1140., 2420.], 1.),
            'i' => (128, 80., [330., 2030., 2750.], 0.87),
            'l' => (86, 73., [370., 980., 2600.], 0.64),
            'n' => (125, 68., [245., 1250., 2040.], 0.48),
            'u' => (108, 83., [340., 810., 2220.], 0.86),
            'R' => (104, 73., [420., 1080., 1430.], 0.65),
            'A' => (196, 76., [620., 1130., 2250.], 1.),
            _ => (72, 0., previous, 0.),
        };
        let count = (ms as f32 * RATE / 1000.) as usize;
        for i in 0..count {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = seed as f32 / u32::MAX as f32 * 2. - 1.;
            let t = i as f32 / RATE;
            let env = (t * 180.).min(1.) * ((count - i) as f32 / 300.).min(1.);
            phase += pitch / RATE;
            let source = if pitch == 0. {
                if matches!(phone, 'k' | 'p') {
                    noise * (1. - (t - 0.046).abs() * 55.).max(0.)
                } else {
                    noise
                }
            } else if phase >= 1. {
                phase -= 1.;
                12.
            } else {
                noise * 0.035
            };
            let mut value = 0.;
            for j in 0..3 {
                let freq = previous[j] + (formants[j] - previous[j]) * (t * 25.).min(1.);
                let r = if pitch == 0. {
                    0.94
                } else {
                    [0.994, 0.991, 0.986][j]
                };
                let [a, b] = history[j];
                let next = source * (1. - r) + 2. * r * (TAU * freq / RATE).cos() * a - r * r * b;
                history[j] = [next, a];
                value += next * [1., 0.94, 0.62][j];
            }
            samples.push((value * gain * 1.8).tanh() * env);
        }
        previous = formants;
    }
    let sample = |i: usize| samples.get(i).copied().unwrap_or(0.);
    write_samples(path, 44100, samples.len() as u32 + 5200, |i| {
        let i = i as usize;
        0.58 * sample(i) + 0.19 * sample(i.wrapping_sub(1050)) + 0.13 * sample(i.wrapping_sub(5100))
    });
}

// Plucked brass harmonics over a low, syncopated cabinet thump.
fn write_fanfare(path: &Path, notes: &[i32], beat: f32) {
    const RATE: u32 = 44_100;
    let duration = beat * notes.len() as f32 + 0.62;
    write_samples(path, RATE, (duration * RATE as f32) as u32, |index| {
        let time = index as f32 / RATE as f32;
        let mut sample = 0.;
        for (i, note) in notes.iter().enumerate() {
            let t = time - i as f32 * beat;
            if t < 0. {
                break;
            }
            let phase = TAU * 220. * 2f32.powf(*note as f32 / 12.) * t;
            let attack = (t * 220.).min(1.);
            let decay = if i + 1 == notes.len() { 7. } else { 13. };
            sample += attack
                * (-decay * t).exp()
                * (phase.sin() + 0.34 * (2.01 * phase).sin() + 0.16 * (3. * phase).sin());
            if i % 2 == 0 {
                sample += (TAU * 82.4 * t).sin() * (-16. * t).exp();
            }
        }
        sample * 0.22 * ((duration - time) * 50.).min(1.)
    });
}

fn write_bumper(path: &Path) {
    const RATE: u32 = 44_100;
    const DURATION: f32 = 0.16;
    let samples = (RATE as f32 * DURATION) as u32;
    let mut state = 0x7f4a_7c15_u32;
    write_samples(path, RATE, samples, |index| {
        let time = index as f32 / RATE as f32;
        let attack = (time * 900.0).min(1.0);
        let thump = (TAU * 112.0 * time).sin() * (-time * 32.0).exp();
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = ((state >> 9) as f32 / 8_388_607.0 * 2.0 - 1.0) * (-time * 95.0).exp();
        let metal = ((TAU * 790.0 * time).sin()
            + 0.46 * (TAU * 1_185.0 * time).sin()
            + 0.22 * (TAU * 1_975.0 * time).sin())
            * (-time * 23.0).exp();
        (0.72 * thump + 0.24 * noise + 0.30 * metal) * attack * 0.42
    });
}

fn write_strike(path: &Path, frequency: f32, duration: f32, gain: f32) {
    const RATE: u32 = 44_100;
    let mut seed = frequency as u32;
    write_samples(path, RATE, (RATE as f32 * duration) as u32, |i| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let t = i as f32 / RATE as f32;
        let noise = seed as f32 / u32::MAX as f32 * 2. - 1.;
        let envelope = (1. - t / duration).powi(2) * (t * 1250.).min(1.);
        let spring = TAU * frequency * t;
        let clack = noise * (-95. * t).exp();
        let steel = (spring * 2.71).sin() * 0.34 + (spring * 1.63).sin() * 0.41;
        let body = (spring * (1. - 0.22 * t / duration)).sin();
        let after = (t - 0.034).max(0.);
        let stop = (after * TAU * 119.).sin() * (-after * 84.).exp();
        gain * envelope * (0.9 * body + steel + 1.4 * clack + 0.74 * stop)
    });
}

fn write_samples(path: &Path, rate: u32, samples: u32, mut sample_at: impl FnMut(u32) -> f32) {
    let data_size = samples * 2;
    let mut bytes = Vec::with_capacity((44 + data_size) as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());
    for index in 0..samples {
        let sample = (sample_at(index).clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    fs::write(path, bytes).expect("could not write generated pinball sound");
}
