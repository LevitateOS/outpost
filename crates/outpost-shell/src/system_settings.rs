//! Overview uses the same settings rows, navigation, and stylesheet as Workspace settings.
use super::*;

pub const NAVIGATION: &[(&str, &str, &str)] = &[
    ("outpost-about-symbolic", "About", "about"),
    (
        "outpost-display-symbolic",
        "Background",
        "overview-background",
    ),
    ("outpost-display-symbolic", "Display", "display"),
    ("outpost-audio-symbolic", "Audio", "audio"),
    ("outpost-network-symbolic", "Network", "network"),
    ("outpost-time-symbolic", "Date & Time", "date-time"),
    ("outpost-keyboard-symbolic", "Keyboard & Input", "input"),
    ("outpost-battery-symbolic", "Power", "power"),
    (
        "outpost-notifications-symbolic",
        "Notifications",
        "notifications",
    ),
    (
        "outpost-accessibility-symbolic",
        "Accessibility",
        "accessibility",
    ),
    ("outpost-privacy-symbolic", "Screen Lock", "screen-lock"),
    (
        "outpost-applications-symbolic",
        "Applications",
        "applications",
    ),
];

pub fn present(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Outpost System Settings")
        .decorated(false)
        .build();
    window.add_css_class("outpost-system-settings-window");
    let css = gtk::CssProvider::new();
    css.load_from_data(".outpost-system-settings-window { background: transparent; }\n.outpost-system-settings-backdrop { background: rgba(0,0,0,0.58); }\n.outpost-system-settings-surface { border-radius: 12px; }");
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 2,
    );
    let backdrop = GtkBox::new(Orientation::Vertical, 0);
    backdrop.add_css_class("outpost-system-settings-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);
    let surface = GtkBox::new(Orientation::Vertical, 0);
    surface.add_css_class("outpost-panel-surface");
    surface.add_css_class("outpost-system-settings-surface");
    surface.set_halign(Align::Center);
    surface.set_valign(Align::Center);
    let width = env::var("OUTPOST_SETTINGS_WIDTH")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(1120);
    let height = env::var("OUTPOST_SETTINGS_HEIGHT")
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(700);
    surface.set_size_request(width, height);
    let (panel, select_page) = settings_panel_for(1, true);
    let request =
        gtk::gio::File::for_path(outpost_tokens::runtime_path("outpost-system-settings-page"));
    let select_requested: Rc<dyn Fn()> = Rc::new(move || {
        if let Ok(page) =
            fs::read_to_string(outpost_tokens::runtime_path("outpost-system-settings-page"))
        {
            select_page(page.trim());
        }
    });
    select_requested();
    if let Ok(monitor) =
        request.monitor_file(gio::FileMonitorFlags::NONE, None::<&gio::Cancellable>)
    {
        let keep = monitor.clone();
        monitor.connect_changed(move |_, _, _, _| {
            let _ = &keep;
            select_requested();
        });
    }
    panel.set_size_request(0, 0);
    panel.set_hexpand(true);
    panel.set_vexpand(true);
    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&panel));
    let close = ui::icon_button("window-close-symbolic", "Close settings");
    close.set_halign(Align::End);
    close.set_valign(Align::Start);
    close.set_margin_top(12);
    close.set_margin_end(12);
    let weak = window.downgrade();
    close.connect_clicked(move |_| {
        if let Some(w) = weak.upgrade() {
            w.close();
        }
    });
    overlay.add_overlay(&close);
    surface.append(&overlay);
    let center = GtkBox::new(Orientation::Horizontal, 0);
    center.set_hexpand(true);
    center.set_vexpand(true);
    center.set_halign(Align::Center);
    center.set_valign(Align::Center);
    center.append(&surface);
    backdrop.append(&center);
    window.set_child(Some(&backdrop));
    let click = GestureClick::new();
    let weak = window.downgrade();
    let content = surface.clone();
    click.connect_released(move |_, _, x, y| {
        if let Some(w) = weak.upgrade() {
            let point = gtk::graphene::Point::new(x as f32, y as f32);
            if content
                .compute_bounds(&backdrop_widget(&w))
                .is_some_and(|bounds| !bounds.contains_point(&point))
            {
                w.close();
            }
        }
    });
    backdrop.add_controller(click);
    let keys = gtk::EventControllerKey::new();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            if let Some(w) = weak.upgrade() {
                w.close();
            }
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(keys);
    window.present();
}

fn backdrop_widget(window: &ApplicationWindow) -> gtk::Widget {
    window.child().unwrap()
}

const SAVERS: &[(&str, &str)] = &[
    ("outpost-drift", "Outpost Grid"),
    ("outpost-tide", "Outpost Tide"),
    ("outpost-aurora", "Outpost Aurora"),
    ("outpost-relay", "Outpost Relay"),
    ("ember-field", "Gravity Field"),
    ("orbit-garden", "Solar Journey"),
];

pub fn ensure_page(stack: &gtk::Stack, page: &str) {
    if stack.child_by_name(page).is_some() {
        return;
    }
    match page {
        "screen-lock" => {
            stack.add_named(&screen_lock_page(), Some(page));
        }
        "overview-background" => {
            stack.add_named(&background_page(), Some(page));
        }
        _ => {}
    }
}

pub fn screen_lock_page() -> GtkBox {
    let page = settings_page(
        "Screen Lock",
        "Choose an idle scene and when your session requires unlocking.",
    );
    let saved = fs::read_to_string(preferences_path()).unwrap_or_default();
    let current = scoped_preference(&saved, 0, "screensaver").unwrap_or_else(|| {
        env::var("OUTPOST_SCREENSAVER").unwrap_or_else(|_| "outpost-drift".into())
    });
    let random_enabled =
        scoped_preference(&saved, 0, "screensaver-random").as_deref() == Some("enabled");
    let pool = scoped_preference(&saved, 0, "screensaver-pool").unwrap_or_else(|| {
        SAVERS
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>()
            .join(",")
    });
    let random = ToggleButton::with_label("Random");
    random.add_css_class("outpost-setting-action");
    random.set_halign(Align::Start);
    random.set_active(random_enabled);
    page.append(&random);
    let description = Label::new(Some("Choose one checked screensaver each time it starts."));
    description.add_css_class("dim-label");
    description.set_halign(Align::Start);
    description.set_wrap(true);
    page.append(&description);
    let allowed = env::var("OUTPOST_ALLOWED_SCREENSAVERS").unwrap_or_default();
    let grid = gtk::FlowBox::new();
    grid.set_selection_mode(gtk::SelectionMode::None);
    grid.set_min_children_per_line(2);
    grid.set_max_children_per_line(3);
    grid.set_homogeneous(true);
    grid.set_column_spacing(8);
    grid.set_row_spacing(8);
    let selected = Rc::new(std::cell::RefCell::new(Vec::<(String, ToggleButton)>::new()));
    let checks = Rc::new(std::cell::RefCell::new(Vec::<gtk::CheckButton>::new()));
    let preview_dir = outpost_tokens::runtime_path("outpost-settings-thumbnails");
    let mut pictures = Vec::new();
    for &(id, name) in SAVERS {
        let button = ToggleButton::new();
        button.add_css_class("outpost-background-tile");
        button.set_active(!random_enabled && current == id);
        button.set_sensitive(allowed.split(',').any(|v| v == id));
        let content = GtkBox::new(Orientation::Vertical, 6);
        let picture = Picture::new();
        picture.set_size_request(180, 104);
        picture.set_can_shrink(true);
        content.append(&picture);
        content.append(&Label::new(Some(name)));
        button.set_child(Some(&content));
        let all = selected.clone();
        let random_button = random.clone();
        let checkboxes = checks.clone();
        let tile_index = selected.borrow().len();
        button.connect_clicked(move |button| {
            if random_button.is_active() {
                if let Some(check) = checkboxes.borrow().get(tile_index) {
                    check.set_active(!check.is_active());
                }
                button.set_active(false);
                return;
            }
            if issue_command(&format!("v1 screensaver {id}\n")) {
                random_button.set_active(false);
                for check in checkboxes.borrow().iter() {
                    check.set_visible(false);
                }
                for (other, item) in all.borrow().iter() {
                    item.set_active(other == id);
                }
            } else {
                button.set_active(!button.is_active());
            }
        });
        selected.borrow_mut().push((id.to_owned(), button.clone()));
        let tile = GtkBox::new(Orientation::Vertical, 4);
        tile.append(&button);
        let check = gtk::CheckButton::with_label("Include in Random");
        check.set_active(pool.split(',').any(|value| value == id));
        check.set_sensitive(allowed.split(',').any(|value| value == id));
        check.set_visible(random_enabled);
        // Guard programmatic rollback so rejecting the final deselection does
        // not send another command through the toggled handler.
        let updating = Rc::new(std::cell::Cell::new(false));
        check.connect_toggled(move |check| {
            if updating.get() {
                return;
            }
            let mode = if check.is_active() {
                "enabled"
            } else {
                "disabled"
            };
            if !issue_command(&format!("v1 screensaver-random-include {id} {mode}\n")) {
                updating.set(true);
                check.set_active(!check.is_active());
                updating.set(false);
            }
        });
        checks.borrow_mut().push(check.clone());
        tile.append(&check);
        grid.insert(&tile, -1);
        pictures.push((picture, preview_dir.join(format!("{id}.png"))));
    }
    random.connect_clicked(move |random| {
        let mode = if random.is_active() {
            "enabled"
        } else {
            "disabled"
        };
        if issue_command(&format!("v1 screensaver-random {mode}\n")) {
            let saved = fs::read_to_string(preferences_path()).unwrap_or_default();
            let current = scoped_preference(&saved, 0, "screensaver")
                .unwrap_or_else(|| "outpost-drift".into());
            for (id, button) in selected.borrow().iter() {
                button.set_active(!random.is_active() && *id == current);
            }
            for check in checks.borrow().iter() {
                check.set_visible(random.is_active());
            }
        } else {
            random.set_active(!random.is_active());
        }
    });
    page.append(&grid);
    // One background job renders through the existing isolated scene renderer.
    // GTK remains responsive and loads each thumbnail only once when ready.
    let mut child = std::process::Command::new("outpost-compositor")
        .arg("--settings-thumbnails")
        .arg(&preview_dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok();
    glib::timeout_add_local(Duration::from_millis(100), move || {
        pictures.retain(|(picture, path)| {
            if path.is_file() {
                picture.set_filename(Some(path));
                false
            } else {
                true
            }
        });
        let finished = child
            .as_mut()
            .is_none_or(|child| child.try_wait().ok().flatten().is_some());
        if finished {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
    let preview = Button::with_label("Preview screensaver");
    preview.add_css_class("outpost-setting-action");
    preview.set_halign(Align::Start);
    preview.connect_clicked(|_| {
        issue_command("v1 screensaver-preview\n");
    });
    page.append(&preview);
    let idle = env::var("OUTPOST_SCREENSAVER_IDLE_SECONDS").unwrap_or_else(|_| "300".into());
    let idle_row = setting_dropdown_row(
        "Start after",
        "Idle time before the screensaver starts.",
        [
            ("1 minute", "60"),
            ("5 minutes", "300"),
            ("10 minutes", "600"),
            ("15 minutes", "900"),
            ("30 minutes", "1800"),
            ("1 hour", "3600"),
        ]
        .map(|(label, value)| {
            (
                label,
                format!("v1 screensaver-idle-seconds {value}\n"),
                idle == value,
            )
        }),
    );
    idle_row
        .set_sensitive(env::var("OUTPOST_SCREENSAVER_IDLE_LOCKED").unwrap_or_default() != "yes");
    page.append(&idle_row);
    let delay = env::var("OUTPOST_SCREENSAVER_LOCK_DELAY_SECONDS").unwrap_or_else(|_| "30".into());
    let delay_row = setting_dropdown_row(
        "Require unlock",
        "Time after the screensaver starts before a password is required.",
        [
            ("Immediately", "0"),
            ("After 5 seconds", "5"),
            ("After 30 seconds", "30"),
            ("After 5 minutes", "300"),
            ("Never", "never"),
        ]
        .map(|(label, value)| {
            (
                label,
                format!("v1 screensaver-lock-delay-seconds {value}\n"),
                delay == value,
            )
        }),
    );
    delay_row.set_sensitive(
        env::var("OUTPOST_SCREENSAVER_LOCK_DELAY_LOCKED").unwrap_or_default() != "yes",
    );
    page.append(&delay_row);
    page
}

pub fn background_page() -> GtkBox {
    let page = settings_page(
        "Overview background",
        "Choose the background behind your Workspaces.",
    );
    let selected = Rc::new(std::cell::RefCell::new(
        env::var("OUTPOST_OVERVIEW_BACKGROUND").unwrap_or_else(|_| "default".into()),
    ));
    let other = Rc::new(std::cell::RefCell::new(
        env::var("OUTPOST_WORKSPACE_BACKGROUND").unwrap_or_else(|_| "default".into()),
    ));
    let registry = Rc::new(BackgroundCatalogRegistry::default());
    let (catalog, grid) = background_catalog_row(
        "Backgrounds",
        "Changes are saved automatically.",
        "overview-background",
        selected.clone(),
        other.clone(),
        registry.clone(),
    );
    page.append(&catalog);
    page.append(&background_import_row_for(
        grid,
        selected,
        other,
        registry,
        "overview-background",
    ));
    let login = Button::with_label("Use this background for login");
    login.add_css_class("outpost-setting-action");
    login.set_halign(Align::Start);
    login.set_sensitive(env::var_os("OUTPOST_LOGIN_BACKGROUND_LOCKED").is_none());
    login.connect_clicked(|_| {
        issue_command("v1 overview-background-for-login\n");
    });
    page.append(&login);
    page
}

#[cfg(test)]
mod tests {
    use super::*;
    fn descendants(widget: &gtk::Widget) -> Vec<gtk::Widget> {
        let mut result = vec![widget.clone()];
        let mut child = widget.first_child();
        while let Some(current) = child {
            result.extend(descendants(&current));
            child = current.next_sibling();
        }
        result
    }
    fn settle() {
        let until = std::time::Instant::now() + Duration::from_millis(350);
        while std::time::Instant::now() < until {
            while glib::MainContext::default().pending() {
                glib::MainContext::default().iteration(false);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    #[test]
    fn system_navigation_contains_only_session_settings() {
        assert_eq!(
            NAVIGATION
                .iter()
                .map(|(_, _, page)| *page)
                .collect::<Vec<_>>(),
            outpost_tokens::GLOBAL_SETTINGS_PAGES
        );
        assert_eq!(SAVERS.len(), 6);
    }
    #[test]
    #[ignore = "requires a native GTK display; exports review images when requested"]
    fn native_settings_widget_review() {
        gtk::init().unwrap();
        let app = Application::builder()
            .application_id("org.resf.outpost.WidgetReview")
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        build_ui(&app, 0);
        settle();
        let window = app.windows().into_iter().next().unwrap();
        let widgets = descendants(window.upcast_ref());
        let stack = widgets
            .iter()
            .find_map(|w| w.clone().downcast::<gtk::Stack>().ok())
            .unwrap();
        assert!(
            stack.child_by_name("screen-lock").is_none(),
            "heavy pages must load lazily"
        );
        assert!(stack.child_by_name("overview-background").is_none());
        for &(_, _, name) in NAVIGATION {
            ensure_page(&stack, name);
            stack.set_visible_child_name(name);
            settle();
            let page = stack.visible_child().unwrap();
            assert!(page.width() > 0 && page.height() > 0);
            let children = descendants(&page);
            if name == "display" {
                assert!(children.iter().any(|w| w.is::<gtk::MenuButton>()));
            }
            if name == "input" {
                assert!(children.iter().any(|w| w.is::<gtk::Switch>()));
            }
            if name == "accessibility" {
                assert_eq!(children.iter().filter(|w| w.is::<gtk::Switch>()).count(), 2);
            }
            if name == "screen-lock" {
                assert_eq!(
                    children.iter().filter(|w| w.is::<ToggleButton>()).count(),
                    6
                );
            }
            if let Some(directory) = env::var_os("OUTPOST_UI_REVIEW_DIR") {
                fs::create_dir_all(&directory).unwrap();
                let snapshot = gtk::Snapshot::new();
                let paintable = gtk::WidgetPaintable::new(Some(&window));
                paintable.snapshot(
                    &snapshot,
                    f64::from(window.width()),
                    f64::from(window.height()),
                );
                let node = snapshot.to_node().unwrap();
                let texture = window.renderer().unwrap().render_texture(&node, None);
                texture
                    .save_to_png(PathBuf::from(directory).join(format!("native-{name}.png")))
                    .unwrap();
            }
        }
        window.close();
        settle();
    }
}
