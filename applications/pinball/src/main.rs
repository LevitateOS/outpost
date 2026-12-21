mod records;
use gtk::{gdk, glib, prelude::*};
use outpost_pinball::{
    DT, Rig,
    audio::Audio,
    view::{Finish, H, View, W},
};
use records::Records;
use std::{cell::RefCell, collections::HashSet, rc::Rc, time::Instant};
struct Run {
    rig: Rig,
    records: Records,
    saved: Option<Records>,
    path: std::path::PathBuf,
    title: gtk::Label,
    side: bool,
    finish: Finish,
    paused: bool,
    last: Instant,
    remaining: f32,
    audio: Audio,
    keys: HashSet<u32>,
}
impl Run {
    fn persist(&mut self) {
        if self.saved.is_none() || self.saved == Some(self.records) {
            return;
        }
        match self.records.save(&self.path) {
            Ok(()) => {
                self.saved = Some(self.records);
                self.show_records();
            }
            Err(e) => {
                self.title.set_label("Outpost Pinball  ·  Save failed");
                eprintln!("Pinball save: {e}");
            }
        }
    }
    fn show_records(&self) {
        if self.saved.is_none() {
            self.title
                .set_label("Outpost Pinball  ·  Records unavailable");
            return;
        }
        self.title
            .set_label(&format!("Outpost Pinball  ·  Best {}", self.records.best));
        self.title.set_tooltip_text(Some(&format!(
            "{} games completed  ·  Average score {}",
            self.records.completed,
            self.records
                .points
                .checked_div(self.records.completed)
                .unwrap_or(0)
        )));
    }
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
        let score = self.rig.rules.score;
        self.records.best = self.records.best.max(score);
        if self.rig.over() {
            self.records.finish(score);
            self.persist();
        }
        for (cue, pan) in self.rig.rules.sounds.drain(..) {
            self.audio.play(cue, pan);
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
    let header = gtk::HeaderBar::new();
    let title = gtk::Label::new(None);
    title.add_css_class("title");
    header.set_title_widget(Some(&title));
    window.set_titlebar(Some(&header));
    let canvas = gtk::DrawingArea::builder()
        .content_width(W as i32)
        .content_height(H as i32)
        .build();
    window.set_child(Some(&canvas));
    let rig = Rig::default();
    let views = Finish::ALL.map(|finish| [false, true].map(|side| View::themed(side, finish)));
    let path = glib::user_data_dir().join("outpost-pinball/records");
    let saved = Records::load(&path)
        .map_err(|e| eprintln!("Pinball load: {e}"))
        .ok();
    let run = Rc::new(RefCell::new(Run {
        rig,
        records: saved.unwrap_or_default(),
        saved,
        path,
        title,
        side: false,
        finish: Finish::default(),
        paused: false,
        last: Instant::now(),
        remaining: 0.,
        audio: Audio::default(),
        keys: HashSet::new(),
    }));
    run.borrow().show_records();
    // Coalesce scoring bursts instead of writing on every physics step.
    let weak = Rc::downgrade(&run);
    glib::timeout_add_seconds_local(1, move || {
        let Some(state) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        state.borrow_mut().persist();
        glib::ControlFlow::Continue
    });
    let state = run.clone();
    window.connect_close_request(move |_| {
        state.borrow_mut().persist();
        glib::Propagation::Proceed
    });
    let state = run.clone();
    canvas.set_draw_func(move |_, c, _, _| {
        let r = state.borrow();
        views[r.finish as usize][usize::from(r.side)].draw(
            c,
            &r.rig,
            r.paused,
            r.audio.is_available(),
        );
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
            gdk::Key::t | gdk::Key::T => r.finish = r.finish.next(),
            gdk::Key::v | gdk::Key::V => r.side = !r.side,
            gdk::Key::r | gdk::Key::R => {
                r.persist();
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
            gdk::Key::Left | gdk::Key::z | gdk::Key::Z => r.rig.flip(0),
            gdk::Key::Right | gdk::Key::slash | gdk::Key::question => r.rig.flip(1),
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
