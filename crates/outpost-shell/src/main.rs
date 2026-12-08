#![forbid(unsafe_code)]

use std::{cell::Cell, env, io::Write, os::unix::net::UnixStream, rc::Rc};

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CheckButton, Label, MenuButton,
    Orientation, Popover, Separator, gdk, glib, prelude::*,
};
use outpost_tokens::{CONTROL_TARGET, RAIL_WIDTH};

mod ui;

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
    let rail = GtkBox::new(Orientation::Vertical, 4);
    rail.add_css_class("outpost-rail");
    rail.set_width_request(RAIL_WIDTH);

    let overview = ui::icon_button("view-grid-symbolic", "Show Overview");
    overview.connect_clicked(|_| issue_command("v1 overview\n"));
    rail.append(&overview);
    rail.append(&ui::panel_button(
        "view-app-grid-symbolic",
        "Applications",
        &applications_panel(workspace),
    ));
    rail.append(&ui::panel_button(
        "folder-symbolic",
        "Files",
        &files_panel(workspace),
    ));
    rail.append(&ui::panel_button(
        "system-search-symbolic",
        "Search",
        &search_panel(),
    ));
    rail.append(&ui::panel_button(
        "preferences-system-symbolic",
        "Settings",
        &settings_panel(workspace),
    ));

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    rail.append(&spacer);
    rail.append(&Separator::new(Orientation::Horizontal));
    rail.append(&ui::panel_button(
        "audio-volume-high-symbolic",
        "Audio",
        &ui::small_panel("Audio", "Output volume 68%"),
    ));
    rail.append(&ui::panel_button(
        "network-wireless-signal-excellent-symbolic",
        "Wi-Fi",
        &ui::small_panel("Wi-Fi", "Connected to Outpost Lab"),
    ));
    rail.append(&ui::panel_button(
        "battery-good-symbolic",
        "Battery",
        &ui::small_panel("Battery", "92% remaining"),
    ));
    rail.append(&ui::panel_button(
        "x-office-calendar-symbolic",
        "Date and time",
        &ui::small_panel("Monday, December 8", "10:24 PM  ·  Notifications"),
    ));

    window.set_child(Some(&rail));
    window.present();
    build_empty_state(application, workspace);
}

fn applications_panel(workspace: usize) -> GtkBox {
    let panel = ui::large_panel(
        "Applications",
        "Applications launched here belong to this Workspace.",
    );
    panel.append(&ui::search_field("Search applications"));
    panel.append(&ui::section_title("All applications"));
    let cards = [
        launcher_card(
            "utilities-terminal-symbolic",
            "Terminal",
            "Command line",
            workspace,
            "terminal",
        ),
        launcher_card(
            "web-browser-symbolic",
            "Browser",
            "Browse the web",
            workspace,
            "browser",
        ),
        launcher_card(
            "folder-symbolic",
            "Files",
            "Workspace files",
            workspace,
            "files",
        ),
        ui::card(
            "preferences-system-symbolic",
            "Settings",
            "Workspace settings",
        ),
        ui::card("document-new-symbolic", "Text Editor", "Write a document"),
        ui::card("x-office-calendar-symbolic", "Calendar", "Plan your work"),
        ui::card(
            "system-software-install-symbolic",
            "Software",
            "Available tools",
        ),
    ];
    panel.append(&ui::card_grid(4, &cards));
    panel
}

fn files_panel(workspace: usize) -> GtkBox {
    let panel = ui::large_panel(
        "Files",
        "Files made available to this Workspace appear here.",
    );
    panel.append(&ui::search_field("Search Workspace files"));
    panel.append(&ui::section_title("Locations"));
    let cards = [
        launcher_card(
            "folder-symbolic",
            "Workspace",
            "Private working files",
            workspace,
            "files",
        ),
        ui::card("folder-download-symbolic", "Downloads", "Recent downloads"),
        ui::card("document-open-recent-symbolic", "Recent", "Recently opened"),
    ];
    panel.append(&ui::card_grid(3, &cards));
    panel
}

fn launcher_card(
    icon: &str,
    title: &str,
    detail: &str,
    workspace: usize,
    application: &'static str,
) -> Button {
    let button = ui::card(icon, title, detail);
    button.connect_clicked(move |_| {
        issue_command(&format!("v1 launch {workspace} {application}\n"));
    });
    button
}

fn search_panel() -> GtkBox {
    let panel = ui::large_panel(
        "Search",
        "Find applications, files, and activity inside this Workspace.",
    );
    panel.append(&ui::search_field("Search this Workspace"));
    panel.append(&ui::section_title("Search in"));
    let cards = [
        ui::card("view-app-grid-symbolic", "Applications", "Installed tools"),
        ui::card("folder-symbolic", "Files", "Names and contents"),
        ui::card(
            "document-open-recent-symbolic",
            "Recent",
            "Workspace activity",
        ),
    ];
    panel.append(&ui::card_grid(3, &cards));
    panel
}

fn settings_panel(workspace: usize) -> GtkBox {
    let panel = ui::large_panel(
        "Settings",
        "Preferences apply to this Workspace unless marked as system-wide.",
    );
    panel.append(&ui::section_title("Window behavior"));
    panel.append(&behavior_menu(workspace));
    panel.append(&ui::section_title("Workspace"));
    let cards = [
        ui::card("video-display-symbolic", "Appearance", "Display and rail"),
        ui::card(
            "preferences-desktop-accessibility-symbolic",
            "Accessibility",
            "Input and visibility",
        ),
        ui::card(
            "security-high-symbolic",
            "Permissions",
            "Application access",
        ),
    ];
    panel.append(&ui::card_grid(3, &cards));
    panel
}

fn behavior_menu(workspace: usize) -> MenuButton {
    let button = MenuButton::builder()
        .label("T/C")
        .tooltip_text("Workspace behavior: Tiled, Click focus")
        .build();
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);

    let content = GtkBox::new(Orientation::Vertical, 8);
    content.set_margin_top(12);
    content.set_margin_bottom(12);
    content.set_margin_start(12);
    content.set_margin_end(12);
    content.append(&Label::new(Some("Window layout")));
    let tiled = CheckButton::with_label("Tiled");
    let floating = CheckButton::with_label("Floating");
    floating.set_group(Some(&tiled));
    tiled.set_active(true);
    content.append(&tiled);
    content.append(&floating);
    content.append(&Label::new(Some("Focus behavior")));
    let click = CheckButton::with_label("Click focus");
    let pointer = CheckButton::with_label("Pointer focus");
    pointer.set_group(Some(&click));
    click.set_active(true);
    content.append(&click);
    content.append(&pointer);

    let tiled_mode = Rc::new(Cell::new(true));
    let click_focus = Rc::new(Cell::new(true));
    connect_behavior_choice(
        &tiled,
        &button,
        Rc::clone(&tiled_mode),
        Rc::clone(&click_focus),
        true,
        &format!("v1 layout {workspace} tiled\n"),
    );
    connect_behavior_choice(
        &floating,
        &button,
        Rc::clone(&tiled_mode),
        Rc::clone(&click_focus),
        false,
        &format!("v1 layout {workspace} floating\n"),
    );
    connect_focus_choice(
        &click,
        &button,
        Rc::clone(&tiled_mode),
        Rc::clone(&click_focus),
        true,
        &format!("v1 focus {workspace} click\n"),
    );
    connect_focus_choice(
        &pointer,
        &button,
        tiled_mode,
        click_focus,
        false,
        &format!("v1 focus {workspace} pointer\n"),
    );

    let popover = Popover::new();
    popover.set_child(Some(&content));
    button.set_popover(Some(&popover));
    button
}

fn connect_behavior_choice(
    choice: &CheckButton,
    menu: &MenuButton,
    tiled_mode: Rc<Cell<bool>>,
    click_focus: Rc<Cell<bool>>,
    selected_tiled: bool,
    command: &str,
) {
    let menu = menu.clone();
    let command = command.to_owned();
    choice.connect_toggled(move |choice| {
        if !choice.is_active() {
            return;
        }
        tiled_mode.set(selected_tiled);
        update_behavior_label(&menu, tiled_mode.get(), click_focus.get());
        if let Err(error) = send_command(&command) {
            eprintln!("Outpost shell command failed: {error}");
        }
    });
}

fn connect_focus_choice(
    choice: &CheckButton,
    menu: &MenuButton,
    tiled_mode: Rc<Cell<bool>>,
    click_focus: Rc<Cell<bool>>,
    selected_click: bool,
    command: &str,
) {
    let menu = menu.clone();
    let command = command.to_owned();
    choice.connect_toggled(move |choice| {
        if !choice.is_active() {
            return;
        }
        click_focus.set(selected_click);
        update_behavior_label(&menu, tiled_mode.get(), click_focus.get());
        if let Err(error) = send_command(&command) {
            eprintln!("Outpost shell command failed: {error}");
        }
    });
}

fn update_behavior_label(menu: &MenuButton, tiled: bool, click: bool) {
    let layout = if tiled { "T" } else { "F" };
    let focus = if click { "C" } else { "P" };
    menu.set_label(&format!("{layout}/{focus}"));
    let layout = if tiled { "Tiled" } else { "Floating" };
    let focus = if click {
        "Click focus"
    } else {
        "Pointer focus"
    };
    menu.set_tooltip_text(Some(&format!("Workspace behavior: {layout}, {focus}")));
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
    let guidance = Label::new(Some("Open an application, file, or search from the rail."));
    guidance.add_css_class("outpost-status");
    content.append(&mark);
    content.append(&title);
    content.append(&guidance);
    window.set_child(Some(&content));
    window.present();
}

fn issue_command(command: &str) {
    if let Err(error) = send_command(command) {
        eprintln!("Outpost shell command failed: {error}");
    }
}

fn send_command(command: &str) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(CONTROL_SOCKET)?;
    stream.write_all(command.as_bytes())?;
    stream.flush()
}
