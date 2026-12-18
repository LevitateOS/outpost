use gtk::{gdk, glib, prelude::*};
use outpost_pinball::{
    DT, Rig,
    audio::Audio,
    view::{H, View, W},
};
use std::{cell::RefCell, collections::HashSet, rc::Rc, time::Instant};
struct Run {
    rig: Rig,
    side: bool,
    paused: bool,
    last: Instant,
    remaining: f32,
    audio: Audio,
    keys: HashSet<u32>,
}
impl Run {
    fn advance(&mut self) {
        let now = Instant::now();
        let elapsed = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        if self.paused || self.rig.over() {
            return;
        }
        self.remaining += elapsed;
        while self.remaining >= DT {
            self.rig.step();
            self.remaining -= DT;
        }
        for cue in self.rig.rules.sounds.drain(..) {
            self.audio.play(cue);
        }
    }
}
fn build(app: &gtk::Application) {
    if let Some(win) = app.active_window() {
        win.present();
        return;
    }
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Outpost Pinball")
        .resizable(false)
        .build();
    window.set_titlebar(Some(&gtk::HeaderBar::new()));
    let canvas = gtk::DrawingArea::builder()
        .content_width((W + 190) as i32)
        .content_height(H as i32)
        .build();
    window.set_child(Some(&canvas));
    let rig = Rig::default();
    let views = [View::new(&rig, false), View::new(&rig, true)];
    let run = Rc::new(RefCell::new(Run {
        rig,
        side: false,
        paused: false,
        last: Instant::now(),
        remaining: 0.,
        audio: Audio::default(),
        keys: HashSet::new(),
    }));
    let state = run.clone();
    canvas.set_draw_func(move |_, c, _, _| {
        let r = state.borrow();
        views[usize::from(r.side)].draw(c, &r.rig, r.paused, r.audio.is_available());
    });
    let state = run.clone();
    canvas.add_tick_callback(move |area, _| {
        let mut r = state.borrow_mut();
        if r.rig.ready() && r.rig.pull.is_none() && r.rig.pressed == [false; 2] && r.rig.at_rest() {
            r.last = Instant::now();
        } else if !r.paused && !r.rig.over() {
            r.advance();
            area.queue_draw();
        }
        glib::ControlFlow::Continue
    });
    let keys = gtk::EventControllerKey::new();
    let state = run.clone();
    let area = canvas.clone();
    keys.connect_key_pressed(move |_, key, code, _| {
        let mut r = state.borrow_mut();
        if !r.keys.insert(code) {
            return glib::Propagation::Stop;
        }
        r.advance();
        match key {
            gdk::Key::p | gdk::Key::P => r.paused = !r.paused,
            gdk::Key::v | gdk::Key::V => r.side = !r.side,
            gdk::Key::r | gdk::Key::R => {
                r.rig = Rig::default();
                r.paused = false;
                r.remaining = 0.;
            }
            _ if r.paused => (),
            gdk::Key::space => {
                if !r.audio.is_available() {
                    r.audio.retry();
                }
                r.rig.charge();
            }
            gdk::Key::Left | gdk::Key::z | gdk::Key::Z => r.rig.pressed[0] = true,
            gdk::Key::Right | gdk::Key::slash | gdk::Key::question => r.rig.pressed[1] = true,
            gdk::Key::n | gdk::Key::N => r.rig.nudge(),
            _ => return glib::Propagation::Proceed,
        }
        area.queue_draw();
        glib::Propagation::Stop
    });
    let state = run.clone();
    keys.connect_key_released(move |_, key, code, _| {
        let mut r = state.borrow_mut();
        r.keys.remove(&code);
        r.advance();
        match key {
            gdk::Key::space => {
                if r.paused {
                    r.rig.pull = None
                } else {
                    r.rig.release()
                }
            }
            gdk::Key::Left | gdk::Key::z | gdk::Key::Z => r.rig.pressed[0] = false,
            gdk::Key::Right | gdk::Key::slash | gdk::Key::question => r.rig.pressed[1] = false,
            _ => (),
        }
    });
    let state = run.clone();
    window.connect_is_active_notify(move |w| {
        if !w.is_active() {
            let mut r = state.borrow_mut();
            r.keys.clear();
            r.rig.pressed = [false; 2];
            r.rig.pull = None;
            if !r.rig.ready() {
                r.paused = true;
                canvas.queue_draw();
            }
        }
    });
    let click = gtk::GestureClick::new();
    let state = run.clone();
    click.connect_pressed(move |_, _, x, y| {
        if (x - 620.).hypot((y - 631.) * 1.25) < 53. {
            let mut r = state.borrow_mut();
            r.rig = Rig::default();
            r.paused = false;
            r.remaining = 0.;
            r.last = Instant::now();
        }
    });
    window.child().unwrap().add_controller(click);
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
