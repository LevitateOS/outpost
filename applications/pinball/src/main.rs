use gtk::{cairo, gdk, glib, prelude::*};
use outpost_pinball::{
    DT, Rig,
    audio::{Audio, AudioCue},
    view::{H, View, W},
};
use std::{cell::RefCell, rc::Rc, time::Instant};

struct Run {
    rig: Rig,
    side: bool,
    playing: bool,
    last: Instant,
    remainder: f32,
    audio: Audio,
}
impl Run {
    fn advance(&mut self) {
        if self.rig.ticks >= 480 {
            self.playing = false;
            return;
        }
        if self.rig.step() {
            self.audio.play(AudioCue::Bumper);
        }
    }
}
fn build(app: &gtk::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Outpost Pinball")
        .resizable(false)
        .build();
    window.set_titlebar(Some(&gtk::HeaderBar::new()));
    let canvas = gtk::DrawingArea::builder()
        .content_width(W as i32)
        .content_height(H as i32)
        .build();
    window.set_child(Some(&canvas));
    let rig = Rig::default();
    let views = [View::new(&rig, false), View::new(&rig, true)];
    let run = Rc::new(RefCell::new(Run {
        rig,
        side: false,
        playing: false,
        last: Instant::now(),
        remainder: 0.,
        audio: Audio::default(),
    }));
    let state = run.clone();
    canvas.set_draw_func(move |_, c, _, _| {
        let r = state.borrow();
        let frame = views[usize::from(r.side)].frame(&r.rig);
        let mut image =
            cairo::ImageSurface::create(cairo::Format::Rgb24, W as i32, H as i32).unwrap();
        for (bytes, pixel) in image
            .data()
            .unwrap()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(frame)
        {
            bytes.copy_from_slice(&pixel.to_ne_bytes());
        }
        c.set_source_surface(&image, 0., 0.).unwrap();
        c.paint().unwrap();
        c.select_font_face(
            "Monospace",
            cairo::FontSlant::Normal,
            cairo::FontWeight::Bold,
        );
        let label = |x, y, size, text: &str, accent| {
            if accent {
                c.set_source_rgb(1., 0.68, 0.26);
            } else {
                c.set_source_rgb(0.88, 0.91, 0.91);
            }
            c.set_font_size(size);
            c.move_to(x, y);
            c.show_text(text).unwrap();
        };
        label(22., 31., 15., "3D    /   RAMP TEST", true);
        label(
            22.,
            53.,
            13.,
            if r.side { "SIDE VIEW" } else { "PLAYER VIEW" },
            false,
        );
        let mode = if r.playing {
            "RUNNING"
        } else if r.rig.ticks == 0 {
            "READY"
        } else if r.rig.ticks >= 480 {
            "COMPLETE"
        } else {
            "PAUSED"
        };
        label(
            520.,
            31.,
            14.,
            &format!("{mode:>8}   {:.3} s", r.rig.ticks as f32 * DT),
            true,
        );
        label(
            520.,
            53.,
            13.,
            &format!("HEIGHT   {:5.1} mm", 1000. * r.rig.position().y),
            false,
        );
        label(
            22.,
            462.,
            14.,
            "SPACE  Drop     P  Pause / resume     →  Step     V  View",
            false,
        );
        label(
            598.,
            462.,
            12.,
            if r.audio.is_available() {
                "AUDIO  ON"
            } else {
                "AUDIO  OFF"
            },
            true,
        );
    });
    let state = run.clone();
    canvas.add_tick_callback(move |area, _| {
        let mut r = state.borrow_mut();
        if r.playing {
            let now = Instant::now();
            r.remainder += (now - r.last).as_secs_f32().min(0.1);
            r.last = now;
            while r.remainder >= DT && r.playing {
                r.advance();
                r.remainder -= DT;
            }
            area.queue_draw();
        }
        glib::ControlFlow::Continue
    });
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(move |_, key, _, _| {
        let mut r = run.borrow_mut();
        match key {
            gdk::Key::space => {
                r.rig = Rig::default();
                r.playing = true;
                r.remainder = 0.;
                r.last = Instant::now();
                if !r.audio.is_available() {
                    r.audio.retry();
                }
                r.audio.play(AudioCue::Launch);
            }
            gdk::Key::v | gdk::Key::V => r.side = !r.side,
            gdk::Key::p | gdk::Key::P => {
                r.playing = !r.playing;
                r.last = Instant::now();
            }
            gdk::Key::Right => {
                r.playing = false;
                r.advance();
            }
            _ => return glib::Propagation::Proceed,
        }
        canvas.queue_draw();
        glib::Propagation::Stop
    });
    window.add_controller(keys);
    window.present();
}
fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.resf.Outpost.Pinball")
        .build();
    app.connect_activate(build);
    app.run()
}
