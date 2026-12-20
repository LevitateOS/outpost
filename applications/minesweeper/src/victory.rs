use gtk::{
    cairo::{Context, FontSlant, FontWeight, RadialGradient},
    glib,
    prelude::*,
};
use outpost_minesweeper::model::Preset;
use std::{
    f64::consts::TAU,
    io::Write,
    process::{Command, Stdio},
    time::Instant,
};

const END: f64 = 5.5;
const GOLD: u32 = 0xffce77;
const CREAM: u32 = 0xfff5d6;
const COLORS: [u32; 4] = [GOLD, 0x55e4ca, 0xff8261, CREAM];

pub fn play(field: &gtk::Overlay, preset: Preset, time: String, record: bool) {
    let layer = gtk::DrawingArea::new();
    layer.set_can_target(false);
    let animate = field.settings().is_gtk_enable_animations();
    let start = Instant::now();
    let detail = format!("{}  ·  {} mines  ·  {}", preset.name, preset.mines, time);
    layer.set_draw_func(move |_, c, w, h| {
        let t = if animate {
            start.elapsed().as_secs_f64().min(END)
        } else {
            END
        };
        paint(c, w as f64, h as f64, t, &detail, record);
    });
    field.add_overlay(&layer);
    field.set_clip_overlay(&layer, true);
    if animate {
        layer.add_tick_callback(move |layer, _| {
            layer.queue_draw();
            if start.elapsed().as_secs_f64() < END {
                glib::ControlFlow::Continue
            } else {
                glib::ControlFlow::Break
            }
        });
    }
    if cfg!(target_os = "linux") {
        std::thread::spawn(fanfare);
    }
}

fn ink(c: &Context, rgb: u32, alpha: f64) {
    let ch = |shift: u32| ((rgb >> shift) & 255) as f64 / 255.;
    c.set_source_rgba(ch(16), ch(8), ch(0), alpha);
}

fn burst(c: &Context, x: f64, y: f64, t: f64, seed: usize) {
    if !(0.0..1.25).contains(&t) {
        return;
    }
    let fade = (1. - t / 1.25).powi(2);
    for i in 0..42 {
        let angle = i as f64 * 2.4 + seed as f64;
        let speed = 43. + (i * 37 % 64) as f64;
        let point = |age: f64| {
            let r = speed * (1. - (-3.6 * age).exp());
            (x + r * angle.cos(), y + r * angle.sin() + 48. * age * age)
        };
        let (a, b) = point((t - 0.085).max(0.));
        let (u, v) = point(t);
        if u.abs() < 145. && v > -4. {
            continue;
        }
        ink(c, COLORS[seed % 3], fade);
        c.set_line_width(1.6);
        c.move_to(a, b);
        c.line_to(u, v);
        c.stroke().unwrap();
        ink(c, CREAM, fade.sqrt());
        c.arc(u, v, 1.4, 0., TAU);
        c.fill().unwrap();
    }
}

fn label(c: &Context, y: f64, size: f64, text: &str, color: u32) {
    c.set_font_size(size);
    let e = c.text_extents(text).unwrap();
    ink(c, color, 1.);
    c.move_to(
        -e.x_bearing() - e.width() / 2.,
        y - e.y_bearing() - e.height() / 2.,
    );
    c.show_text(text).unwrap();
}

fn paint(c: &Context, w: f64, h: f64, t: f64, detail: &str, record: bool) {
    if w <= 0. || h <= 0. {
        return;
    }
    c.save().unwrap();
    let scale = w.min(h) / 340.;
    c.translate(w / 2., h / 2.);
    c.scale(scale, scale);
    let half = w / (2. * scale);
    let reveal = (t / 0.38).min(1.);
    ink(c, 0x041419, reveal);
    c.paint().unwrap();
    let glow = RadialGradient::new(0., -48., 0., 0., -48., 128.);
    glow.add_color_stop_rgba(0., 1., 0.65, 0.18, 0.48 * reveal);
    glow.add_color_stop_rgba(1., 1., 0.65, 0.18, 0.);
    c.set_source(&glow).unwrap();
    c.paint().unwrap();

    for (i, (x, y)) in [
        (-0.65, -85.),
        (0.72, -56.),
        (-0.68, -52.),
        (0.45, -116.),
        (-0.38, -95.),
        (0.69, -74.),
        (-0.78, -80.),
        (0.61, -88.),
    ]
    .into_iter()
    .enumerate()
    {
        burst(c, half * x, y, t - i as f64 * 0.51, i);
    }
    if t < END {
        for i in 0..138 {
            let age = t - ((i * 71) % 139) as f64 / 46.;
            if age < 0. {
                continue;
            }
            let phase = age * 5. + i as f64;
            let x = half * ((i * 53 % 139) as f64 / 69. - 1.) + 12. * phase.sin();
            let y = -180. + age * (142. + (i * 31 % 81) as f64);
            if x.abs() < 133. && (-110.0..110.).contains(&y) {
                continue;
            }
            c.save().unwrap();
            c.translate(x, y);
            c.rotate(phase);
            ink(c, COLORS[i % 4], (END - t).min(1.) * 0.9);
            c.rectangle(-3., -1., 6., 2.8 * phase.cos());
            c.fill().unwrap();
            c.restore().unwrap();
        }
    }

    // A stamped flag medal springs into place, then settles above the result.
    c.save().unwrap();
    c.translate(0., -51. - 75. * (1. - reveal).powi(2));
    let pop = 1. + 0.22 * (-5. * t).exp() * (17. * t).sin();
    c.scale(pop, pop);
    for (r, col) in [
        (46., 0xb97823),
        (43., GOLD),
        (39., 0x123434),
        (36., GOLD),
        (35., 0x103134),
    ] {
        ink(c, col, reveal);
        c.arc(0., 0., r, 0., TAU);
        c.fill().unwrap();
    }
    ink(c, GOLD, reveal);
    c.move_to(-10., -20.);
    c.curve_to(0., -28., 8., -13., 21., -20.);
    c.line_to(21., -1.);
    c.curve_to(8., 6., 0., -9., -7., -2.);
    c.line_to(-7., 17.);
    c.line_to(-10., 17.);
    c.fill().unwrap();
    c.move_to(-22., 20.);
    c.line_to(-9., 14.);
    c.line_to(11., 20.);
    c.fill().unwrap();
    c.restore().unwrap();
    if t > 0.25 {
        c.translate(0., 12. * (1. - ((t - 0.25) / 0.32).min(1.)).powi(2));
        c.select_font_face("DejaVu Sans", FontSlant::Normal, FontWeight::Bold);
        label(c, 25., 31., "Field cleared!", GOLD);
        label(c, 62., 14., detail, CREAM);
        if record {
            label(c, 96., 13., "NEW BEST TIME", 0x72ebd2);
            for x in [-74., 74.] {
                ink(c, GOLD, 1.);
                c.move_to(x, 89.);
                for (dx, dy) in [
                    (1.5, -1.5),
                    (6., 0.),
                    (1.5, 1.5),
                    (0., 7.),
                    (-1.5, 1.5),
                    (-6., 0.),
                    (-1.5, -1.5),
                ] {
                    c.line_to(x + dx, 96. + dy);
                }
                c.fill().unwrap();
            }
        }
    }
    c.restore().unwrap();
}

fn fanfare() {
    let Ok(mut player) = Command::new("aplay")
        .args([
            "-q", "-t", "raw", "-f", "S16_LE", "-r", "44100", "-c", "1", "-",
        ])
        .stdin(Stdio::piped())
        .spawn()
    else {
        return;
    };
    let mut mix = vec![0.; 44100 * 2];
    for (i, hz) in [392., 493.88, 587.33, 783.99, 987.77, 1174.66, 1567.98]
        .into_iter()
        .enumerate()
    {
        for (j, v) in mix.iter_mut().skip(i * 5500).enumerate() {
            let t = j as f64 / 44100.;
            let a = TAU * hz * t;
            *v += (a.sin() + 0.25 * (2. * a).sin()) * (t * 180.).min(1.) * (-5. * t).exp();
        }
    }
    let bytes: Vec<_> = mix
        .into_iter()
        .flat_map(|v| ((v * 5200.) as i16).to_le_bytes())
        .collect();
    if let Some(mut input) = player.stdin.take() {
        let _ = input.write_all(&bytes);
    }
    let _ = player.wait();
}

#[test]
fn fireworks_settle_on_a_record_sensitive_result_at_every_size() {
    use gtk::cairo::{Format, ImageSurface};
    for (w, h) in [(324, 324), (448, 448), (720, 384)] {
        let render = |t, record| {
            let mut frame = ImageSurface::create(Format::Rgb24, w, h).unwrap();
            paint(
                &Context::new(&frame).unwrap(),
                w.into(),
                h.into(),
                t,
                "Intermediate  ·  40 mines  ·  01:23",
                record,
            );
            frame.data().unwrap().to_vec()
        };
        let result = render(END, true);
        assert!(render(1.2, true) != result);
        assert!(render(END, false) != result);
        assert!(render(END + 1., true) == result);
    }
}
