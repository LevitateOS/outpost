#![forbid(unsafe_code)]

use std::{env, io::Write, os::unix::net::UnixStream};

use gtk::{
    Align, Application, ApplicationWindow, Box as GtkBox, Button, Grid, Label, Orientation,
    Separator, ToggleButton, gdk, glib, prelude::*,
};
use outpost_tokens::{Appearance, RAIL_WIDTH};

mod ui;

const CONTROL_SOCKET: &str = "/run/user/1000/outpost-shell-v1.sock";
#[derive(Clone, Copy)]
enum PreferenceCommand {
    Appearance(&'static str),
    ScrollSpeed(&'static str),
    Layout(usize, &'static str),
    Focus(usize, &'static str),
}

impl PreferenceCommand {
    fn encode(self) -> String {
        match self {
            Self::Appearance(mode) => format!("v1 appearance {mode}\n"),
            Self::ScrollSpeed(speed) => format!("v1 scroll-speed {speed}\n"),
            Self::Layout(workspace, mode) => format!("v1 layout {workspace} {mode}\n"),
            Self::Focus(workspace, policy) => format!("v1 focus {workspace} {policy}\n"),
        }
    }
}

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
    gtk::gio::resources_register_include!("outpost-shell.gresource")
        .expect("Outpost shell resources");
    let display = gdk::Display::default().expect("GTK display");
    gtk::IconTheme::for_display(&display).add_resource_path("/org/resf/outpost/icons");
    let settings = gtk::Settings::default().expect("GTK settings");
    let provider = gtk::CssProvider::new();
    let initial_appearance = appearance_from_label(
        &env::var("OUTPOST_APPEARANCE").unwrap_or_else(|_| "dark".to_owned()),
    );
    apply_shell_appearance(&settings, &provider, initial_appearance);
    gtk::style_context_add_provider_for_display(
        &display,
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    watch_shell_appearance(&settings, &provider);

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

    let overview = ui::icon_button("outpost-overview-symbolic", "Show Overview");
    overview.connect_clicked(|_| {
        issue_command("v1 overview\n");
    });
    rail.append(&overview);
    rail.append(&ui::panel_button(
        "outpost-applications-symbolic",
        "Applications",
        &applications_panel(workspace),
    ));
    rail.append(&ui::panel_button(
        "outpost-files-symbolic",
        "Files",
        &files_panel(workspace),
    ));
    rail.append(&ui::panel_button(
        "outpost-search-symbolic",
        "Search",
        &search_panel(),
    ));
    rail.append(&ui::panel_button(
        "outpost-settings-symbolic",
        "Settings",
        &settings_panel(workspace),
    ));

    let spacer = GtkBox::new(Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    rail.append(&spacer);
    rail.append(&Separator::new(Orientation::Horizontal));
    rail.append(&ui::panel_button(
        "outpost-audio-symbolic",
        "Audio",
        &ui::small_panel("Audio", "Output volume 68%"),
    ));
    rail.append(&ui::panel_button(
        "outpost-wifi-symbolic",
        "Wi-Fi",
        &ui::small_panel("Wi-Fi", "Connected to Outpost Lab"),
    ));
    rail.append(&ui::panel_button(
        "outpost-battery-symbolic",
        "Battery",
        &ui::small_panel("Battery", "92% remaining"),
    ));
    let (date, time) = date_labels();
    rail.append(&ui::date_panel_button(
        &date,
        &time,
        "Date and time",
        &date_panel(),
    ));

    window.set_child(Some(&rail));
    window.present();
    build_empty_state(application, workspace);
}

fn appearance_from_label(value: &str) -> Appearance {
    if value == "light" || value == "default" {
        Appearance::Light
    } else {
        Appearance::Dark
    }
}

fn apply_shell_appearance(
    settings: &gtk::Settings,
    provider: &gtk::CssProvider,
    appearance: Appearance,
) {
    settings.set_gtk_application_prefer_dark_theme(appearance == Appearance::Dark);
    provider.load_from_data(&outpost_tokens::shell_stylesheet_for(appearance));
}

fn watch_shell_appearance(settings: &gtk::Settings, provider: &gtk::CssProvider) {
    let desktop = gtk::gio::Settings::new("org.gnome.desktop.interface");
    let keep_alive = desktop.clone();
    let settings = settings.clone();
    let provider = provider.clone();
    desktop.connect_changed(Some("color-scheme"), move |desktop, _| {
        let _ = &keep_alive;
        apply_shell_appearance(
            &settings,
            &provider,
            appearance_from_label(desktop.string("color-scheme").as_str()),
        );
    });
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
    open.connect_clicked(move |button| {
        if issue_command(&format!("v1 launch {workspace} files\n")) {
            ui::dismiss_containing_panel(button);
        }
    });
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
    button.connect_clicked(move |button| {
        if issue_command(&format!("v1 launch {workspace} {application}\n")) {
            ui::dismiss_containing_panel(button);
        }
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

fn settings_panel(workspace: usize) -> GtkBox {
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
        if title == "Appearance" {
            item.add_css_class("active");
        }
        navigation.append(&item);
    }
    let controls = GtkBox::new(Orientation::Vertical, 10);
    controls.set_hexpand(true);
    controls.append(&ui::section_title("Appearance and Workspace"));
    let saved = Label::new(Some("Changes are saved automatically."));
    saved.add_css_class("outpost-panel-subtitle");
    saved.set_halign(Align::Start);
    controls.append(&saved);
    let appearance = env::var("OUTPOST_APPEARANCE").unwrap_or_else(|_| "dark".to_owned());
    let scroll_speed = env::var("OUTPOST_SCROLL_SPEED").unwrap_or_else(|_| "standard".to_owned());
    let layout = env::var("OUTPOST_LAYOUT").unwrap_or_else(|_| "floating".to_owned());
    let focus = env::var("OUTPOST_FOCUS").unwrap_or_else(|_| "click".to_owned());
    controls.append(&setting_choice_row(
        "Application appearance",
        "Tell supported applications whether to use dark or light mode.",
        [
            (
                "Dark",
                PreferenceCommand::Appearance("dark").encode(),
                appearance == "dark",
            ),
            (
                "Light",
                PreferenceCommand::Appearance("light").encode(),
                appearance == "light",
            ),
        ],
    ));
    controls.append(&setting_choice_row(
        "Scrolling speed",
        "Adjust wheel and touchpad scrolling without application-specific tuning.",
        [
            (
                "Slow",
                PreferenceCommand::ScrollSpeed("slow").encode(),
                scroll_speed == "slow",
            ),
            (
                "Standard",
                PreferenceCommand::ScrollSpeed("standard").encode(),
                scroll_speed == "standard",
            ),
            (
                "Fast",
                PreferenceCommand::ScrollSpeed("fast").encode(),
                scroll_speed == "fast",
            ),
        ],
    ));
    controls.append(&setting_choice_row(
        "Window layout",
        "Tile every window across the full Workspace or allow floating windows.",
        [
            (
                "Tiled",
                PreferenceCommand::Layout(workspace, "tiled").encode(),
                layout == "tiled",
            ),
            (
                "Floating",
                PreferenceCommand::Layout(workspace, "floating").encode(),
                layout == "floating",
            ),
        ],
    ));
    controls.append(&setting_choice_row(
        "Focus behavior",
        "Focus a window when it is clicked or when the pointer enters it.",
        [
            (
                "Click",
                PreferenceCommand::Focus(workspace, "click").encode(),
                focus == "click",
            ),
            (
                "Pointer",
                PreferenceCommand::Focus(workspace, "pointer").encode(),
                focus == "pointer",
            ),
        ],
    ));
    body.append(&navigation);
    body.append(&Separator::new(Orientation::Vertical));
    body.append(&controls);
    panel.append(&body);
    panel
}

fn setting_choice_row<const N: usize>(
    title: &str,
    detail: &str,
    choices: [(&str, String, bool); N],
) -> GtkBox {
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
    let segmented = GtkBox::new(Orientation::Horizontal, 0);
    segmented.add_css_class("outpost-segmented");
    let mut group = None::<ToggleButton>;
    for (label, command, active) in choices {
        let button = ToggleButton::with_label(label);
        if let Some(first) = &group {
            button.set_group(Some(first));
        } else {
            group = Some(button.clone());
        }
        button.set_active(active);
        button.connect_toggled(move |button| {
            if button.is_active() {
                issue_command(&command);
            }
        });
        segmented.append(&button);
    }
    segmented.set_valign(Align::Center);
    row.append(&segmented);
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

fn date_labels() -> (String, String) {
    let Ok(now) = glib::DateTime::now_local() else {
        return ("Date".to_owned(), "Time".to_owned());
    };
    let date = now
        .format("%b %-d")
        .map_or_else(|_| "Date".to_owned(), |value| value.to_string());
    let time = now
        .format("%H:%M")
        .map_or_else(|_| "Time".to_owned(), |value| value.to_string());
    (date, time)
}

fn issue_command(command: &str) -> bool {
    if let Err(error) = send_command(command) {
        eprintln!("Outpost shell command failed: {error}");
        false
    } else {
        true
    }
}

fn send_command(command: &str) -> std::io::Result<()> {
    let mut stream = UnixStream::connect(CONTROL_SOCKET)?;
    stream.write_all(command.as_bytes())?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::{PreferenceCommand, appearance_from_label, ui};
    use outpost_tokens::Appearance;

    #[test]
    fn preference_controls_emit_the_versioned_shell_protocol() {
        assert_eq!(
            PreferenceCommand::Appearance("light").encode(),
            "v1 appearance light\n"
        );
        assert_eq!(
            PreferenceCommand::ScrollSpeed("slow").encode(),
            "v1 scroll-speed slow\n"
        );
        assert_eq!(
            PreferenceCommand::Layout(2, "floating").encode(),
            "v1 layout 2 floating\n"
        );
        assert_eq!(
            PreferenceCommand::Focus(1, "pointer").encode(),
            "v1 focus 1 pointer\n"
        );
    }

    #[test]
    fn standard_desktop_color_scheme_selects_the_shell_palette() {
        assert_eq!(appearance_from_label("prefer-dark"), Appearance::Dark);
        assert_eq!(appearance_from_label("default"), Appearance::Light);
        assert_eq!(appearance_from_label("light"), Appearance::Light);
    }

    #[test]
    fn rail_icons_are_embedded_symbolic_svg_resources() {
        let icons = [
            include_str!("../resources/icons/scalable/actions/outpost-overview-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-applications-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-files-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-search-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-settings-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-audio-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-wifi-symbolic.svg"),
            include_str!("../resources/icons/scalable/actions/outpost-battery-symbolic.svg"),
        ];
        assert_eq!(icons.len(), 8);
        assert!(
            icons
                .iter()
                .all(|icon| icon.contains("<svg") && icon.contains("class=\"foreground\""))
        );
    }

    #[test]
    fn rail_panels_use_control_aligned_owned_pointers_without_a_gap() {
        assert_eq!(ui::PANEL_RAIL_OFFSET, 0);
        assert_eq!(ui::panel_pointer_y(4.0, 551.0), 10.0);
        assert_eq!(ui::panel_pointer_y(220.0, 551.0), 220.0);
        assert_eq!(ui::panel_pointer_y(548.0, 551.0), 541.0);
        assert_eq!(
            ui::panel_pointer_y_from_surfaces(300.0, 44.0, 40.0, 551.0),
            282.0
        );
        assert_eq!(
            ui::panel_pointer_y_from_surfaces(720.0, 52.0, 249.0, 551.0),
            497.0
        );
    }
}
