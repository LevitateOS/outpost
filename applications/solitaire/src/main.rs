mod audio;
mod controls;
mod stats;
use audio::{Cue, sound};
mod game;
mod view;
use game::*;
use gtk::{gdk, glib, prelude::*};
use std::{
    cell::RefCell,
    fs,
    path::PathBuf,
    rc::Rc,
    time::{Duration, Instant},
};
use view::*;

fn save_path() -> PathBuf {
    glib::user_data_dir().join("outpost-solitaire/game-v1")
}
fn load_game(path: &std::path::Path) -> Option<Game> {
    let read = |p: &std::path::Path| Game::decode(&fs::read_to_string(p).ok()?);
    read(path).or_else(|| read(&path.with_extension("backup")))
}

// Keep records, the Vegas balance and the turn cursor together so a restore
// cannot pay out the same hand twice or undo an explicit statistics reset.
fn save(data: &str, p: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(p.parent().unwrap())?;
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, data)?;
    fs::rename(&tmp, p)?;
    fs::write(&tmp, data)?;
    fs::rename(tmp, p.with_extension("backup"))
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
    menu_paused: Option<Instant>,
}
impl Ui {
    fn set_menu_open(&mut self, open: bool) {
        if open {
            self.menu_paused = Some(Instant::now());
            self.focus.hover = None;
            self.focus.hover_since = None;
        } else if let Some(paused) = self.menu_paused.take() {
            let elapsed = paused.elapsed();
            self.start += elapsed;
            if let Some(flight) = &mut self.focus.flight {
                flight.pause_for(elapsed);
            }
        }
    }
    fn animation_time(&self) -> f64 {
        self.menu_paused
            .unwrap_or_else(Instant::now)
            .saturating_duration_since(self.start)
            .as_secs_f64()
    }
    fn animating(&self) -> bool {
        if self.menu_paused.is_some() {
            return false;
        }
        if self
            .focus
            .hover_since
            .is_some_and(|t| t.elapsed().as_millis() < 330)
        {
            return true;
        }
        self.focus.flight.is_some()
            || self.focus.bounce.is_some()
            || self.start.elapsed().as_secs_f64()
                < if self.game.board.won() {
                    WIN_TIME
                } else {
                    DEAL_TIME
                }
    }
    fn clear(&mut self) {
        self.press = None;
        self.focus = Focus::default();
        self.notice.clear()
    }
    fn animate_turn(&mut self, flight: Flight) {
        let won = self.game.board.won();
        let duration = flight.duration();
        self.start = if won {
            Instant::now() + Duration::from_secs_f64(duration)
        } else {
            Instant::now() - Duration::from_secs(6)
        };
        if !self.game.muted {
            sound(flight.cue());
        }
        self.focus.flight = Some(flight);
    }
    fn command(&mut self, cmd: Command) {
        if cmd != Command::Hint {
            self.clear();
        }
        let flight = match cmd {
            Command::Hint => {
                if let Some(action) = self.game.board.available_hint() {
                    self.clear();
                    self.focus.hint = Some(action);
                }
                return;
            }
            Command::Undo => {
                let Some(flight) = Flight::new(&self.game, true, None) else {
                    return;
                };
                self.game.undo();
                flight
            }
            Command::Redo => {
                if !self.game.can_redo() {
                    return;
                }
                self.game.redo();
                Flight::new(&self.game, false, None).unwrap()
            }
            Command::Home | Command::Finish => {
                let plan = self.game.board.home_plan(cmd == Command::Finish);
                if !self.game.batch(plan) {
                    return;
                }
                Flight::new(&self.game, false, None).unwrap()
            }
        };
        self.animate_turn(flight);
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
        let drag = self.focus.drag;
        self.clear();
        if self.game.play(a) {
            self.animate_turn(Flight::new(&self.game, false, drag).unwrap());
            self.persist()
        } else if a == Action::Draw {
            self.notice = "Stock exhausted".into()
        }
    }
    fn down(&mut self, count: i32, x: f64, y: f64) {
        if !self.game.board.won() && self.game.moves() == 0 {
            self.start = Instant::now() - Duration::from_secs(6);
        }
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
                self.focus.drag = Some((x - a, y - b));
                self.play(Action::Move(s, d))
            } else {
                self.focus.drag = Some((x - a, y - b));
                self.focus.bounce = Some(Instant::now())
            }
        }
    }
}
fn vegas_markup(balance: i64) -> String {
    if balance < 0 {
        format!(
            r##"<span foreground="#ff8075">−${}</span>"##,
            balance.unsigned_abs()
        )
    } else {
        format!("${balance}")
    }
}

fn status_markup(g: &Game) -> String {
    let b = &g.board;
    let extra = if b.mode.vegas {
        vegas_markup(g.vegas_balance())
    } else {
        format!("Score {}", b.home() * 10)
    };
    format!(
        "{extra}    Win streak {}    Wins {}    {:02}:{:02}",
        g.win_streak(),
        stats::overall_rate(&g.completed()),
        g.seconds / 60,
        g.seconds % 60
    )
}
fn button(s: &str) -> gtk::Button {
    gtk::Button::with_label(s)
}
#[derive(Clone, Copy, PartialEq)]
enum DealAction {
    New,
    Replay,
    Draw(bool),
    ToggleVegas,
}

impl DealAction {
    fn needs_confirmation(self, game: &Game) -> bool {
        self != Self::New && game.moves() > 0 && !game.board.won()
    }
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
    let header = gtk::HeaderBar::new();
    win.set_titlebar(Some(&header));
    let style = gtk::CssProvider::new();
    style.load_from_data(&format!("{}{}", controls::CSS, stats::CSS));
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(&win),
        &style,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let root = gtk::Overlay::new();
    root.add_css_class("sol");
    let menu = gtk::MenuButton::builder()
        .label("Game  ▾")
        .tooltip_text("Game menu (F10)")
        .build();
    menu.add_css_class("game-trigger");
    header.pack_start(&menu);
    let pop = gtk::Popover::new();
    pop.set_has_arrow(false);
    pop.set_halign(gtk::Align::Start);
    menu.set_popover(Some(&pop));
    let options = gtk::Box::new(gtk::Orientation::Vertical, 1);
    options.add_css_class("game-menu");
    pop.set_child(Some(&options));
    let new = controls::action("New deal", "document-new-symbolic");
    let replay = controls::action("Replay deal", "view-refresh-symbolic");
    let (one, one_mark) = controls::draw_choice("Draw one card");
    let (three, three_mark) = controls::draw_choice("Draw three cards");
    let stats_button = controls::action("Statistics", "view-list-ordered-symbolic");
    let settings = controls::action("Settings", "preferences-system-symbolic");
    let vegas = button("Vegas scoring");
    for (i, b) in [&new, &replay, &one, &three, &stats_button, &settings]
        .into_iter()
        .enumerate()
    {
        if i == 2 || i == 4 {
            options.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
        }
        options.append(b);
        let popup = pop.downgrade();
        b.connect_clicked(move |_| {
            if let Some(p) = popup.upgrade() {
                p.popdown()
            }
        });
    }
    let bottom = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    bottom.add_css_class("actions");
    let undo = controls::action("Undo", "edit-undo-symbolic");
    let redo = controls::action("Redo", "edit-redo-symbolic");
    let home = controls::action("Send all home", "go-home-symbolic");
    home.set_tooltip_text(Some(
        "Move all available cards home without drawing • Right-click the table",
    ));
    let finish = controls::action("Finish", "object-select-symbolic");
    finish.add_css_class("on");
    finish.set_tooltip_text(Some("Send all remaining face-up tableau cards home"));
    let hint = controls::action("Hint", "help-about-symbolic");
    for b in [&undo, &redo, &hint, &home, &finish] {
        bottom.append(b)
    }
    let info = gtk::Label::new(None);
    info.set_hexpand(true);
    info.set_xalign(1.);
    info.add_css_class("stats");
    info.set_margin_end(6);
    bottom.append(&info);

    let area = gtk::DrawingArea::builder()
        .vexpand(true)
        .hexpand(true)
        .content_height(470)
        .content_width(810)
        .build();

    root.set_child(Some(&area));
    bottom.set_valign(gtk::Align::End);
    root.add_overlay(&bottom);
    root.set_measure_overlay(&bottom, true);
    let pages = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::SlideLeftRight)
        .transition_duration(240)
        .build();
    pages.add_css_class("sol");
    pages.add_named(&root, Some("game"));
    win.set_child(Some(&pages));
    let saved = load_game(&save_path());
    let restored = saved.is_some();
    let game = saved.unwrap_or_else(|| Game::new(Mode::default()));

    let state = Rc::new(RefCell::new(Ui {
        writer: Some(Writer::new(save_path())),
        game,
        focus: Focus::default(),
        layout: Layout::default(),
        press: None,
        start: Instant::now() - Duration::from_secs(if restored { 6 } else { 0 }),
        notice: String::new(),
        menu_paused: None,
    }));
    if restored {
        state.borrow_mut().persist();
    }
    controls::settings(&pages, &settings, &vegas, state.clone(), &area);
    let weak = menu.downgrade();
    pages.connect_visible_child_name_notify(move |p| {
        if let Some(m) = weak.upgrade() {
            m.set_visible(p.visible_child_name().as_deref() == Some("game"))
        }
    });
    stats::install(&win, &pages, &stats_button, state.clone());
    if !restored && !state.borrow().game.muted {
        sound(Cue::Deal)
    }
    let clock = info.clone();
    let feedback = gtk::Label::new(None);
    feedback.add_css_class("title");
    header.set_title_widget(Some(&feedback));
    let ticking = Rc::new(std::cell::Cell::new(false));
    let refresh = {
        let state = state.clone();
        let area = area.clone();

        let bottom = bottom.clone();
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
            one_mark.set_opacity(if b.mode.three { 0. } else { 1. });
            three_mark.set_opacity(if b.mode.three { 1. } else { 0. });
            vegas.set_label(if b.mode.vegas {
                "Vegas scoring  ·  On"
            } else {
                "Vegas scoring  ·  Off"
            });
            bottom.set_visible(!b.won());
            undo.set_sensitive(g.moves() > 0);
            redo.set_sensitive(g.can_redo());
            home.set_sensitive(!b.home_plan(false).is_empty());
            finish.set_visible(!b.won() && !b.home_plan(true).is_empty());
            let can_hint = b.available_hint().is_some();
            hint.set_sensitive(can_hint);
            info.set_markup(&status_markup(g));
            let message = if !b.won() && !can_hint {
                "No moves left · Undo or replay"
            } else {
                &u.notice
            };
            if message.is_empty() {
                feedback.remove_css_class("notice");
                feedback.set_text("Outpost Solitaire")
            } else {
                feedback.add_css_class("notice");
                feedback.set_text(message)
            }
            if u.animating() && !ticking.replace(true) {
                let active = ticking.clone();
                let st = state.clone();
                area.add_tick_callback(move |area, _| {
                    let mut u = st.borrow_mut();
                    if u.menu_paused.is_some() {
                        active.set(false);
                        return glib::ControlFlow::Break;
                    }
                    if u.focus
                        .bounce
                        .is_some_and(|t| t.elapsed().as_millis() >= 150)
                    {
                        u.clear()
                    }
                    if u.focus.flight.as_ref().is_some_and(|f| f.done()) {
                        if u.game.board.won() && !u.game.muted {
                            sound(Cue::Win)
                        }
                        u.focus.flight = None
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
    let on_return = refresh.clone();
    pages.connect_visible_child_name_notify(move |pages| {
        if pages.visible_child_name().as_deref() == Some("game") {
            on_return();
        }
    });
    let st = state.clone();
    let update = refresh.clone();
    pop.connect_visible_notify(move |pop| {
        {
            let mut u = st.borrow_mut();
            u.set_menu_open(pop.is_visible());
        }
        update();
    });
    refresh();
    for (b, action) in [
        (replay, DealAction::Replay),
        (new, DealAction::New),
        (one, DealAction::Draw(false)),
        (three, DealAction::Draw(true)),
        (vegas, DealAction::ToggleVegas),
    ] {
        let state = state.clone();
        let refresh = refresh.clone();
        let weak = win.downgrade();
        let panel = pages.downgrade();
        b.connect_clicked(move |_| {
            let mut mode = state.borrow().game.board.mode;
            match action {
                DealAction::ToggleVegas => mode.vegas = !mode.vegas,
                DealAction::Draw(three) if mode.three == three => return,
                DealAction::Draw(three) => mode.three = three,
                DealAction::New | DealAction::Replay => {}
            }
            let pending = action.needs_confirmation(&state.borrow().game);
            let state = state.clone();
            let refresh = refresh.clone();
            let panel = panel.clone();
            let deal = move || {
                if let Some(p) = panel.upgrade() {
                    p.set_visible_child_name("game")
                }
                let mut u = state.borrow_mut();
                if action == DealAction::Replay {
                    u.game.replay()
                } else {
                    u.game.reset(mode)
                }
                u.start = Instant::now();
                if !u.game.muted {
                    sound(Cue::Deal)
                }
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
                    .text(if action == DealAction::Replay {
                        "Replay this deal?"
                    } else {
                        "Change the game mode?"
                    })
                    .secondary_text(if action == DealAction::ToggleVegas {
                        "Changing scoring ends the current game."
                    } else {
                        "This ends the current game."
                    })
                    .build();
                dialog.add_button("Cancel", gtk::ResponseType::Cancel);
                dialog.add_button(
                    if action == DealAction::Replay {
                        "Replay"
                    } else {
                        "New deal"
                    },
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
    let actions = bottom.downgrade();
    area.set_draw_func(move |_, c, w, h| {
        let mut u = st.borrow_mut();
        let reserved = actions
            .upgrade()
            .filter(|row| row.is_visible())
            .map_or(0, |row| row.allocated_height());
        u.layout = Layout::with_actions(w.into(), h.into(), reserved.into());
        art.paint(c, &u.game, u.layout, &u.focus, u.animation_time())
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
    let update = refresh.clone();
    motion.connect_motion(move |event, x, y| {
        let mut u = st.borrow_mut();
        if u.focus.bounce.is_some() {
            return;
        }
        let hovering = u.press.is_none();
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
            u.focus.hover_since = hit.map(|_| Instant::now());
        }
        drop(u);
        if hovering {
            update();
        }
        // GTK coalesces motion invalidations on its frame clock.
        if let Some(w) = weak.upgrade() {
            w.queue_draw()
        }
    });
    let st = state.clone();
    let weak = area.downgrade();
    motion.connect_leave(move |_| {
        let mut u = st.borrow_mut();
        u.focus.hover = None;
        u.focus.hover_since = None;
        drop(u);
        if let Some(w) = weak.upgrade() {
            w.queue_draw()
        }
    });
    area.add_controller(motion);
    let keys = gtk::EventControllerKey::new();
    let st = state.clone();
    let update = refresh;
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let panel = pages.downgrade();
    let popup = pop.downgrade();
    keys.connect_key_pressed(move |_, key, _, mods| {
        if let Some(p) = panel.upgrade() {
            if let Some(pop) = popup.upgrade() {
                if pop.is_visible() {
                    return glib::Propagation::Proceed;
                }
                if key == gdk::Key::F10 && p.visible_child_name().as_deref() == Some("game") {
                    pop.popup();
                    return glib::Propagation::Stop;
                }
            }
            if key == gdk::Key::s && mods.is_empty() {
                if p.visible_child_name().as_deref() == Some("stats") {
                    p.set_visible_child_name("game")
                } else {
                    stats_button.emit_clicked()
                }
                return glib::Propagation::Stop;
            }
            if p.visible_child_name().as_deref() != Some("game") {
                if key == gdk::Key::Escape {
                    p.set_visible_child_name("game");
                    return glib::Propagation::Stop;
                }
                return glib::Propagation::Proceed;
            }
        }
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
    let panel = pages.downgrade();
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
            if panel
                .upgrade()
                .is_some_and(|p| p.visible_child_name().as_deref() == Some("game"))
                && w.is_active()
                && u.game.moves() > 0
                && !won
            {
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
            clock.set_markup(&status_markup(&u.game))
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
    fn menu_freezes_animation_and_resumes_without_skipping_frames() {
        let mut u = Ui {
            writer: None,
            game: Game::new(Mode::default()),
            focus: Focus::default(),
            press: None,
            layout: Layout::default(),
            start: Instant::now(),
            notice: String::new(),
            menu_paused: None,
        };
        u.set_menu_open(true);
        let time = u.animation_time();
        assert!(!u.animating());
        // Model a menu that has remained open for two seconds.
        u.menu_paused = Some(Instant::now() - Duration::from_secs(2));
        u.start -= Duration::from_secs(2);
        let frozen = u.animation_time();
        assert!((frozen - time).abs() < 0.01);
        u.set_menu_open(false);
        assert!((u.animation_time() - frozen).abs() < 0.01);
        assert!(u.animating());
    }

    #[test]
    fn new_deal_skips_confirmation_during_play() {
        let mut game = Game::new(Mode::default());
        game.board = Board::deal(&(0..52).collect::<Vec<_>>(), Mode::default());
        assert!(game.play(Action::Draw));
        assert!(!DealAction::New.needs_confirmation(&game));
        assert!(DealAction::Replay.needs_confirmation(&game));
        assert!(DealAction::Draw(true).needs_confirmation(&game));
        assert!(DealAction::ToggleVegas.needs_confirmation(&game));
    }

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
            menu_paused: None,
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
        fs::remove_file(path.with_extension("backup")).unwrap();
        fs::remove_file(path).unwrap()
    }
    #[test]
    fn recovery_keeps_scores_records_and_explicit_resets() {
        let path = std::env::temp_dir().join(format!("solitaire-scores-{}", fastrand::u64(..)));
        let mode = Mode {
            three: true,
            vegas: true,
        };
        let mut g = Game::new(mode);
        g.records[0] = Record {
            played: 3,
            wins: 2,
            best: 83,
            fewest: 91,
            peak_home: Some(52),
        };
        assert!(g.play(Action::Draw));
        g.reset(mode);
        assert!(g.play(Action::Draw));
        save(&g.encode(), &path).unwrap();
        fs::write(&path, "truncated").unwrap();
        let mut restored = load_game(&path).unwrap();
        assert_eq!(restored.completed(), g.completed());
        assert_eq!(restored.vegas_balance(), -104);
        assert_eq!(restored.board, g.board);
        restored.reset_stats();
        save(&restored.encode(), &path).unwrap();
        fs::remove_file(&path).unwrap();
        let cleared = load_game(&path).unwrap();
        assert_eq!(cleared.completed(), [Record::default(); 4]);
        assert_eq!(cleared.vegas_balance(), -104);
        fs::remove_file(path.with_extension("backup")).unwrap();
    }
    #[test]
    fn only_negative_vegas_amounts_are_signed_and_red() {
        assert_eq!(vegas_markup(119), "$119");
        assert_eq!(vegas_markup(0), "$0");
        assert_eq!(
            vegas_markup(-119),
            r##"<span foreground="#ff8075">−$119</span>"##
        );
    }

    #[test]
    fn vegas_display_updates_after_draw_and_recycle() {
        let mut g = Game::new(Mode {
            three: true,
            vegas: true,
        });
        assert!(status_markup(&g).contains("−$52"));
        for _ in 0..9 {
            g.play(Action::Draw);
        }
        assert!(status_markup(&g).contains("Win streak 0    Wins —    00:00"));
        g.records[0].played = 4;
        g.records[0].wins = 3;
        g.seconds = 72;
        assert!(status_markup(&g).contains("Wins 75.0%    01:12"));
        g.reset(g.board.mode);
        assert!(status_markup(&g).contains("−$104"));
        assert!(status_markup(&g).contains("Wins 60.0%"));
    }
}
