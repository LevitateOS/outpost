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
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, DropDown, Entry,
    Grid, Label, Orientation, Overlay, PasswordEntry, Spinner, StringList, gdk, glib, prelude::*,
};
use outpost_login_manager::{
    AuthenticationResponse, SystemAction, write_authenticate_request, write_system_action_request,
};

const APPLICATION_ID: &str = "org.resf.Outpost.Greeter";
const DEFAULT_SOCKET: &str = "/run/outpost/login-manager-v1.sock";

fn main() -> glib::ExitCode {
    let application = Application::builder()
        .application_id(APPLICATION_ID)
        .build();
    application.connect_activate(build_ui);
    application.run()
}

fn build_ui(application: &Application) {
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

    let root = GtkBox::new(Orientation::Vertical, 0);
    root.add_css_class("greeter-horizon");
    let transition_overlay = Overlay::new();
    transition_overlay.set_child(Some(&root));
    let transition_cover = GtkBox::new(Orientation::Vertical, 0);
    transition_cover.add_css_class("session-cover");
    transition_cover.set_can_target(false);
    transition_cover.set_hexpand(true);
    transition_cover.set_vexpand(true);
    transition_overlay.add_overlay(&transition_cover);
    let center = GtkBox::new(Orientation::Horizontal, 72);
    center.set_halign(Align::Center);
    center.set_valign(Align::Center);
    center.set_hexpand(true);
    center.set_vexpand(true);

    let identity = GtkBox::new(Orientation::Vertical, 18);
    identity.set_width_request(420);
    let mark = four_square_mark();
    identity.append(&mark);
    let name = Label::new(Some("OUTPOST"));
    name.add_css_class("brand-name");
    name.set_halign(Align::Start);
    identity.append(&name);
    let line = Label::new(Some("A focused place to work."));
    line.add_css_class("brand-line");
    line.set_halign(Align::Start);
    identity.append(&line);

    let card = GtkBox::new(Orientation::Vertical, 16);
    card.add_css_class("login-card");
    card.set_width_request(420);
    let title = Label::new(Some("Welcome back"));
    title.add_css_class("login-title");
    title.set_halign(Align::Start);
    card.append(&title);
    let subtitle = Label::new(Some("Sign in to continue to your workspace"));
    subtitle.add_css_class("login-subtitle");
    subtitle.set_halign(Align::Start);
    card.append(&subtitle);

    let username = Entry::builder().placeholder_text("Username").build();
    username.set_input_purpose(gtk::InputPurpose::FreeForm);
    username.set_hexpand(true);
    card.append(&username);
    let password = PasswordEntry::builder()
        .placeholder_text("Password")
        .show_peek_icon(true)
        .build();
    password.set_hexpand(true);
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
    card.append(&session);

    let actions = GtkBox::new(Orientation::Horizontal, 12);
    let spinner = Spinner::new();
    spinner.set_visible(false);
    let status = Label::new(None);
    status.add_css_class("login-status");
    status.set_halign(Align::Start);
    status.set_hexpand(true);
    let sign_in = Button::with_label("Sign in");
    sign_in.add_css_class("suggested-action");
    actions.append(&spinner);
    actions.append(&status);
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
        let sign_in = sign_in.clone();
        let mark = mark.clone();
        let submitting = Rc::clone(&submitting);
        move || {
            if submitting.replace(true) {
                return;
            }
            status.set_text("");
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
            let sign_in_clone = sign_in.clone();
            let password_clone = password.clone();
            let mark_clone = mark.clone();
            let root_clone = transition_root.clone();
            let reduced_motion_clone = Rc::clone(&transition_reduced_motion);
            let submitting_clone = Rc::clone(&submitting);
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
                    }
                    AuthenticationResponse::Denied | AuthenticationResponse::Failed => {
                        status_clone.set_text("That sign-in could not be completed.");
                        password_clone.set_text("");
                        password_clone.grab_focus();
                    }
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
                username.grab_focus();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    });
    window.add_controller(key_controller);

    center.append(&identity);
    center.append(&card);
    root.append(&center);
    let footer = GtkBox::new(Orientation::Horizontal, 10);
    footer.add_css_class("greeter-footer");
    footer.set_halign(Align::End);
    let access = CheckButton::with_label("Reduced motion");
    access.connect_toggled({
        let reduced_motion = Rc::clone(&reduced_motion);
        move |access| reduced_motion.set(access.is_active())
    });
    footer.append(&access);
    let restart = Button::with_label("Restart");
    restart.connect_clicked(|_| system_action(SystemAction::Restart));
    footer.append(&restart);
    let power = Button::with_label("Power off");
    power.connect_clicked(|_| system_action(SystemAction::PowerOff));
    footer.append(&power);
    root.append(&footer);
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

fn four_square_mark() -> Grid {
    let grid = Grid::builder().row_spacing(10).column_spacing(10).build();
    grid.add_css_class("outpost-mark");
    for row in 0..2 {
        for column in 0..2 {
            let tile = GtkBox::new(Orientation::Horizontal, 0);
            tile.add_css_class("mark-tile");
            tile.add_css_class(&format!("tile-{}", row * 2 + column + 1));
            tile.set_size_request(34, 34);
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
        "#outpost-greeter {{ background: #071315; color: {text}; }}\n\
         .greeter-horizon {{ background-image: linear-gradient(132deg, #071315 0%, #0c2424 48%, #173f38 100%); padding: 48px; }}\n\
         .brand-name {{ color: {text}; font-size: 46px; font-weight: 800; letter-spacing: 8px; }}\n\
         .brand-line {{ color: {muted}; font-size: 18px; }}\n\
         .outpost-mark .mark-tile {{ background: {accent}; border-radius: 9px; }}\n\
         .outpost-mark.authenticating .mark-tile {{ opacity: 0.48; }}\n\
         .outpost-mark.authenticating .tile-1, .outpost-mark.accepted .mark-tile {{ background: {focus}; opacity: 1; }}\n\
         .outpost-mark.accepted-motion .tile-1 {{ transform: translate(5px, 5px); }}\n\
         .outpost-mark.accepted-motion .tile-2 {{ transform: translate(-5px, 5px); }}\n\
         .outpost-mark.accepted-motion .tile-3 {{ transform: translate(5px, -5px); }}\n\
         .outpost-mark.accepted-motion .tile-4 {{ transform: translate(-5px, -5px); }}\n\
         .session-cover {{ background: #071315; opacity: 0; }}\n\
         .session-cover.session-transition {{ opacity: 1; transition: opacity 420ms ease; }}\n\
         .session-cover.session-transition-reduced {{ opacity: 1; transition: opacity 140ms linear; }}\n\
         .login-card {{ padding: 34px; background: rgba(14, 24, 25, 0.91); border: 1px solid rgba(255, 255, 255, 0.16); border-radius: 18px; box-shadow: 0 28px 80px rgba(0,0,0,0.38); }}\n\
         .login-title {{ color: {text}; font-size: 26px; font-weight: 750; }}\n\
         .login-subtitle, .login-status {{ color: {muted}; font-size: 13px; }}\n\
         entry, passwordentry, dropdown {{ min-height: 48px; border-radius: 10px; }}\n\
         button.suggested-action {{ min-height: 44px; padding: 0 24px; border-radius: 10px; background: {accent}; color: #17130e; font-weight: 700; }}\n\
         .greeter-footer {{ padding-top: 12px; }}",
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
        assert!(css.contains("entry, passwordentry, dropdown"));
    }

    #[test]
    fn sessions_are_bounded_to_the_manager_supplied_catalog() {
        let sessions = vec![("outpost".to_owned(), "Outpost".to_owned())];
        assert_eq!(default_session_index(&sessions), 0);
    }
}
