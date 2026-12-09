#![forbid(unsafe_code)]

use std::{env, io::Write, os::unix::net::UnixStream};

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Grid, Label, Orientation, Scale,
    Separator, Switch, gdk, glib, prelude::*,
};
use outpost_tokens::RAIL_WIDTH;

mod ui;

const CONTROL_SOCKET: &str = "/run/user/1000/outpost-shell-v1.sock";
const WALLPAPER_PATH: &str = "/run/user/1000/outpost-workspace-wallpaper.png";
const WALLPAPER: &[u8] = include_bytes!("../../../design/backgrounds/workspace-wallpaper.png");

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
    if let Err(error) = std::fs::write(WALLPAPER_PATH, WALLPAPER) {
        eprintln!("Outpost could not install its Workspace wallpaper: {error}");
    }
    let settings = gtk::Settings::default().expect("GTK settings");
    settings.set_gtk_application_prefer_dark_theme(true);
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
        .default_height(800)
        .decorated(false)
        .resizable(false)
        .build();
    let rail = GtkBox::new(Orientation::Vertical, 8);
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
        &settings_panel(),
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
    rail.append(&ui::text_panel_button(
        &date_label(),
        "Date and time",
        &date_panel(),
    ));

    window.set_child(Some(&rail));
    window.present();
    build_empty_state(application, workspace);
}

fn applications_panel(workspace: usize) -> GtkBox {
    let panel = ui::large_panel("Applications", "");
    panel.append(&ui::search_field("Search applications"));
    let categories = GtkBox::new(Orientation::Horizontal, 28);
    for category in ["All", "Work", "Create", "System"] {
        let button = Button::with_label(category);
        button.add_css_class("outpost-tab");
        if category == "All" {
            button.add_css_class("active");
        }
        categories.append(&button);
    }
    let tabs = GtkBox::new(Orientation::Vertical, 0);
    tabs.append(&categories);
    tabs.append(&ui::divider());
    panel.append(&tabs);
    let cards = [
        launcher_card(
            "utilities-terminal-symbolic",
            "Terminal",
            "",
            workspace,
            "terminal",
        ),
        launcher_card("web-browser-symbolic", "Browser", "", workspace, "browser"),
        launcher_card("folder-symbolic", "Files", "", workspace, "files"),
        ui::card("preferences-system-symbolic", "Settings", ""),
        ui::card("document-new-symbolic", "Text Editor", ""),
        ui::card("x-office-calendar-symbolic", "Calendar", ""),
        ui::card("system-software-install-symbolic", "Software", ""),
    ];
    let grid = ui::card_grid(4, &cards);
    grid.set_margin_top(9);
    grid.set_margin_bottom(18);
    panel.append(&grid);
    panel.append(&ui::divider());
    panel.append(&ui::section_title("Recent"));
    panel.append(&ui::recent_strip());
    panel
}

fn files_panel(workspace: usize) -> GtkBox {
    let panel = ui::large_panel_closable("Files", "");
    panel.add_css_class("outpost-wide-panel");
    panel.set_size_request(740, 605);
    let tools = GtkBox::new(Orientation::Horizontal, 14);
    let location = ui::path_button();
    location.set_size_request(346, -1);
    let search = ui::search_field("Search files");
    search.set_hexpand(true);
    tools.append(&location);
    tools.append(&search);
    panel.append(&tools);

    let body = GtkBox::new(Orientation::Horizontal, 20);
    body.set_margin_top(15);
    body.set_vexpand(true);
    let locations = GtkBox::new(Orientation::Vertical, 12);
    locations.set_size_request(165, -1);
    locations.set_hexpand(false);
    locations.set_halign(Align::Start);
    locations.append(&ui::section_title("Locations"));
    for (icon, title) in [
        ("user-home-symbolic", "Home"),
        ("document-new-symbolic", "Documents"),
        ("folder-download-symbolic", "Downloads"),
        ("folder-symbolic", "Projects"),
        ("system-users-symbolic", "Shared"),
    ] {
        let row = ui::nav_row(icon, title);
        if title == "Home" {
            row.add_css_class("active");
        }
        locations.append(&row);
    }
    let results = GtkBox::new(Orientation::Vertical, 10);
    results.set_hexpand(true);
    results.append(&ui::section_title("Recent"));
    for (icon, title, detail, size) in [
        (
            "document-new-symbolic",
            "Project Plan",
            "Today, 9:41 AM",
            "2.4 MB",
        ),
        (
            "document-new-symbolic",
            "Meeting Notes",
            "Today, 8:17 AM",
            "436 KB",
        ),
        (
            "folder-symbolic",
            "Research",
            "Yesterday, 4:28 PM",
            "18.6 MB",
        ),
    ] {
        let row = ui::list_row(icon, title, detail, size);
        if title == "Project Plan" {
            row.add_css_class("selected");
        }
        results.append(&row);
    }
    results.append(&ui::divider());
    results.append(&ui::section_title("Folders"));
    for (title, detail, size) in [
        ("Assets", "Jan 24, 2:05 PM", "124 MB"),
        ("Reports", "Jan 22, 11:36 AM", "8.9 MB"),
    ] {
        results.append(&ui::list_row("folder-symbolic", title, detail, size));
    }
    body.append(&locations);
    body.append(&Separator::new(Orientation::Vertical));
    body.append(&results);
    panel.append(&body);
    let actions = GtkBox::new(Orientation::Horizontal, 12);
    actions.set_halign(Align::End);
    actions.append(&Button::with_label("Cancel"));
    let open = Button::with_label("Open");
    open.add_css_class("suggested-action");
    open.connect_clicked(move |_| issue_command(&format!("v1 launch {workspace} files\n")));
    actions.append(&open);
    panel.append(&actions);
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
    let panel = ui::large_panel_closable("Search", "");
    panel.add_css_class("outpost-wide-panel");
    panel.set_size_request(740, 621);
    let search = ui::search_field("Search this Workspace");
    search.add_css_class("outpost-query");
    search.set_text("quarterly report");
    panel.append(&search);
    let mut current_section = "";
    for (section, icon, title, detail, trailing) in [
        (
            "Applications",
            "web-browser-symbolic",
            "Browser",
            "Web browsing · Local app",
            "Open  ↵",
        ),
        (
            "Files",
            "document-new-symbolic",
            "Quarterly Report.odt",
            "Documents · 2.4 MB · Modified Jan 24",
            "Enter  ↵",
        ),
        (
            "Files",
            "document-new-symbolic",
            "Research Notes",
            "Documents · 860 KB · Modified Jan 20",
            "",
        ),
        (
            "Settings",
            "folder-download-symbolic",
            "Downloads",
            "Storage location · Manage downloaded files",
            "›",
        ),
        (
            "Settings",
            "network-wireless-symbolic",
            "Network",
            "Wi-Fi, Ethernet, and VPN",
            "›",
        ),
        (
            "Settings",
            "preferences-desktop-accessibility-symbolic",
            "Accessibility",
            "Display, hearing, input, and more",
            "›",
        ),
    ] {
        if section != current_section {
            panel.append(&ui::section_title(section));
            current_section = section;
        }
        let row = ui::list_row(icon, title, detail, trailing);
        if title == "Quarterly Report.odt" {
            row.add_css_class("selected");
        }
        panel.append(&row);
    }
    panel
}

fn settings_panel() -> GtkBox {
    let panel = ui::large_panel_closable("Settings", "");
    panel.add_css_class("outpost-wide-panel");
    panel.add_css_class("outpost-settings-panel");
    panel.set_size_request(740, 537);
    panel.append(&ui::divider());
    let body = GtkBox::new(Orientation::Horizontal, 24);
    body.set_vexpand(true);
    body.set_margin_top(6);
    let navigation = GtkBox::new(Orientation::Vertical, 4);
    navigation.set_size_request(98, -1);
    for (icon, title) in [
        ("video-display-symbolic", "Appearance"),
        ("view-grid-symbolic", "Workspace"),
        ("preferences-system-notifications-symbolic", "Notifications"),
        (
            "preferences-desktop-accessibility-symbolic",
            "Accessibility",
        ),
        ("view-app-grid-symbolic", "Applications"),
        ("security-high-symbolic", "Privacy"),
        ("help-about-symbolic", "About"),
    ] {
        let item = ui::nav_row(icon, title);
        if title == "Accessibility" {
            item.add_css_class("active");
        }
        navigation.append(&item);
    }
    let controls = GtkBox::new(Orientation::Vertical, 10);
    controls.set_hexpand(true);
    controls.append(&ui::section_title("Accessibility"));
    let saved = Label::new(Some("Changes are saved automatically."));
    saved.add_css_class("outpost-panel-subtitle");
    saved.set_halign(Align::Start);
    controls.append(&saved);
    let text_size = GtkBox::new(Orientation::Horizontal, 12);
    let text_size_label = ui::section_title("Text size");
    text_size_label.set_hexpand(true);
    let sizes = GtkBox::new(Orientation::Horizontal, 0);
    sizes.add_css_class("outpost-segmented");
    for size in ["Small", "Medium", "Large"] {
        let button = Button::with_label(size);
        if size == "Medium" {
            button.add_css_class("active");
        }
        sizes.append(&button);
    }
    text_size.append(&text_size_label);
    text_size.append(&sizes);
    text_size.set_margin_top(12);
    text_size.set_margin_bottom(20);
    controls.append(&text_size);
    controls.append(&setting_switch(
        "High contrast",
        "Increase contrast for easier reading.",
    ));
    controls.append(&setting_switch(
        "Reduced motion",
        "Limit animations across the system.",
    ));
    let keyboard = setting_action_row();
    keyboard.add_css_class("outpost-setting-row");
    keyboard.set_margin_top(4);
    controls.append(&keyboard);
    let pointer_row = GtkBox::new(Orientation::Horizontal, 18);
    pointer_row.set_margin_top(2);
    let pointer_labels = GtkBox::new(Orientation::Vertical, 4);
    pointer_labels.set_hexpand(true);
    pointer_labels.append(&ui::section_title("Pointer"));
    let pointer_detail = Label::new(Some("Adjust pointer size."));
    pointer_detail.add_css_class("outpost-card-detail");
    pointer_detail.set_halign(Align::Start);
    pointer_labels.append(&pointer_detail);
    let pointer = Scale::with_range(Orientation::Horizontal, 1.0, 4.0, 1.0);
    pointer.set_value(2.0);
    pointer.set_size_request(220, -1);
    pointer_row.append(&pointer_labels);
    pointer_row.append(&pointer);
    controls.append(&pointer_row);
    body.append(&navigation);
    body.append(&Separator::new(Orientation::Vertical));
    body.append(&controls);
    panel.append(&body);
    panel
}

fn setting_switch(title: &str, detail: &str) -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    row.add_css_class("outpost-setting-row");
    let labels = GtkBox::new(Orientation::Vertical, 2);
    labels.set_hexpand(true);
    let title = Label::new(Some(title));
    title.add_css_class("outpost-card-title");
    title.set_halign(Align::Start);
    let detail = Label::new(Some(detail));
    detail.add_css_class("outpost-card-detail");
    detail.set_halign(Align::Start);
    labels.append(&title);
    labels.append(&detail);
    row.append(&labels);
    let toggle = Switch::new();
    toggle.set_valign(Align::Center);
    row.append(&toggle);
    row
}

fn setting_action_row() -> GtkBox {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    let icon = gtk::Image::from_icon_name("input-keyboard-symbolic");
    icon.set_pixel_size(24);
    row.append(&icon);
    let labels = GtkBox::new(Orientation::Vertical, 2);
    labels.set_hexpand(true);
    let title = Label::new(Some("Keyboard"));
    title.add_css_class("outpost-card-title");
    title.set_halign(Align::Start);
    let detail = Label::new(Some("Configure key behavior and system shortcuts."));
    detail.add_css_class("outpost-card-detail");
    detail.set_halign(Align::Start);
    labels.append(&title);
    labels.append(&detail);
    row.append(&labels);
    let configure = Button::with_label("Configure…");
    configure.add_css_class("outpost-configure");
    configure.set_valign(Align::Center);
    row.append(&configure);
    row
}

fn date_panel() -> GtkBox {
    let panel = ui::large_panel_closable("Tuesday, January 26", "");
    panel.add_css_class("outpost-date-panel");
    panel.set_size_request(692, 361);
    let body = GtkBox::new(Orientation::Horizontal, 24);
    let calendar = GtkBox::new(Orientation::Vertical, 10);
    calendar.set_size_request(226, -1);
    calendar.append(&ui::section_title("‹        January        ›"));
    calendar.append(&calendar_grid());
    let notifications = GtkBox::new(Orientation::Vertical, 10);
    notifications.set_hexpand(true);
    notifications.append(&ui::section_title("Notifications"));
    notifications.append(&ui::list_row(
        "web-browser-symbolic",
        "Download complete",
        "Browser",
        "10:16   ×",
    ));
    notifications.append(&ui::list_row(
        "x-office-calendar-symbolic",
        "Meeting starts in 10 minutes",
        "Calendar",
        "10:14   ×",
    ));
    body.append(&calendar);
    body.append(&Separator::new(Orientation::Vertical));
    body.append(&notifications);
    panel.append(&body);
    panel
}

fn calendar_grid() -> Grid {
    let grid = Grid::new();
    grid.set_column_spacing(8);
    grid.set_row_spacing(5);
    for (column, day) in ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
        .into_iter()
        .enumerate()
    {
        let label = Label::new(Some(day));
        label.add_css_class("outpost-calendar");
        grid.attach(&label, column as i32, 0, 1, 1);
    }
    let first_weekday = 5;
    for day in 1..=31 {
        let index = first_weekday + day - 1;
        let column = index % 7;
        let row = index / 7 + 1;
        if day == 26 {
            let button = Button::with_label("26");
            button.add_css_class("outpost-calendar-day");
            button.add_css_class("selected");
            grid.attach(&button, column, row, 1, 1);
        } else {
            let label = Label::new(Some(&day.to_string()));
            label.add_css_class("outpost-calendar");
            grid.attach(&label, column, row, 1, 1);
        }
    }
    grid
}

fn build_empty_state(application: &Application, workspace: usize) {
    let window = ApplicationWindow::builder()
        .application(application)
        .title(format!("Outpost Empty Workspace {workspace}"))
        .default_width(1200)
        .default_height(800)
        .decorated(false)
        .resizable(false)
        .build();
    let content = GtkBox::new(Orientation::Vertical, 0);
    content.add_css_class("outpost-empty");
    content.set_hexpand(true);
    content.set_vexpand(true);

    let center = GtkBox::new(Orientation::Vertical, 18);
    center.set_halign(Align::Center);
    center.set_valign(Align::Center);
    let title = Label::new(Some("Everything is ready."));
    title.add_css_class("outpost-empty-title");
    let actions = GtkBox::new(Orientation::Horizontal, 12);
    let application = launcher_card(
        "view-app-grid-symbolic",
        "Open an application",
        "Choose a Workspace tool",
        workspace,
        "terminal",
    );
    let files = launcher_card(
        "folder-symbolic",
        "Open a file",
        "Browse Workspace files",
        workspace,
        "files",
    );
    let search = ui::card(
        "system-search-symbolic",
        "Find something",
        "Search this Workspace",
    );
    actions.append(&application);
    actions.append(&files);
    actions.append(&search);
    let guidance = Label::new(Some("Workspace tools stay inside this Workspace."));
    guidance.add_css_class("outpost-status");
    center.append(&title);
    center.append(&actions);
    center.append(&guidance);
    content.append(&center);
    window.set_child(Some(&content));
    window.present();
}

fn date_label() -> String {
    let Ok(now) = glib::DateTime::now_local() else {
        return "Date\nTime".to_owned();
    };
    now.format("%b %-d\n%H:%M")
        .map_or_else(|_| "Date\nTime".to_owned(), |value| value.to_string())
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
