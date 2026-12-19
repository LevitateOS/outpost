mod game;
mod view;
use game::*;
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::RefCell,
    fs,
    io::Write,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};
use view::*;

fn save_path() -> PathBuf {
    glib::user_data_dir().join("outpost-solitaire/game-v1")
}
fn save(data: &str, p: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(tmp, p)
}
// One ordered writer keeps filesystem latency out of gestures. Drain on close.
struct Writer {
    tx: std::sync::mpsc::Sender<String>,
    thread: std::thread::JoinHandle<()>,
    failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Writer {
    fn new(path: PathBuf) -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let failed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = failed.clone();
        let thread = std::thread::spawn(move || {
            while let Ok(data) = rx.recv() {
                let result = save(&data, &path);
                flag.store(result.is_err(), std::sync::atomic::Ordering::Relaxed);
                if let Err(e) = result {
                    eprintln!("Solitaire save: {e}")
                }
            }
        });
        Self { tx, thread, failed }
    }
    fn finish(self) {
        drop(self.tx);
        let _ = self.thread.join();
    }
}
#[derive(Clone, Copy)]
enum Cue {
    Draw,
    Place,
    Flip,
    Home,
    Win,
}
fn sound(cue: Cue) {
    if !cfg!(target_os = "linux") {
        return;
    }
    std::thread::spawn(move || {
        use std::process::{Command, Stdio};
        let win = matches!(cue, Cue::Win);
        let (tone, decay) = match cue {
            Cue::Draw => (840., 43.),
            Cue::Place => (640., 80.),
            Cue::Flip => (1290., 31.),
            Cue::Home => (2750., 22.),
            Cue::Win => (0., 0.),
        };
        let mut bytes = Vec::new();
        let mut prev = 0.;
        for i in 0..if win { 26000 } else { 3700 } {
            let t = i as f64 / 44100.;
            let noise = fastrand::f64() - 0.5;
            let value = if win {
                let pitch = [523., 659., 784., 1046.][i / 6500];
                (t * pitch * std::f64::consts::TAU).sin()
                    * (-12. * (i % 6500) as f64 / 44100.).exp()
            } else {
                (noise - prev) * (-decay * t).exp() + 0.45 * (t * tone).sin() * (-decay * t).exp()
            };
            prev = noise;
            bytes.extend_from_slice(&((value * 6800.) as i16).to_le_bytes());
        }
        if let Ok(mut proc) = Command::new("aplay")
            .args([
                "-q", "-t", "raw", "-f", "S16_LE", "-r", "44100", "-c", "1", "-",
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
#[derive(Clone, Copy, PartialEq)]
enum Command {
    Undo,
    Redo,
    Hint,
    Home,
    Finish,
}
struct Ui {
    writer: Option<Writer>,
    game: Game,
    focus: Focus,
    press: Option<(f64, f64, Pick)>,
    layout: Layout,
    start: Instant,
    notice: String,
}
impl Ui {
    fn animating(&self) -> bool {
        self.focus.flip.is_some()
            || self.focus.bounce.is_some()
            || self.start.elapsed().as_secs_f64() < if self.game.board.won() { 5.1 } else { 0.7 }
    }
    fn clear(&mut self) {
        self.press = None;
        self.focus = Focus::default();
        self.notice.clear()
    }
    fn command(&mut self, cmd: Command) {
        self.clear();
        match cmd {
            Command::Hint => {
                self.focus.hint = self.game.board.advice();
                return;
            }
            Command::Undo => {
                self.game.undo();
                self.start = Instant::now() - Duration::from_secs(6);
            }
            Command::Redo => {
                self.game.redo();
                if self.game.board.won() {
                    self.start = Instant::now()
                }
            }
            Command::Home | Command::Finish => {
                let plan = self.game.board.home_plan(cmd == Command::Finish);
                if !self.game.batch(plan) {
                    return;
                }
                if self.game.board.won() {
                    self.start = Instant::now()
                }
            }
        }
        if !self.game.muted {
            sound(if self.game.board.won() {
                Cue::Win
            } else {
                Cue::Home
            })
        }
        self.persist()
    }
    fn persist(&mut self) {
        if let Some(writer) = &self.writer
            && writer.tx.send(self.game.encode()).is_err()
        {
            self.notice = "Save failed".into()
        }
    }
    fn play(&mut self, a: Action) {
        self.clear();
        let hidden = self.game.board.hidden;
        if self.game.play(a) {
            let mut cue = match a {
                Action::Draw => Cue::Draw,
                Action::Move(_, d) if d >= 7 => Cue::Home,
                _ => Cue::Place,
            };
            if let Some(p) = (0..7).find(|&p| hidden[p] != self.game.board.hidden[p]) {
                self.focus.flip = Some((self.game.board.top(p).unwrap(), Instant::now()));
                cue = Cue::Flip;
            }
            if self.game.board.won() {
                self.start = Instant::now()
            }
            if !self.game.muted {
                sound(if self.game.board.won() { Cue::Win } else { cue })
            }
            self.persist()
        } else if a == Action::Draw {
            self.notice = "Stock exhausted".into()
        }
    }
    fn down(&mut self, count: i32, x: f64, y: f64) {
        let old = self.focus.selected;
        self.clear();
        let b = &self.game.board;
        let Some(s @ Pick(p, _)) = self.layout.hit(b, x, y) else {
            return;
        };
        if p == STOCK {
            self.play(Action::Draw);
            return;
        }
        if count == 2
            && old == Some(s)
            && let Some(a) = b.foundation(s)
        {
            self.play(a);
            return;
        }
        if let Some(from) = old
            && b.legal(Action::Move(from, p))
        {
            self.play(Action::Move(from, p));
            return;
        }
        if b.selectable(s) {
            self.focus.selected = Some(s);
            self.press = Some((x, y, s))
        }
    }
    fn up(&mut self, x: f64, y: f64) {
        if let Some((a, b, s)) = self.press.take()
            && (self.focus.drag.take().is_some() || (x - a).hypot(y - b) > 4.)
        {
            if let Some(d) = self.layout.target(&self.game.board, s, x - a, y - b) {
                self.play(Action::Move(s, d))
            } else {
                self.focus.drag = Some((x - a, y - b));
                self.focus.bounce = Some(Instant::now())
            }
        }
    }
}
fn status(g: &Game) -> String {
    let b = &g.board;
    let extra = if b.mode.vegas {
        format!(
            "{}${}   Pass {}/{}    ",
            if b.balance() < 0 { "−" } else { "+" },
            b.balance().abs(),
            b.pass,
            b.mode.count()
        )
    } else {
        format!("Score {}    ", b.home() * 10)
    };
    format!(
        "{extra}Moves {}    {:02}:{:02}",
        g.moves(),
        g.seconds / 60,
        g.seconds % 60
    )
}
fn button(s: &str) -> gtk::Button {
    gtk::Button::with_label(s)
}
fn build(app: &gtk::Application) {
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    let win = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Outpost Solitaire")
        .default_width(1000)
        .default_height(690)
        .build();
    win.set_titlebar(Some(&gtk::HeaderBar::new()));
    let style = gtk::CssProvider::new();
    style.load_from_data(".sol {background:#1d2223;color:#faf2de;font-size:15px;} .sol button {color:#faf2de;background:#303435;border:1px solid #525556;box-shadow:none;padding:4px 12px;min-height:25px;border-radius:7px;font-weight:600;} .sol button:hover {background:#494c4d;} .sol button.on {color:#231909;background:#ffb13b;border-color:#ffbf58;} .sol button:disabled {opacity:0.55;} .sol .linked button:first-child {border-radius:7px 0 0 7px;} .sol .linked button:last-child {border-radius:0 7px 7px 0;} .sol .stats {font-weight:600;color:#ffcf86;}");
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(&win),
        &style,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("sol");
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bar.set_margin_top(9);
    bar.set_margin_bottom(9);
    bar.set_margin_start(14);
    bar.set_margin_end(14);
    let new = button("New deal");
    new.add_css_class("on");
    bar.append(&new);
    let group = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    group.add_css_class("linked");
    let one = button("Draw 1");
    let three = button("Draw 3");
    group.append(&one);
    group.append(&three);
    bar.append(&group);
    let vegas = button("Vegas");
    vegas.set_tooltip_text(Some(
        "Virtual $52 stake • $5 per foundation card • Draw 1 allows one pass, Draw 3 allows three",
    ));
    let replay = button("Replay");
    bar.append(&vegas);
    bar.append(&replay);
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    bar.append(&spacer);
    let bottom = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bottom.set_margin_start(12);
    bottom.set_margin_end(12);
    bottom.set_margin_top(7);
    bottom.set_margin_bottom(7);
    let undo = button("Undo");
    let redo = button("Redo");
    let home = button("Send all home");
    home.set_tooltip_text(Some(
        "Move all available cards home without drawing • Right-click the table",
    ));
    let finish = button("Finish");
    finish.add_css_class("on");
    finish.set_tooltip_text(Some("Complete this deal using the remaining passes"));
    let hint = button("Hint");
    for b in [&undo, &redo, &hint, &home, &finish] {
        bottom.append(b)
    }
    let info = gtk::Label::new(None);
    info.set_hexpand(true);
    info.set_xalign(1.);
    info.add_css_class("stats");
    info.set_margin_end(6);
    bottom.append(&info);
    let menu = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .build();
    bar.append(&menu);
    let pop = gtk::Popover::new();
    menu.set_popover(Some(&pop));
    let options = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let records = gtk::Label::new(None);
    options.append(&records);
    let alt = gtk::CheckButton::with_label("Garnet backs and midnight felt");
    let mute = gtk::CheckButton::with_label("Mute sounds");
    options.append(&alt);
    options.append(&mute);
    let rules = gtk::Label::new(Some(
        "Space draws • H hints • Ctrl+Z undoes\nCtrl+Y redoes • Right-click sends all home\nClassic scores 10 per card home.\nDouble-click to send a card home.\n\nVegas uses a virtual $52 stake.\nEach card home earns $5.\nDraw 1 gets one pass, Draw 3 gets three.",
    ));
    rules.set_xalign(0.);
    options.append(&rules);
    pop.set_child(Some(&options));
    let area = gtk::DrawingArea::builder()
        .vexpand(true)
        .hexpand(true)
        .content_height(420)
        .content_width(810)
        .build();
    root.append(&bar);
    root.append(&area);
    root.append(&bottom);
    win.set_child(Some(&root));
    let saved = fs::read_to_string(save_path())
        .ok()
        .and_then(|s| Game::decode(&s));
    let restored = saved.is_some();
    let game = saved.unwrap_or_else(|| Game::new(Mode::default()));
    alt.set_active(game.alternate);
    mute.set_active(game.muted);
    let state = Rc::new(RefCell::new(Ui {
        writer: Some(Writer::new(save_path())),
        game,
        focus: Focus::default(),
        layout: Layout::default(),
        press: None,
        start: Instant::now() - Duration::from_secs(if restored { 6 } else { 0 }),
        notice: String::new(),
    }));
    let clock = info.clone();
    let feedback = gtk::Label::new(None);
    feedback.add_css_class("stats");
    bar.insert_child_after(&feedback, Some(&spacer));
    let ticking = Rc::new(std::cell::Cell::new(false));
    let refresh = {
        let state = state.clone();
        let area = area.clone();
        let one = one.clone();
        let three = three.clone();
        let vegas = vegas.clone();
        let undo = undo.clone();
        let redo = redo.clone();
        let finish = finish.clone();
        let home = home.clone();
        let hint = hint.clone();
        Rc::new(move || {
            let u = state.borrow();
            let g = &u.game;
            let b = &g.board;
            for (w, active) in [
                (&one, !b.mode.three),
                (&three, b.mode.three),
                (&vegas, b.mode.vegas),
            ] {
                if active {
                    w.add_css_class("on")
                } else {
                    w.remove_css_class("on")
                }
            }
            undo.set_sensitive(g.moves() > 0);
            redo.set_sensitive(g.can_redo());
            home.set_sensitive(!b.home_plan(false).is_empty());
            finish.set_visible(!b.won() && !b.home_plan(true).is_empty());
            hint.set_sensitive(!b.won());
            info.set_text(&status(g));
            feedback.set_text(if !b.won() && b.advice().is_none() {
                "No moves left · Undo or replay"
            } else {
                &u.notice
            });
            let mut stats = String::from("Records\n");
            for (i, r) in g.records.iter().enumerate() {
                stats += &format!(
                    "\n{} · Draw {}    {} / {} wins",
                    if i < 2 { "Classic" } else { "Vegas" },
                    if i % 2 == 0 { 1 } else { 3 },
                    r.wins,
                    r.played
                );
                if r.wins > 0 {
                    stats += &format!(
                        "\nBest {}:{:02}  •  {} moves",
                        r.best / 60,
                        r.best % 60,
                        r.fewest
                    )
                }
            }
            records.set_text(&stats);
            if u.animating() && !ticking.replace(true) {
                let active = ticking.clone();
                let st = state.clone();
                area.add_tick_callback(move |area, _| {
                    let mut u = st.borrow_mut();
                    if u.focus
                        .bounce
                        .is_some_and(|t| t.elapsed().as_millis() >= 150)
                    {
                        u.clear()
                    }
                    if u.focus
                        .flip
                        .is_some_and(|(_, t)| t.elapsed().as_millis() >= 200)
                    {
                        u.focus.flip = None
                    }
                    area.queue_draw();
                    if u.animating() {
                        glib::ControlFlow::Continue
                    } else {
                        active.set(false);
                        glib::ControlFlow::Break
                    }
                });
            }
            area.queue_draw()
        })
    };
    refresh();
    for (b, k) in [(replay, 5), (new, 0), (one, 1), (three, 3), (vegas, 4)] {
        let state = state.clone();
        let refresh = refresh.clone();
        let weak = win.downgrade();
        b.connect_clicked(move |_| {
            let mut mode = state.borrow().game.board.mode;
            if k == 4 {
                mode.vegas = !mode.vegas
            } else if k == 1 || k == 3 {
                if mode.three == (k == 3) {
                    return;
                }
                mode.three = k == 3
            }
            let state = state.clone();
            let refresh = refresh.clone();
            let pending = {
                let u = state.borrow();
                u.game.moves() > 0 && !u.game.board.won()
            };
            let deal = move || {
                let mut u = state.borrow_mut();
                if k == 5 {
                    u.game.replay()
                } else {
                    u.game.reset(mode)
                }
                u.start = Instant::now();
                u.clear();
                u.persist();
                drop(u);
                refresh()
            };
            if pending {
                let Some(w) = weak.upgrade() else { return };
                let dialog = gtk::MessageDialog::builder()
                    .transient_for(&w)
                    .modal(true)
                    .text(if k == 5 {
                        "Replay this deal?"
                    } else {
                        "Start a new deal?"
                    })
                    .secondary_text("This ends the current game.")
                    .build();
                dialog.add_button("Cancel", gtk::ResponseType::Cancel);
                dialog.add_button(
                    if k == 5 { "Replay" } else { "New deal" },
                    gtk::ResponseType::Accept,
                );
                dialog.connect_response(move |d, r| {
                    d.close();
                    if r == gtk::ResponseType::Accept {
                        deal()
                    }
                });
                dialog.present()
            } else {
                deal()
            }
        });
    }
    for (b, is_mute) in [(mute, true), (alt, false)] {
        let state = state.clone();
        let refresh = refresh.clone();
        b.connect_toggled(move |w| {
            let mut u = state.borrow_mut();
            if is_mute {
                u.game.muted = w.is_active()
            } else {
                u.game.alternate = w.is_active()
            }
            u.persist();
            drop(u);
            refresh()
        });
    }
    for (b, cmd) in [
        (undo, Command::Undo),
        (redo, Command::Redo),
        (home, Command::Home),
        (finish, Command::Finish),
        (hint, Command::Hint),
    ] {
        let state = state.clone();
        let update = refresh.clone();
        b.connect_clicked(move |_| {
            state.borrow_mut().command(cmd);
            update()
        });
    }
    let right = gtk::GestureClick::new();
    right.set_button(3);
    let st = state.clone();
    let update = refresh.clone();
    right.connect_pressed(move |_, _, _, _| {
        st.borrow_mut().command(Command::Home);
        update()
    });
    area.add_controller(right);
    let art = Art::new();
    let st = state.clone();
    area.set_draw_func(move |_, c, w, h| {
        let mut u = st.borrow_mut();
        u.layout = Layout::new(w.into(), h.into());
        art.paint(
            c,
            &u.game,
            u.layout,
            &u.focus,
            u.start.elapsed().as_secs_f64(),
        )
    });
    let clicks = gtk::GestureClick::new();
    clicks.set_button(1);
    let st = state.clone();
    let update = refresh.clone();
    clicks.connect_pressed(move |_, n, x, y| {
        st.borrow_mut().down(n, x, y);
        update()
    });
    let st = state.clone();
    let update = refresh.clone();
    clicks.connect_released(move |_, _, x, y| {
        st.borrow_mut().up(x, y);
        update()
    });
    area.add_controller(clicks);
    let motion = gtk::EventControllerMotion::new();
    let st = state.clone();
    let weak = area.downgrade();
    motion.connect_motion(move |event, x, y| {
        let mut u = st.borrow_mut();
        if u.focus.bounce.is_some() {
            return;
        }
        if let Some((a, b, _)) = u.press {
            if !event
                .current_event_state()
                .contains(gdk::ModifierType::BUTTON1_MASK)
            {
                u.clear()
            } else if (x - a).hypot(y - b) > 4. || u.focus.drag.is_some() {
                u.focus.drag = Some((x - a, y - b))
            }
        } else {
            let hit = u
                .layout
                .hit(&u.game.board, x, y)
                .filter(|&s| u.game.board.selectable(s));
            if hit == u.focus.hover {
                return;
            }
            u.focus.hover = hit;
        }
        // GTK coalesces motion invalidations on its frame clock.
        if let Some(w) = weak.upgrade() {
            w.queue_draw()
        }
    });
    let st = state.clone();
    let weak = area.downgrade();
    motion.connect_leave(move |_| {
        st.borrow_mut().focus.hover = None;
        if let Some(w) = weak.upgrade() {
            w.queue_draw()
        }
    });
    area.add_controller(motion);
    let keys = gtk::EventControllerKey::new();
    let st = state.clone();
    let update = refresh;
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    keys.connect_key_pressed(move |_, key, _, mods| {
        let mut u = st.borrow_mut();
        match key {
            gdk::Key::space => u.play(Action::Draw),
            gdk::Key::z | gdk::Key::Z if mods.contains(gdk::ModifierType::CONTROL_MASK) => u
                .command(if mods.contains(gdk::ModifierType::SHIFT_MASK) {
                    Command::Redo
                } else {
                    Command::Undo
                }),
            gdk::Key::y if mods.contains(gdk::ModifierType::CONTROL_MASK) => {
                u.command(Command::Redo)
            }
            gdk::Key::h => u.command(Command::Hint),
            gdk::Key::Escape => u.clear(),
            _ => return glib::Propagation::Proceed,
        }
        drop(u);
        update();
        glib::Propagation::Stop
    });
    win.add_controller(keys);
    let weak = win.downgrade();
    let st = state.clone();
    let mut last = Instant::now();
    glib::timeout_add_local(Duration::from_millis(250), move || {
        let Some(w) = weak.upgrade() else {
            return glib::ControlFlow::Break;
        };
        let mut u = st.borrow_mut();
        let won = u.game.board.won();
        let second = last.elapsed() >= Duration::from_secs(1);
        if second {
            last = Instant::now();
            if w.is_active() && u.game.moves() > 0 && !won {
                u.game.seconds = u.game.seconds.saturating_add(1)
            }
        }
        if u.writer
            .as_ref()
            .is_some_and(|w| w.failed.load(std::sync::atomic::Ordering::Relaxed))
        {
            clock.set_text("Save failed");
            return glib::ControlFlow::Continue;
        }
        if second && w.is_active() && u.game.moves() > 0 && !won {
            clock.set_text(&status(&u.game))
        }

        glib::ControlFlow::Continue
    });
    win.connect_close_request(move |_| {
        state.borrow_mut().persist();
        if let Some(w) = state.borrow_mut().writer.take() {
            w.finish()
        }
        glib::Propagation::Proceed
    });
    win.present();
}
fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.resf.Outpost.Solitaire")
        .build();
    app.connect_activate(build);
    app.run()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clicks_drag_double_click_and_reopen() {
        let path = std::env::temp_dir().join(format!(
            "solitaire-test-{}-{}",
            std::process::id(),
            fastrand::u64(..)
        ));
        let mut u = Ui {
            writer: Some(Writer::new(path.clone())),
            game: Game::new(Mode::default()),
            focus: Focus::default(),
            press: None,
            layout: Layout::new(960., 560.),
            start: Instant::now(),
            notice: String::new(),
        };
        u.game.muted = true;
        let pos = |u: &Ui, p: usize| {
            let (x, y) = u
                .layout
                .pos(&u.game.board, u.game.board.top(p).unwrap_or(Pick(p, 0)));
            (x + 20., y + 30.)
        };
        let (x, y) = pos(&u, STOCK);
        u.down(1, x, y);
        u.up(x, y);
        u.writer.take().unwrap().finish();
        let saved = Game::decode(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved.board, u.game.board);
        u.game.board.piles[0] = vec![0];
        u.game.board.piles[1] = vec![7, 14];
        let (x, y) = pos(&u, 0);
        let (a, b) = pos(&u, 1);
        u.down(1, x, y);
        u.up(a, b);
        assert_eq!(u.game.board.piles[1].last(), Some(&0));
        u.game.undo();
        u.down(1, x, y);
        u.up(x, y);
        u.down(1, a, b);
        u.up(a, b);
        assert_eq!(u.game.board.piles[1].last(), Some(&0));
        let (a, b) = pos(&u, 1);
        u.down(1, a, b);
        u.up(a, b);
        u.down(2, a, b);
        assert_eq!(u.game.board.piles[7], vec![0]);
        fs::remove_file(path).unwrap()
    }
    #[test]
    fn vegas_display_updates_after_draw_and_recycle() {
        let mut g = Game::new(Mode {
            three: true,
            vegas: true,
        });
        assert!(status(&g).contains("−$52"));
        for _ in 0..9 {
            g.play(Action::Draw);
        }
        assert!(status(&g).contains("Pass 2/3"));
        assert!(status(&g).contains("Moves 9"));
    }
}
