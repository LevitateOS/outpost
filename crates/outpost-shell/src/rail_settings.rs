//! Per-Workspace rail layout using the existing native surface and preference path.
use super::*;
use outpost_tokens::{RAIL_MAX_WIDTH, RAIL_MIN_WIDTH};
use std::cell::RefCell;

pub(super) fn configuration(workspace: usize) -> (String, i32) {
    let text = fs::read_to_string(preferences_path()).unwrap_or_default();
    let edge = scoped_preference(&text, workspace, "rail-edge")
        .filter(|s| matches!(s.as_str(), "left" | "right" | "top" | "bottom"))
        .unwrap_or_else(|| "left".into());
    let size = scoped_preference(&text, workspace, "rail-size")
        .and_then(|s| s.parse::<i32>().ok())
        .and_then(outpost_tokens::saved_rail_width)
        .unwrap_or(RAIL_WIDTH);
    (edge, size)
}

pub fn controls(workspace: usize) -> GtkBox {
    let (edge, size) = configuration(workspace);
    let content = GtkBox::new(Orientation::Vertical, 12);
    content.append(&setting_dropdown_row(
        "Rail location",
        "Choose an edge for this Workspace's rail.",
        [
            ("Left", "left"),
            ("Right", "right"),
            ("Top", "top"),
            ("Bottom", "bottom"),
        ]
        .map(|(title, value)| (title, format!("v1 rail-edge {value}\n"), edge == value)),
    ));
    let row = GtkBox::new(Orientation::Vertical, 8);
    row.add_css_class("outpost-setting-row");
    let title = Label::new(Some("Rail size"));
    title.add_css_class("outpost-card-title");
    title.set_xalign(0.0);
    row.append(&title);
    let detail = Label::new(Some(
        "Adjust thickness; icons keep a readable minimum size.",
    ));
    detail.set_xalign(0.0);
    detail.add_css_class("outpost-card-detail");
    row.append(&detail);
    let scale = GtkScale::with_range(
        Orientation::Horizontal,
        RAIL_MIN_WIDTH as f64,
        RAIL_MAX_WIDTH as f64,
        2.0,
    );
    scale.set_digits(0);
    scale.set_draw_value(true);
    scale.set_value(size as f64);
    scale.add_mark(RAIL_WIDTH as f64, PositionType::Bottom, Some("Default"));
    // Observe the native range gesture without claiming it. Applying the setting
    // disables the control and repositions its popup, so wait until release.
    let held = Rc::new(Cell::new(false));
    let events = gtk::EventControllerLegacy::new();
    events.set_propagation_phase(gtk::PropagationPhase::Capture);
    let pointer_held = held.clone();
    events.connect_event(move |_, event| {
        match event.event_type() {
            gtk::gdk::EventType::ButtonPress | gtk::gdk::EventType::TouchBegin => {
                pointer_held.set(true);
            }
            gtk::gdk::EventType::ButtonRelease
            | gtk::gdk::EventType::TouchEnd
            | gtk::gdk::EventType::TouchCancel => pointer_held.set(false),
            _ => {}
        }
        glib::Propagation::Proceed
    });
    scale.add_controller(events);
    let pending = Rc::new(std::cell::RefCell::new(None::<glib::SourceId>));
    let accepted = Rc::new(Cell::new(size));
    scale.connect_value_changed(move |scale| {
        if let Some(source) = pending.borrow_mut().take() {
            source.remove();
        }
        let value = scale.value().round() as i32;
        if value == accepted.get() {
            return;
        }
        let weak = scale.downgrade();
        let pending_again = pending.clone();
        let accepted = accepted.clone();
        let held = held.clone();
        *pending.borrow_mut() = Some(glib::timeout_add_local(
            Duration::from_millis(180),
            move || {
                let Some(scale) = weak.upgrade() else {
                    pending_again.borrow_mut().take();
                    return glib::ControlFlow::Break;
                };
                if held.get() {
                    return glib::ControlFlow::Continue;
                }
                pending_again.borrow_mut().take();
                let accepted = accepted.clone();
                let reset = scale.clone();
                let focused = scale.has_focus();
                settings_command(&scale, format!("v1 rail-size {value}\n"), move |ok| {
                    if ok {
                        accepted.set(value);
                    } else {
                        reset.set_value(accepted.get() as f64);
                    }
                    if focused {
                        reset.grab_focus();
                    }
                });
                glib::ControlFlow::Break
            },
        ));
    });
    row.append(&scale);
    content.append(&row);
    content
}

pub struct Layout {
    pub rail: GtkBox,
    pub running: GtkBox,
    pub spacer: GtkBox,
    pub status: GtkBox,
    pub tray: GtkBox,
    pub separator: Separator,
    pub panels: Vec<ui::PanelButton>,
}

pub fn watch(workspace: usize, window: &ApplicationWindow, layout: Layout) {
    let provider = gtk::CssProvider::new();
    gtk::style_context_add_provider_for_display(
        &gtk::prelude::WidgetExt::display(window),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 2,
    );
    let weak = window.downgrade();
    let previous = Rc::new(RefCell::new(None));
    let apply = Rc::new(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let config = configuration(workspace);
        if previous.borrow().as_ref() == Some(&config) {
            return;
        }
        *previous.borrow_mut() = Some(config.clone());
        let (edge, size) = config;
        let horizontal = matches!(edge.as_str(), "top" | "bottom");
        let orientation = if horizontal {
            Orientation::Horizontal
        } else {
            Orientation::Vertical
        };
        for panel in &layout.panels {
            panel.refresh_size();
            panel.popover().set_position(match edge.as_str() {
                "right" => PositionType::Left,
                "top" => PositionType::Bottom,
                "bottom" => PositionType::Top,
                _ => PositionType::Right,
            });
        }
        for container in [&layout.rail, &layout.running, &layout.status, &layout.tray] {
            container.set_orientation(orientation);
        }
        layout.separator.set_orientation(if horizontal {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        });
        layout.spacer.set_hexpand(horizontal);
        layout.spacer.set_vexpand(!horizontal);
        layout.rail.set_size_request(
            if horizontal { -1 } else { size },
            if horizontal { size } else { -1 },
        );
        layout.status.set_size_request(-1, -1);
        layout.tray.set_size_request(-1, -1);
        layout.status.set_halign(if horizontal {
            Align::Fill
        } else {
            Align::Center
        });
        layout.status.set_valign(if horizontal {
            Align::Center
        } else {
            Align::Fill
        });
        layout.tray.set_halign(Align::Center);
        layout.tray.set_valign(Align::Center);
        let ratio = size as f64 / RAIL_WIDTH as f64;
        let padding = (6.0 * ratio).floor() as i32;
        let target = size - 2 * padding;
        let status_target = (28.0 * ratio).round() as i32;
        let icon = icon_size(size, 24);
        let status_icon = icon_size(size, 20);
        provider.load_from_data(&format!(".outpost-rail {{ padding: {padding}px; }} .outpost-rail > button, .outpost-rail .outpost-running-windows > button {{ min-width: {target}px; min-height: {target}px; }} .outpost-rail button.outpost-status-button {{ min-width: {status_target}px; min-height: {status_target}px; }} .outpost-rail button.outpost-date-button {{ padding: 0px 2px; }} .outpost-rail .outpost-date-day {{ font-size: {}px; }} .outpost-rail .outpost-date-time {{ font-size: {}px; }}", (9.0*ratio).round(), (11.0*ratio).round()));
        fn resize_icons(widget: &gtk::Widget, normal: i32, small: i32, status: bool) {
            if widget.is::<Button>() {
                widget.set_size_request(-1, -1);
            }
            if widget.is::<gtk::Popover>() {
                return;
            }
            let status = status || widget.has_css_class("outpost-status-button");
            if let Some(image) = widget.downcast_ref::<Image>() {
                image.set_pixel_size(if status { small } else { normal });
            }
            let mut child = widget.first_child();
            while let Some(current) = child {
                child = current.next_sibling();
                resize_icons(&current, normal, small, status);
            }
        }
        resize_icons(layout.rail.upcast_ref(), icon, status_icon, false);
        // A compositor configure can arrive before the preference monitor has
        // reduced GTK's minimum size. Reassert the desired toplevel size after
        // updating the widgets, rather than retaining that larger allocation.
        let display = gtk::prelude::WidgetExt::display(&window);
        let monitor = window
            .surface()
            .and_then(|surface| display.monitor_at_surface(&surface))
            .or_else(|| {
                display
                    .monitors()
                    .item(0)
                    .and_downcast::<gtk::gdk::Monitor>()
            });
        if let Some(monitor) = monitor {
            let output = monitor.geometry();
            window.set_default_size(
                if horizontal { output.width() } else { size },
                if horizontal { size } else { output.height() },
            );
        }
        window.queue_resize();
    });
    apply();
    if let Some(parent) = preferences_path().parent()
        && let Ok(monitor) = gio::File::for_path(parent)
            .monitor_directory(gio::FileMonitorFlags::NONE, None::<&gio::Cancellable>)
    {
        let retained = monitor.clone();
        monitor.connect_changed(move |_, file, _, _| {
            let _ = &retained;
            if file.path().as_deref() == Some(preferences_path().as_path()) {
                apply();
            }
        });
    }
}

// Keep small rails legible; even logical sizes avoid arbitrary one-pixel steps
// through the symbolic icon theme. GTK still renders at the output scale.
fn icon_size(rail_size: i32, minimum: i32) -> i32 {
    ((minimum as f64 * rail_size as f64 / RAIL_WIDTH as f64 / 2.0).round() as i32 * 2).max(minimum)
}

pub fn scale_running_icon(workspace: usize, button: &Button) {
    button.set_size_request(-1, -1);
    if let Some(image) = button.child().and_then(|w| w.downcast::<Image>().ok()) {
        image.set_pixel_size(icon_size(configuration(workspace).1, 24));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overview::tests::{capture, descendants, settle, window};

    #[test]
    fn small_rail_icons_remain_readable() {
        for size in RAIL_MIN_WIDTH..=RAIL_MAX_WIDTH {
            for minimum in [20, 24] {
                let pixels = icon_size(size, minimum);
                assert!(pixels >= minimum);
                assert_eq!(pixels % 2, 0);
                assert!(pixels <= size - 12);
            }
        }
    }

    #[test]
    #[ignore = "requires private tools/test-overview-ui.sh"]
    fn native_size_slider_drag() {
        use crate::overview::tests::{key, pointer};
        use std::sync::{Arc, Mutex};
        gtk::init().unwrap();
        let requests = Arc::new(Mutex::new(Vec::<String>::new()));
        let received = requests.clone();
        let listener = std::os::unix::net::UnixListener::bind(outpost_tokens::runtime_path(
            CONTROL_SOCKET_FILE,
        ))
        .unwrap();
        let server = std::thread::spawn(move || {
            let mut index = 0;
            while index < 3 {
                let (mut stream, _) = listener.accept().unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut request = String::new();
                stream.read_to_string(&mut request).unwrap();
                if !request.starts_with("v1 rail-size ") {
                    stream.write_all(b"ok\n").unwrap();
                    continue;
                }
                received.lock().unwrap().push(request);
                stream
                    .write_all(if index == 2 {
                        b"error Test rejection\n"
                    } else {
                        b"ok\n"
                    })
                    .unwrap();
                index += 1;
            }
        });
        let app = Application::builder()
            .application_id("org.resf.outpost.RailSliderTest")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        build_ui(&app, 1);
        for w in app.windows() {
            w.close();
        }
        fs::create_dir_all(preferences_path().parent().unwrap()).unwrap();
        fs::write(preferences_path(), "workspace.1.rail-size=56\n").unwrap();
        let content = controls(1);
        content.set_valign(Align::Center);
        content.set_margin_start(80);
        content.set_margin_end(80);
        let scale = descendants(content.upcast_ref())
            .into_iter()
            .find_map(|w| w.downcast::<GtkScale>().ok())
            .unwrap();
        let w = ApplicationWindow::builder()
            .application(&app)
            .child(&content)
            .build();
        w.fullscreen();
        w.present();
        settle();
        let r = scale.compute_bounds(&w).unwrap();
        let range = scale.range_rect();
        let (start, end) = (range.x(), range.x() + range.width());
        let y = (r.y() + range.y() as f32 + range.height() as f32 / 2.0) as i32;
        let x =
            |fraction: f64| (r.x() as f64 + start as f64 + (end - start) as f64 * fraction) as i32;
        // Pause mid-drag longer than the save debounce, then reach the endpoint.
        pointer((x(0.5), y), 0);
        pointer((x(0.5), y), 1);
        pointer((x(0.75), y), 1);
        assert!(scale.is_sensitive());
        assert!(
            requests.lock().unwrap().is_empty(),
            "drag must not save before release"
        );
        pointer((x(1.0), y), 1);
        assert_eq!(scale.value(), scale.adjustment().upper());
        pointer((x(1.0), y), 0);
        settle();
        assert_eq!(requests.lock().unwrap().len(), 1);
        // Keyboard endpoints still save, and rejection restores the accepted value.
        scale.grab_focus();
        key(0xff50, true);
        key(0xff50, false);
        settle();
        assert_eq!(scale.value(), scale.adjustment().lower());
        key(0xff57, true);
        key(0xff57, false);
        settle();
        assert_eq!(scale.value(), scale.adjustment().lower());
        assert_eq!(requests.lock().unwrap().len(), 3);
        server.join().unwrap();
        w.close();
        settle();
    }

    #[test]
    #[ignore = "requires private tools/test-overview-ui.sh"]
    fn native_rail_shrinks_with_settings_open() {
        gtk::init().unwrap();
        let app = Application::builder()
            .application_id("org.resf.outpost.RailResizeTest")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        let path = preferences_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "workspace.1.rail-edge=top\nworkspace.1.rail-size=68\n",
        )
        .unwrap();
        build_ui(&app, 1);
        let w = window(&app, "Outpost Shell Workspace 1");
        // Simulate the initial compositor allocation only. Subsequent changes
        // must converge without the test repairing GTK's preferred size.
        w.set_default_size(1280, 68);
        settle();
        let rail = w.child().unwrap();
        let popup = descendants(&rail)
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Popover>().ok())
            .find(|p| p.parent().and_then(|w| w.tooltip_text()).as_deref() == Some("Settings"))
            .unwrap();
        popup.popup();
        settle();
        for size in [44, 68, 44, 56, 44] {
            fs::write(
                &path,
                format!("workspace.1.rail-edge=top\nworkspace.1.rail-size={size}\n"),
            )
            .unwrap();
            settle();
            assert_eq!(
                w.height(),
                size,
                "live rail must adopt the latest thickness"
            );
            assert!(popup.is_mapped());
            for button in descendants(&rail)
                .iter()
                .filter(|w| w.is::<Button>() && w.parent().as_ref() == Some(&rail))
            {
                let bounds = button.compute_bounds(&w).unwrap();
                assert!(bounds.y() >= 0.0 && bounds.y() + bounds.height() <= size as f32);
            }
        }
        capture(&w, "rail-live-shrink");
        for window in app.windows() {
            window.close();
        }
        settle();
    }

    #[test]
    #[ignore = "requires private tools/test-overview-ui.sh"]
    fn native_rail_edges_and_sizes() {
        gtk::init().unwrap();
        let app = Application::builder()
            .application_id("org.resf.outpost.RailTest")
            .flags(gio::ApplicationFlags::NON_UNIQUE)
            .build();
        app.register(None::<&gio::Cancellable>).unwrap();
        let path = preferences_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            "workspace.1.rail-edge=left\nworkspace.1.rail-size=56\n",
        )
        .unwrap();
        build_ui(&app, 1);
        settle();
        let w = window(&app, "Outpost Shell Workspace 1");
        for edge in ["left", "right", "top", "bottom"] {
            for size in [RAIL_MIN_WIDTH, RAIL_WIDTH, RAIL_MAX_WIDTH] {
                fs::write(
                    &path,
                    format!("workspace.1.rail-edge={edge}\nworkspace.1.rail-size={size}\n"),
                )
                .unwrap();
                settle();
                let horizontal = matches!(edge, "top" | "bottom");

                let rail = w.child().unwrap().downcast::<GtkBox>().unwrap();
                assert_eq!(
                    rail.orientation(),
                    if horizontal {
                        Orientation::Horizontal
                    } else {
                        Orientation::Vertical
                    }
                );
                let actual = if horizontal { w.height() } else { w.width() };
                if actual > size {
                    for child in descendants(rail.upcast_ref())
                        .iter()
                        .filter(|w| w.is::<Button>())
                    {
                        eprintln!(
                            "rail fit: {:?} {}x{} minimum {:?}",
                            child.tooltip_text(),
                            child.width(),
                            child.height(),
                            child.measure(
                                if horizontal {
                                    Orientation::Vertical
                                } else {
                                    Orientation::Horizontal
                                },
                                -1
                            )
                        );
                    }
                }
                assert!(
                    actual <= size,
                    "{edge} requested {size}, allocated {actual}"
                );
                let controls = descendants(rail.upcast_ref());
                let date = controls
                    .iter()
                    .find(|w| w.has_css_class("outpost-date-button"))
                    .unwrap();
                let overview = controls
                    .iter()
                    .find(|w| w.tooltip_text().as_deref() == Some("Show Overview"))
                    .unwrap();
                let clock = date.clone().downcast::<Button>().unwrap().child().unwrap();
                let weekday = clock.first_child().unwrap().downcast::<Label>().unwrap();
                let calendar_date = weekday.next_sibling().unwrap();
                let time = calendar_date.next_sibling().unwrap();
                assert!(weekday.has_css_class("outpost-date-weekday"));
                assert!(!weekday.text().is_empty());
                let day_bounds = weekday.compute_bounds(date).unwrap();
                let date_bounds = calendar_date.compute_bounds(date).unwrap();
                let time_bounds = time.compute_bounds(date).unwrap();
                assert!(day_bounds.y() + day_bounds.height() <= date_bounds.y());
                assert!(date_bounds.y() + date_bounds.height() <= time_bounds.y());
                assert!(day_bounds.y() >= 0.0);
                assert!(time_bounds.y() + time_bounds.height() <= date.height() as f32);
                let first = overview.compute_bounds(&w).unwrap();
                let last = date.compute_bounds(&w).unwrap();
                assert!(if horizontal {
                    last.x() > first.x()
                } else {
                    last.y() > first.y()
                });
                let expected = match edge {
                    "right" => PositionType::Left,
                    "top" => PositionType::Bottom,
                    "bottom" => PositionType::Top,
                    _ => PositionType::Right,
                };
                for popup in controls
                    .iter()
                    .filter(|w| {
                        w.has_css_class("outpost-panel")
                            || w.has_css_class("outpost-status-popover")
                    })
                    .filter_map(|w| w.downcast_ref::<gtk::Popover>())
                {
                    assert_eq!(popup.position(), expected);
                    if ["Files", "Settings", "Audio"].contains(
                        &popup
                            .parent()
                            .unwrap()
                            .tooltip_text()
                            .unwrap_or_default()
                            .as_str(),
                    ) {
                        popup.popup();
                        settle();
                        assert!(popup.is_mapped(), "{edge}/{size}: panel must remain open");
                        let monitor = popup
                            .display()
                            .monitors()
                            .item(0)
                            .and_downcast::<gtk::gdk::Monitor>()
                            .unwrap()
                            .geometry();
                        let available_height = monitor.height() - if horizontal { size } else { 0 };
                        assert!(
                            popup.height()
                                <= outpost_tokens::workflow_panel_height(available_height),
                            "{edge}/{size}: popup exceeds compositor height allowance"
                        );
                        popup.popdown();
                        settle();
                    }
                }
                if size == RAIL_WIDTH || size == RAIL_MIN_WIDTH {
                    capture(&w, &format!("rail-{edge}-{size}"));
                }
            }
        }
        for w in app.windows() {
            w.close();
        }
        settle();
    }
}
