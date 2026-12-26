//! Built-in global shortcuts; recording is leased by the compositor so existing
//! global shortcuts cannot fire while the GTK recorder is listening.
use super::*;
use glib::translate::IntoGlib;
use outpost_platform::shortcuts::{Action, Binding, Shortcuts};

fn label(binding: Option<Binding>) -> String {
    let Some(binding) = binding else {
        return "Unassigned".into();
    };
    let key = binding
        .key
        .to_value()
        .get::<gdk::Key>()
        .ok()
        .and_then(|key| key.name())
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("Key {:x}", binding.key));
    let mut parts = Vec::new();
    for (bit, name) in [(2, "Ctrl"), (4, "Alt"), (8, "Super"), (1, "Shift")] {
        if binding.modifiers & bit != 0 {
            parts.push(name.to_owned());
        }
    }
    parts.push(key);
    parts.join(" + ")
}
pub fn editor() -> GtkBox {
    let page = GtkBox::new(Orientation::Vertical, 12);
    page.append(&ui::section_title("Keyboard Shortcuts"));
    let hint = Label::new(Some(
        "Record a key or combination, then Save. Escape cancels. Hardware controls require OS/driver support. Camera privacy remains controlled by hardware; it is not a software toggle.",
    ));
    hint.set_wrap(true);
    hint.set_halign(Align::Start);
    hint.add_css_class("outpost-setting-detail");
    page.append(&hint);
    let saved = Shortcuts::parse(&fs::read_to_string(preferences_path()).unwrap_or_default());
    // Exactly one recorder can be active, even when users switch rows.
    let active = Rc::new(Cell::new(None::<(Action, std::time::Instant)>));
    for action in Action::ALL {
        let row = GtkBox::new(Orientation::Vertical, 6);
        row.add_css_class("outpost-setting-row");
        let title = Label::new(Some(action.label()));
        title.set_halign(Align::Start);
        title.add_css_class("outpost-setting-title");
        row.append(&title);
        let status = Label::new(Some(&label(saved.binding(action))));
        status.set_halign(Align::Start);
        status.set_wrap(true);
        row.append(&status);
        let buttons = GtkBox::new(Orientation::Horizontal, 8);
        let record = Button::with_label("Record shortcut");
        let save = Button::with_label("Save");
        save.set_sensitive(false);
        let clear = Button::with_label("Clear");
        let restore = Button::with_label("Restore Default");
        for button in [&record, &save, &clear, &restore] {
            button.add_css_class("outpost-setting-action");
            buttons.append(button);
        }
        row.append(&buttons);
        page.append(&row);
        let pending = Rc::new(Cell::new(None::<Binding>));
        record.connect_clicked({
            let active = active.clone();
            let status = status.clone();
            let pending = pending.clone();
            let save = save.clone();
            let page = page.downgrade();
            move |button| {
                let Some(page) = page.upgrade() else {
                    return;
                };
                let active = active.clone();
                let status = status.clone();
                let pending = pending.clone();
                let save = save.clone();
                let button = button.clone();
                settings_work(
                    &page,
                    || send_command("v1 shortcut-record begin\n"),
                    move |result| match result {
                        Ok(()) => {
                            let token = (action, std::time::Instant::now());
                            pending.set(None);
                            save.set_sensitive(false);
                            status.set_text("Press a key or combination… Escape cancels.");
                            button.grab_focus();
                            active.set(Some(token));
                            glib::timeout_add_local_once(Duration::from_secs(15), move || {
                                if active.get() == Some(token) {
                                    active.set(None);
                                    status.set_text(
                                        "Recording timed out. Click Record to try again.",
                                    );
                                }
                            });
                        }
                        Err(error) => status.set_text(&error),
                    },
                );
            }
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        keys.connect_key_pressed({
            let page = page.downgrade();
            let active = active.clone();
            let status = status.clone();
            let pending = pending.clone();
            let save = save.clone();
            move |_, key, _, modifiers| {
                if !active.get().is_some_and(|(current, _)| current == action) {
                    return glib::Propagation::Proceed;
                }
                if key == gdk::Key::Escape {
                    active.set(None);
                    if let Some(page) = page.upgrade() {
                        settings_command(&page, "v1 shortcut-record end\n".into(), |_| {});
                    }
                    status.set_text("Recording canceled.");
                    return glib::Propagation::Stop;
                }
                let raw = key.into_glib();
                if (0xffe1..=0xffee).contains(&raw) || raw == 0xfe03 {
                    return glib::Propagation::Stop;
                }
                let binding = Binding::new(
                    raw,
                    u8::from(modifiers.contains(gdk::ModifierType::SHIFT_MASK))
                        | (u8::from(modifiers.contains(gdk::ModifierType::CONTROL_MASK)) << 1)
                        | (u8::from(modifiers.contains(gdk::ModifierType::ALT_MASK)) << 2)
                        | (u8::from(modifiers.contains(gdk::ModifierType::SUPER_MASK)) << 3),
                );
                match binding.validate() {
                    Ok(()) => {
                        active.set(None);
                        pending.set(Some(binding));
                        let status = status.clone();
                        let control = save.clone();
                        let Some(page) = page.upgrade() else {
                            return glib::Propagation::Stop;
                        };
                        settings_work(
                            &page,
                            || send_command("v1 shortcut-record end\n"),
                            move |result| match result {
                                Ok(()) => {
                                    status.set_text(&format!(
                                        "{} — click Save",
                                        label(Some(binding))
                                    ));
                                    control.set_sensitive(true);
                                    control.grab_focus();
                                }
                                Err(error) => {
                                    status.set_text(&error);
                                    control.set_sensitive(false);
                                }
                            },
                        );
                    }
                    Err(error) => status.set_text(&error),
                }
                glib::Propagation::Stop
            }
        });
        record.add_controller(keys);
        record.connect_has_focus_notify({
            let page = page.downgrade();
            let active = active.clone();
            move |button| {
                if !button.has_focus() && active.get().is_some_and(|(current, _)| current == action)
                {
                    active.set(None);
                    if let Some(page) = page.upgrade() {
                        settings_command(&page, "v1 shortcut-record end\n".into(), |_| {});
                    }
                }
            }
        });
        save.connect_clicked({
            let active = active.clone();
            let status = status.clone();
            let pending = pending.clone();
            let row = row.downgrade();
            move |button| {
                let Some(binding) = pending.get() else {
                    return;
                };
                let Some(row) = row.upgrade() else {
                    return;
                };
                let command = format!("v1 shortcut {} {}\n", action.id(), binding.encode());
                let active = active.clone();
                let status = status.clone();
                let button = button.clone();
                settings_work(
                    &row,
                    move || send_command(&command),
                    move |result| match result {
                        Ok(()) => {
                            active.set(None);
                            status.set_text(&label(Some(binding)));
                            button.set_sensitive(false);
                        }
                        Err(error) => status.set_text(&error),
                    },
                );
            }
        });
        for (button, value, binding) in [
            (clear, "none", None),
            (restore, "default", action.default_binding()),
        ] {
            let status = status.clone();
            let active = active.clone();
            let save = save.clone();
            let pending = pending.clone();
            let row = row.downgrade();
            button.connect_clicked(move |_| {
                let Some(row) = row.upgrade() else {
                    return;
                };
                let command = format!("v1 shortcut {} {value}\n", action.id());
                let status = status.clone();
                let active = active.clone();
                let save = save.clone();
                let pending = pending.clone();
                settings_work(
                    &row,
                    move || send_command(&command),
                    move |result| match result {
                        Ok(()) => {
                            active.set(None);
                            pending.set(None);
                            save.set_sensitive(false);
                            status.set_text(&label(binding));
                        }
                        Err(error) => status.set_text(&error),
                    },
                );
            });
        }
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settle() {
        let until = std::time::Instant::now() + Duration::from_millis(150);
        while std::time::Instant::now() < until {
            while glib::MainContext::default().pending() {
                glib::MainContext::default().iteration(false);
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    #[test]
    #[ignore = "requires an isolated GTK display and OUTPOST_SHORTCUT_TEST=1"]
    fn recorder_captures_saves_clears_and_restores() {
        use std::os::unix::net::UnixListener;
        assert_eq!(env::var("OUTPOST_SHORTCUT_TEST").as_deref(), Ok("1"));
        let socket = outpost_tokens::runtime_path(CONTROL_SOCKET_FILE);
        assert!(
            !socket.exists(),
            "never replace a running compositor socket"
        );
        let listener = UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let server = std::thread::spawn(move || {
            let mut commands = Vec::new();
            let until = std::time::Instant::now() + Duration::from_secs(10);
            while commands.len() < 5 && std::time::Instant::now() < until {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(Duration::from_secs(1)))
                            .unwrap();
                        let mut command = String::new();
                        stream.read_to_string(&mut command).unwrap();
                        commands.push(command);
                        stream.write_all(b"ok\n").unwrap();
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => panic!("{e}"),
                }
            }
            commands
        });
        gtk::init().unwrap();
        let page = editor();
        let scroll = ScrolledWindow::new();
        scroll.set_child(Some(&page));
        let window = gtk::Window::builder()
            .default_width(700)
            .default_height(600)
            .child(&scroll)
            .build();
        window.present();
        while glib::MainContext::default().pending() {
            glib::MainContext::default().iteration(false);
        }
        let row = page
            .first_child()
            .unwrap()
            .next_sibling()
            .unwrap()
            .next_sibling()
            .unwrap();
        let status = row
            .first_child()
            .unwrap()
            .next_sibling()
            .unwrap()
            .downcast::<Label>()
            .unwrap();
        let buttons = status.next_sibling().unwrap();
        let record = buttons.first_child().unwrap().downcast::<Button>().unwrap();
        let save = record.next_sibling().unwrap().downcast::<Button>().unwrap();
        let clear = save.next_sibling().unwrap().downcast::<Button>().unwrap();
        let restore = clear.next_sibling().unwrap().downcast::<Button>().unwrap();
        record.emit_clicked();
        settle();
        let controllers = record.observe_controllers();
        let keys = (0..controllers.n_items())
            .find_map(|i| {
                controllers
                    .item(i)
                    .unwrap()
                    .downcast::<gtk::EventControllerKey>()
                    .ok()
            })
            .unwrap();
        let stopped = keys.emit_by_name::<bool>(
            "key-pressed",
            &[&gdk::Key::F8, &74u32, &gdk::ModifierType::SUPER_MASK],
        );
        assert!(stopped);
        settle();
        assert!(save.is_sensitive());
        assert!(status.text().contains("F8"));
        save.emit_clicked();
        settle();
        assert!(!save.is_sensitive());
        clear.emit_clicked();
        settle();
        assert_eq!(status.text(), "Unassigned");
        restore.emit_clicked();
        settle();
        assert!(status.text().contains("AudioRaiseVolume"));
        window.close();
        assert_eq!(
            server.join().unwrap(),
            [
                "v1 shortcut-record begin\n",
                "v1 shortcut-record end\n",
                "v1 shortcut volume-up ffc5:8\n",
                "v1 shortcut volume-up none\n",
                "v1 shortcut volume-up default\n"
            ]
        );
        fs::remove_file(socket).unwrap();
    }

    #[test]
    fn shortcut_names_are_readable_without_a_display() {
        assert_eq!(label(None), "Unassigned");
        let name = label(Action::Mute.default_binding());
        assert!(name.contains("AudioMute"), "{name}");
        assert_eq!(label(Action::Lock.default_binding()), "Super + l");
    }
}
