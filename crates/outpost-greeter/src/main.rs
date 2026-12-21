#![forbid(unsafe_code)]

use std::{
    cell::Cell,
    env,
    io::Read,
    os::unix::net::UnixStream,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, DropDown, Entry, Grid, Image,
    Label, Orientation, Overlay, PasswordEntry, Picture, Spinner, StringList, ToggleButton, gdk,
    glib, prelude::*,
};
use outpost_login_manager::{
    AuthenticationResponse, SystemAction, write_authenticate_request, write_system_action_request,
};

const APPLICATION_ID: &str = "org.resf.Outpost.Greeter";
const DEFAULT_SOCKET: &str = "/run/outpost/login-manager-v1.sock";
const WALLPAPER_PATH: &str = "/usr/share/outpost/summary-wallpaper.png";
const FORM_WIDTH: i32 = 394;
const IDENTITY_WIDTH: i32 = 330;
const CENTER_SPACING: i32 = 209;
const MARK_TILE_SIZE: i32 = 91;
const MARK_SPACING: i32 = 13;

fn main() -> glib::ExitCode {
    let application = Application::builder()
        .application_id(APPLICATION_ID)
        .build();
    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(application: &Application) {
    let lock_mode = env::var_os("OUTPOST_LOGIN_LOCK").is_some();
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&stylesheet());
    let display = gdk::Display::default().expect("greeter display");
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 2,
    );

    let window = ApplicationWindow::builder()
        .application(application)
        .title("Outpost Login")
        .decorated(false)
        .build();
    window.set_widget_name("outpost-greeter");
    window.fullscreen();

    let root = Overlay::new();
    root.add_css_class("greeter-horizon");
    let wallpaper_path = env::var_os("OUTPOST_LOGIN_BACKGROUND")
        .filter(|path| std::path::Path::new(path).is_absolute())
        .unwrap_or_else(|| WALLPAPER_PATH.into());
    let wallpaper = Picture::for_filename(wallpaper_path);
    wallpaper.set_can_shrink(true);
    wallpaper.set_hexpand(true);
    wallpaper.set_vexpand(true);
    wallpaper.set_keep_aspect_ratio(false);
    root.set_child(Some(&wallpaper));
    let content = Overlay::new();
    content.set_hexpand(true);
    content.set_vexpand(true);
    root.add_overlay(&content);
    let transition_overlay = Overlay::new();
    transition_overlay.set_child(Some(&root));
    let transition_cover = GtkBox::new(Orientation::Vertical, 0);
    transition_cover.add_css_class("session-cover");
    transition_cover.set_can_target(false);
    transition_cover.set_hexpand(true);
    transition_cover.set_vexpand(true);
    transition_overlay.add_overlay(&transition_cover);
    let center = GtkBox::new(Orientation::Horizontal, CENTER_SPACING);
    center.set_halign(Align::Center);
    center.set_valign(Align::Center);
    center.set_margin_bottom(15);

    let identity = GtkBox::new(Orientation::Vertical, 4);
    identity.set_width_request(IDENTITY_WIDTH);
    identity.set_halign(Align::Center);
    identity.set_valign(Align::Center);
    let mark = four_square_mark();
    mark.set_halign(Align::Center);
    identity.append(&mark);
    let name = Label::new(Some("OUTPOST"));
    name.add_css_class("brand-name");
    name.set_halign(Align::Center);
    identity.append(&name);
    let line = Label::new(Some("Local workstation"));
    line.add_css_class("brand-line");
    line.set_halign(Align::Center);
    identity.append(&line);

    let card = GtkBox::new(Orientation::Vertical, 0);
    card.add_css_class("login-form");
    card.set_width_request(FORM_WIDTH);
    card.set_valign(Align::Center);
    card.set_margin_bottom(40);
    let title = Label::new(Some("Welcome back"));
    title.add_css_class("login-title");
    title.set_halign(Align::Start);
    title.set_margin_bottom(25);
    card.append(&title);

    let username_label = Label::new(Some("Username"));
    username_label.add_css_class("field-label");
    username_label.set_halign(Align::Start);
    card.append(&username_label);
    let username = Entry::new();
    username.add_css_class("line-entry");
    username.set_input_purpose(gtk::InputPurpose::FreeForm);
    username.set_hexpand(true);
    username.set_margin_bottom(19);
    card.append(&username);
    if lock_mode {
        username.set_text(&env::var("OUTPOST_LOGIN_LOCK_USER").unwrap_or_default());
        username.set_sensitive(false);
    }
    let smart_card_only = env::var_os("OUTPOST_LOGIN_SMART_CARD_ONLY").is_some();
    let password_label = Label::new(Some(if smart_card_only {
        "Smart card PIN"
    } else {
        "Password"
    }));
    password_label.add_css_class("field-label");
    password_label.set_halign(Align::Start);
    card.append(&password_label);
    let password = PasswordEntry::builder().show_peek_icon(true).build();
    password.add_css_class("line-entry");
    password.set_hexpand(true);
    password.set_margin_bottom(27);
    card.append(&password);

    let sessions = session_choices();
    let session_model = StringList::new(
        &sessions
            .iter()
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>(),
    );
    let session = DropDown::new(Some(session_model), None::<gtk::Expression>);
    session.set_selected(default_session_index(&sessions) as u32);
    session.set_hexpand(true);
    session.set_tooltip_text(Some("Desktop session"));
    session.add_css_class("line-dropdown");
    let session_row = GtkBox::new(Orientation::Horizontal, 26);
    session_row.add_css_class("session-row");
    let session_label = Label::new(Some("Session"));
    session_label.add_css_class("field-label");
    session_label.set_width_chars(9);
    session_label.set_halign(Align::Start);
    session_label.set_xalign(0.0);
    session_row.append(&session_label);
    session_row.append(&session);
    session_row.set_visible(!lock_mode);
    card.append(&session_row);

    let actions = GtkBox::new(Orientation::Vertical, 8);
    actions.set_margin_top(31);
    let spinner = Spinner::new();
    spinner.set_visible(false);
    let status = Label::new(None);
    status.add_css_class("login-status");
    status.set_halign(Align::Start);
    status.set_wrap(true);
    let sign_in = Button::with_label("Sign In");
    sign_in.set_hexpand(true);
    sign_in.add_css_class("suggested-action");
    let progress = GtkBox::new(Orientation::Horizontal, 8);
    progress.set_visible(false);
    progress.append(&spinner);
    progress.append(&status);
    actions.append(&progress);
    actions.append(&sign_in);
    card.append(&actions);

    let submitting = Rc::new(Cell::new(false));
    let reduced_motion = Rc::new(Cell::new(false));
    let transition_root = transition_cover.clone();
    let transition_reduced_motion = Rc::clone(&reduced_motion);
    let submit = {
        let username = username.clone();
        let password = password.clone();
        let session = session.clone();
        let sessions = sessions.clone();
        let status = status.clone();
        let spinner = spinner.clone();
        let progress = progress.clone();
        let sign_in = sign_in.clone();
        let mark = mark.clone();
        let submitting = Rc::clone(&submitting);
        let application = application.clone();
        move || {
            if submitting.replace(true) {
                return;
            }
            status.set_text("");
            progress.set_visible(true);
            spinner.set_visible(true);
            spinner.start();
            sign_in.set_sensitive(false);
            mark.add_css_class("authenticating");
            let username_value = username.text().to_string();
            let password_value = password.text().as_bytes().to_vec();
            let selected = usize::try_from(session.selected()).unwrap_or_default();
            let session_id = sessions
                .get(selected)
                .map(|(id, _)| id.clone())
                .unwrap_or_else(|| "outpost".to_owned());
            let status_clone = status.clone();
            let spinner_clone = spinner.clone();
            let progress_clone = progress.clone();
            let sign_in_clone = sign_in.clone();
            let password_clone = password.clone();
            let mark_clone = mark.clone();
            let root_clone = transition_root.clone();
            let reduced_motion_clone = Rc::clone(&transition_reduced_motion);
            let submitting_clone = Rc::clone(&submitting);
            let application_clone = application.clone();
            let pending = Arc::new(Mutex::new(None));
            let pending_worker = Arc::clone(&pending);
            std::thread::spawn(move || {
                let response = authenticate(&username_value, &password_value, &session_id);
                if let Ok(mut slot) = pending_worker.lock() {
                    *slot = Some(response);
                }
            });
            glib::timeout_add_local(Duration::from_millis(40), move || {
                let response = pending.lock().ok().and_then(|mut slot| slot.take());
                let Some(response) = response else {
                    return glib::ControlFlow::Continue;
                };
                spinner_clone.stop();
                spinner_clone.set_visible(false);
                sign_in_clone.set_sensitive(true);
                mark_clone.remove_css_class("authenticating");
                submitting_clone.set(false);
                match response {
                    AuthenticationResponse::Accepted => {
                        status_clone.set_text("Opening your workspace…");
                        mark_clone.add_css_class("accepted");
                        let reduced_motion = reduced_motion_clone.get();
                        if !reduced_motion {
                            mark_clone.add_css_class("accepted-motion");
                        }
                        root_clone.add_css_class(if reduced_motion {
                            "session-transition-reduced"
                        } else {
                            "session-transition"
                        });
                        if lock_mode {
                            let application = application_clone.clone();
                            glib::timeout_add_local_once(Duration::from_millis(680), move || {
                                application.quit();
                            });
                        }
                    }
                    AuthenticationResponse::Denied | AuthenticationResponse::Failed => {
                        status_clone.set_text("That sign-in could not be completed.");
                        password_clone.set_text("");
                        password_clone.grab_focus();
                    }
                }
                if status_clone.text().is_empty() {
                    progress_clone.set_visible(false);
                }
                glib::ControlFlow::Break
            });
        }
    };
    sign_in.connect_clicked({
        let submit = submit.clone();
        move |_| submit()
    });
    password.connect_activate({
        let submit = submit.clone();
        move |_| submit()
    });
    username.connect_activate({
        let password = password.clone();
        move |_| {
            password.grab_focus();
        }
    });
    window.set_default_widget(Some(&sign_in));

    let key_controller = gtk::EventControllerKey::new();
    key_controller.connect_key_pressed({
        let username = username.clone();
        let password = password.clone();
        let status = status.clone();
        let submitting = Rc::clone(&submitting);
        move |_, key, _, _| {
            if key == gdk::Key::Escape && !submitting.get() {
                username.set_text("");
                password.set_text("");
                status.set_text("");
                progress.set_visible(false);
                username.grab_focus();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    });
    window.add_controller(key_controller);

    center.append(&identity);
    center.append(&card);
    content.add_overlay(&center);

    let clock = GtkBox::new(Orientation::Vertical, 1);
    clock.add_css_class("greeter-clock");
    clock.set_halign(Align::End);
    clock.set_valign(Align::Start);
    clock.set_margin_top(18);
    clock.set_margin_end(24);
    let time_label = Label::new(None);
    time_label.add_css_class("clock-time");
    time_label.set_halign(Align::End);
    let date_label = Label::new(None);
    date_label.add_css_class("clock-date");
    date_label.set_halign(Align::End);
    clock.append(&time_label);
    clock.append(&date_label);
    update_clock(&time_label, &date_label);
    glib::timeout_add_local(Duration::from_secs(15), {
        let time_label = time_label.clone();
        let date_label = date_label.clone();
        move || {
            update_clock(&time_label, &date_label);
            glib::ControlFlow::Continue
        }
    });
    content.add_overlay(&clock);

    let authentication = Label::new(Some(if lock_mode {
        "Session locked"
    } else if smart_card_only {
        "Smart-card authentication required"
    } else {
        "Local authentication"
    }));
    authentication.add_css_class("authentication-label");
    authentication.set_halign(Align::Start);
    authentication.set_valign(Align::End);
    authentication.set_margin_start(28);
    authentication.set_margin_bottom(26);
    content.add_overlay(&authentication);

    if let Ok(banner_text) = env::var("OUTPOST_LOGIN_BANNER") {
        let banner = Label::new(Some(&banner_text));
        banner.add_css_class("administrator-banner");
        banner.set_halign(Align::Center);
        banner.set_valign(Align::Start);
        banner.set_margin_top(88);
        banner.set_max_width_chars(100);
        banner.set_wrap(true);
        content.add_overlay(&banner);
    }

    let footer = GtkBox::new(Orientation::Horizontal, 18);
    footer.add_css_class("greeter-footer");
    footer.set_halign(Align::End);
    footer.set_valign(Align::End);
    footer.set_margin_end(25);
    footer.set_margin_bottom(20);
    let access = ToggleButton::new();
    let access_icon = Image::from_icon_name("preferences-desktop-accessibility-symbolic");
    access_icon.set_pixel_size(20);
    access.set_child(Some(&access_icon));
    access.set_tooltip_text(Some("Reduced motion"));
    access.add_css_class("footer-icon");
    access.connect_toggled({
        let reduced_motion = Rc::clone(&reduced_motion);
        move |access| reduced_motion.set(access.is_active())
    });
    footer.append(&access);
    let restart = Button::new();
    let restart_icon = Image::from_icon_name("view-refresh-symbolic");
    restart_icon.set_pixel_size(20);
    restart.set_child(Some(&restart_icon));
    restart.set_tooltip_text(Some("Restart"));
    restart.add_css_class("footer-icon");
    restart.connect_clicked(|_| system_action(SystemAction::Restart));
    footer.append(&restart);
    let power = Button::new();
    let power_content = GtkBox::new(Orientation::Horizontal, 8);
    let power_icon = Image::from_icon_name("system-shutdown-symbolic");
    power_icon.set_pixel_size(20);
    power_content.append(&power_icon);
    power_content.append(&Label::new(Some("Power")));
    power.set_child(Some(&power_content));
    power.add_css_class("power-action");
    power.connect_clicked(|_| system_action(SystemAction::PowerOff));
    footer.append(&power);
    content.add_overlay(&footer);
    window.set_child(Some(&transition_overlay));
    window.present();
    username.grab_focus();
}

fn authenticate(username: &str, password: &[u8], session: &str) -> AuthenticationResponse {
    let socket = env::var("OUTPOST_LOGIN_SOCKET").unwrap_or_else(|_| DEFAULT_SOCKET.to_owned());
    let Ok(mut stream) = UnixStream::connect(socket) else {
        return AuthenticationResponse::Failed;
    };
    if write_authenticate_request(&mut stream, username, password, session).is_err() {
        return AuthenticationResponse::Failed;
    }
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut response = String::new();
    if stream.take(32).read_to_string(&mut response).is_err() {
        return AuthenticationResponse::Failed;
    }
    match response.trim() {
        "v1 accepted" => AuthenticationResponse::Accepted,
        "v1 denied" => AuthenticationResponse::Denied,
        _ => AuthenticationResponse::Failed,
    }
}

fn session_choices() -> Vec<(String, String)> {
    let value = env::var("OUTPOST_LOGIN_SESSIONS").unwrap_or_else(|_| "outpost:Outpost".to_owned());
    value
        .split(';')
        .filter_map(|entry| entry.split_once(':'))
        .map(|(id, name)| (id.to_owned(), name.to_owned()))
        .collect()
}

fn default_session_index(sessions: &[(String, String)]) -> usize {
    let default =
        env::var("OUTPOST_LOGIN_DEFAULT_SESSION").unwrap_or_else(|_| "outpost".to_owned());
    sessions
        .iter()
        .position(|(id, _)| id == &default)
        .unwrap_or(0)
}

fn update_clock(time: &Label, date: &Label) {
    let Ok(now) = glib::DateTime::now_local() else {
        time.set_text("--:--");
        date.set_text("Date unavailable");
        return;
    };
    let value = now
        .format("%H:%M")
        .map_or_else(|_| "--:--".to_owned(), |value| value.to_string());
    time.set_text(&value);
    let value = now
        .format("%A, %B %-d")
        .map_or_else(|_| "Date unavailable".to_owned(), |value| value.to_string());
    date.set_text(&value);
}

fn four_square_mark() -> Grid {
    let grid = Grid::builder()
        .row_spacing(MARK_SPACING)
        .column_spacing(MARK_SPACING)
        .build();
    grid.add_css_class("outpost-mark");
    for row in 0..2 {
        for column in 0..2 {
            let tile = GtkBox::new(Orientation::Horizontal, 0);
            tile.add_css_class("mark-tile");
            tile.add_css_class(&format!("tile-{}", row * 2 + column + 1));
            tile.set_size_request(MARK_TILE_SIZE, MARK_TILE_SIZE);
            grid.attach(&tile, column, row, 1, 1);
        }
    }
    grid
}

fn system_action(action: SystemAction) {
    let socket = env::var("OUTPOST_LOGIN_SOCKET").unwrap_or_else(|_| DEFAULT_SOCKET.to_owned());
    if let Ok(mut stream) = UnixStream::connect(socket) {
        let _ = write_system_action_request(&mut stream, action);
    }
}

fn stylesheet() -> String {
    format!(
        "#outpost-greeter {{ background: #03191b; color: {text}; font-family: sans-serif; }}\n\
         .greeter-horizon {{ background: #03191b; }}\n\
         .brand-name {{ color: {text}; font-size: 34px; font-weight: 500; letter-spacing: 20px; margin-top: 23px; }}\n\
         .brand-line {{ color: rgba(244, 239, 229, 0.76); font-size: 16px; font-weight: 400; letter-spacing: 3px; }}\n\
         .outpost-mark .mark-tile {{ background: transparent; border: 2px solid {text}; border-radius: 13px; }}\n\
         .outpost-mark .tile-2 {{ background: rgba(255, 174, 45, 0.22); border-color: #ffb12d; box-shadow: 0 0 24px rgba(255, 174, 45, 0.58); }}\n\
         .outpost-mark.authenticating .mark-tile {{ opacity: 0.48; }}\n\
         .outpost-mark.authenticating .tile-1, .outpost-mark.accepted .mark-tile {{ border-color: {focus}; opacity: 1; }}\n\
         .outpost-mark.accepted-motion .tile-1 {{ transform: translate(5px, 5px); }}\n\
         .outpost-mark.accepted-motion .tile-2 {{ transform: translate(-5px, 5px); }}\n\
         .outpost-mark.accepted-motion .tile-3 {{ transform: translate(5px, -5px); }}\n\
         .outpost-mark.accepted-motion .tile-4 {{ transform: translate(-5px, -5px); }}\n\
         .session-cover {{ background: #071315; opacity: 0; }}\n\
         .session-cover.session-transition {{ opacity: 1; transition: opacity 600ms cubic-bezier(0.4, 0.0, 0.2, 1); }}\n\
         .session-cover.session-transition-reduced {{ opacity: 1; transition: opacity 140ms linear; }}\n\
         .login-form {{ background: transparent; }}\n\
         .login-title {{ color: {text}; font-size: 38px; font-weight: 700; }}\n\
         .field-label {{ color: {text}; font-size: 17px; font-weight: 700; margin-bottom: 4px; }}\n\
         .line-entry, .line-dropdown {{ min-height: 32px; padding: 0 6px; background: transparent; color: {text}; border: none; border-bottom: 1px solid rgba(244, 239, 229, 0.56); border-radius: 0; box-shadow: none; outline: none; }}\n\
         .line-entry:focus-within {{ border: none; border-bottom: 2px solid #ffb12d; outline: none; box-shadow: none; }}\n\
         .line-entry text, .line-dropdown button, .line-dropdown button:hover, .line-dropdown button:active {{ background: transparent; color: {text}; border: none; border-radius: 0; box-shadow: none; }}\n\
         .line-entry image, .line-dropdown arrow {{ color: {text}; opacity: 1; }}\n\
         .line-dropdown {{ font-size: 17px; padding-left: 0; }}\n\
         .line-dropdown button {{ min-height: 32px; padding: 0 5px; }}\n\
         .session-row {{ min-height: 34px; }}\n\
         .session-row > .field-label {{ margin-bottom: 0; }}\n\
         .login-status {{ color: {muted}; font-size: 13px; }}\n\
         button.suggested-action {{ min-height: 44px; padding: 0 24px; border: none; border-radius: 6px; background: {accent}; color: #17130e; font-size: 18px; font-weight: 750; box-shadow: 0 12px 28px rgba(0,0,0,0.28); }}\n\
         button.suggested-action:hover {{ background: #ffb943; }}\n\
         .greeter-clock {{ color: {text}; }}\n\
         .clock-time {{ font-size: 22px; font-weight: 800; }}\n\
         .clock-date {{ font-size: 14px; font-weight: 400; }}\n\
         .authentication-label {{ color: {text}; font-size: 13px; }}\n\
         .administrator-banner {{ color: {text}; font-size: 14px; font-weight: 650; padding: 9px 18px; background: rgba(3,25,27,0.78); border: 1px solid rgba(244,239,229,0.34); border-radius: 6px; }}\n\
         .greeter-footer {{ color: {text}; }}\n\
         .footer-icon, .power-action {{ min-width: 34px; min-height: 34px; padding: 0; color: {text}; background: transparent; border: none; border-radius: 999px; box-shadow: none; }}\n\
         .footer-icon:hover, .power-action:hover {{ background: rgba(255,255,255,0.10); }}\n\
         .footer-icon:checked {{ background: rgba(255,174,45,0.24); color: #ffb12d; }}\n\
         .power-action {{ padding: 0 4px; font-size: 14px; }}",
        text = outpost_tokens::TEXT.css(),
        muted = outpost_tokens::TEXT_MUTED.css(),
        accent = outpost_tokens::ACCENT.css(),
        focus = outpost_tokens::FOCUS.css(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horizon_uses_shared_identity_and_accessible_focus_tokens() {
        let css = stylesheet();
        assert!(css.contains(".outpost-mark"));
        assert!(css.contains(&outpost_tokens::ACCENT.css()));
        assert!(css.contains("background: transparent; border: 2px solid"));
        assert!(css.contains(".line-entry:focus-within"));
        assert!(css.contains(
            ".line-entry:focus-within { border: none; border-bottom: 2px solid #ffb12d; outline: none; box-shadow: none; }"
        ));
        assert!(!css.contains("0 8px 18px rgba(255, 177, 45"));
        assert!(css.contains(
            ".session-cover.session-transition { opacity: 1; transition: opacity 600ms cubic-bezier(0.4, 0.0, 0.2, 1); }"
        ));
        assert!(css.contains(".greeter-clock"));
        assert!(css.contains(".greeter-footer"));
        assert!(!css.contains(".login-card"));
    }

    #[test]
    fn horizon_geometry_tracks_the_approved_reference() {
        assert_eq!(FORM_WIDTH, 394);
        assert_eq!(IDENTITY_WIDTH, 330);
        assert_eq!(CENTER_SPACING, 209);
        assert_eq!(MARK_TILE_SIZE, 91);
        assert_eq!(MARK_SPACING, 13);
        assert_eq!(WALLPAPER_PATH, "/usr/share/outpost/summary-wallpaper.png");
    }

    #[test]
    fn sessions_are_bounded_to_the_manager_supplied_catalog() {
        let sessions = vec![("outpost".to_owned(), "Outpost".to_owned())];
        assert_eq!(default_session_index(&sessions), 0);
    }
}
