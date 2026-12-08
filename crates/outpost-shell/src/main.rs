#![forbid(unsafe_code)]

use std::{env, io::Write, os::unix::net::UnixStream};

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Label, Orientation,
    gdk, glib, prelude::*,
};
use outpost_tokens::{CONTROL_TARGET, RAIL_WIDTH};

const CONTROL_SOCKET: &str = "/run/user/1000/outpost-shell-v1.sock";

fn main() -> glib::ExitCode {
    let workspace = env::args()
        .nth(1)
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| (1..=2).contains(value))
        .unwrap_or(1);
    let app_id = format!("org.resf.outpost.Shell.Workspace{workspace}");
    let application = Application::builder().application_id(app_id).build();
    application.connect_activate(move |application| build_ui(application, workspace));
    application.run_with_args(&["outpost-shell"])
}

fn build_ui(application: &Application, workspace: usize) {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(&outpost_tokens::shell_stylesheet());
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("GTK display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = ApplicationWindow::builder()
        .application(application)
        .title(format!("Outpost Shell Workspace {workspace}"))
        .default_width(RAIL_WIDTH)
        .default_height(900)
        .decorated(false)
        .resizable(false)
        .build();
    let rail = GtkBox::new(Orientation::Vertical, 10);
    rail.add_css_class("outpost-rail");
    rail.set_width_request(RAIL_WIDTH);

    let mark = Label::new(Some("O"));
    mark.add_css_class("outpost-mark");
    mark.set_tooltip_text(Some("Outpost Overview"));
    rail.append(&mark);

    rail.append(&command_button("OV", "Show Overview", "v1 overview\n"));
    for index in 1..=2 {
        let button = command_button(
            &index.to_string(),
            &format!("Enter Workspace {index}"),
            &format!("v1 workspace {index}\n"),
        );
        if index == workspace {
            button.add_css_class("active");
        }
        rail.append(&button);
    }

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    rail.append(&spacer);
    let tiled = choice_button(
        "T",
        "Tiled windows selected",
        &format!("v1 layout {workspace} tiled\n"),
    );
    let floating = choice_button(
        "F",
        "Use floating windows",
        &format!("v1 layout {workspace} floating\n"),
    );
    floating.set_group(Some(&tiled));
    tiled.set_active(true);
    rail.append(&tiled);
    rail.append(&floating);

    let click = choice_button(
        "C",
        "Click focus selected",
        &format!("v1 focus {workspace} click\n"),
    );
    let pointer = choice_button(
        "P",
        "Use pointer focus",
        &format!("v1 focus {workspace} pointer\n"),
    );
    pointer.set_group(Some(&click));
    click.set_active(true);
    rail.append(&click);
    rail.append(&pointer);
    let status = Label::new(Some(&format!("W{workspace}")));
    status.add_css_class("outpost-status");
    status.set_tooltip_text(Some(&format!("Workspace {workspace} shell")));
    rail.append(&status);

    window.set_child(Some(&rail));
    window.present();
    build_empty_state(application, workspace);
}

fn build_empty_state(application: &Application, workspace: usize) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title(format!("Outpost Empty Workspace {workspace}"))
        .default_width(1200)
        .default_height(900)
        .decorated(false)
        .resizable(false)
        .build();
    let content = GtkBox::new(Orientation::Vertical, 12);
    content.add_css_class("outpost-empty");
    content.set_halign(Align::Center);
    content.set_valign(Align::Center);
    let mark = Label::new(Some("◇"));
    mark.add_css_class("outpost-empty-mark");
    let title = Label::new(Some("This Workspace is ready"));
    title.add_css_class("outpost-empty-title");
    let guidance = Label::new(Some("Open an application from the rail."));
    guidance.add_css_class("outpost-status");
    content.append(&mark);
    content.append(&title);
    content.append(&guidance);
    window.set_child(Some(&content));
    window.present();
}

fn command_button(label: &str, tooltip: &str, command: &str) -> Button {
    let button = Button::with_label(label);
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
    let command = command.to_owned();
    button.connect_clicked(move |_| {
        if let Err(error) = send_command(&command) {
            eprintln!("Outpost shell command failed: {error}");
        }
    });
    button
}

fn choice_button(label: &str, tooltip: &str, command: &str) -> CheckButton {
    let button = CheckButton::with_label(label);
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
    let command = command.to_owned();
    button.connect_toggled(move |button| {
        if button.is_active()
            && let Err(error) = send_command(&command)
        {
            eprintln!("Outpost shell command failed: {error}");
        }
    });
    button
}

fn send_command(command: &str) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(CONTROL_SOCKET)?;
    stream.write_all(command.as_bytes())?;
    stream.flush()
}
