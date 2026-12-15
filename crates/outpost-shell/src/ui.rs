use gtk::{
    Align, Box as GtkBox, Button, Grid, Image, Label, Orientation, PolicyType, Popover, Revealer,
    RevealerTransitionType, ScrolledWindow, SearchEntry, Separator, Widget, prelude::*,
};
use outpost_tokens::{
    CONTROL_TARGET, PANEL_HEIGHT, PANEL_OUTPUT_PERCENT, PANEL_WIDTH, STATUS_CLUSTER_SPACING,
    STATUS_CONTROL_TARGET, STATUS_ICON_SIZE,
};
use std::time::Duration;

#[derive(Clone)]
pub struct PanelButton {
    button: Button,
    popover: Popover,
}

impl std::ops::Deref for PanelButton {
    type Target = Button;

    fn deref(&self) -> &Self::Target {
        &self.button
    }
}

impl PanelButton {
    pub fn widget(&self) -> &Button {
        &self.button
    }

    pub fn popover(&self) -> Popover {
        self.popover.clone()
    }

    pub fn popup(&self) {
        self.popover.popup();
    }
}

pub const PANEL_RAIL_OFFSET: i32 = 0;
pub const PANEL_AUTOHIDE: bool = false;
pub const POWER_CONTROL_TARGET: i32 = 40;
pub const STATUS_TRAY_WIDTH: i32 = 44;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PanelContract {
    pub width: i32,
    pub height: i32,
    pub transition_ms: u32,
    pub has_close_control: bool,
    pub rail_adjacent: bool,
    pub top_aligned: bool,
    pub has_backdrop: bool,
    pub max_output_percent: i32,
    pub scrolls_vertically: bool,
}

pub const PANEL_CONTRACT: PanelContract = PanelContract {
    width: PANEL_WIDTH,
    height: PANEL_HEIGHT,
    transition_ms: 200,
    has_close_control: false,
    rail_adjacent: true,
    top_aligned: true,
    has_backdrop: true,
    max_output_percent: PANEL_OUTPUT_PERCENT,
    scrolls_vertically: true,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatusContract {
    pub target: i32,
    pub icon_size: i32,
    pub spacing: i32,
    pub has_backdrop: bool,
    pub autohide: bool,
}

pub const STATUS_CONTRACT: StatusContract = StatusContract {
    target: STATUS_CONTROL_TARGET,
    icon_size: STATUS_ICON_SIZE,
    spacing: STATUS_CLUSTER_SPACING,
    has_backdrop: false,
    autohide: false,
};

fn attach_panel_popover(popover: &Popover, content: &impl IsA<Widget>) {
    let surface = GtkBox::new(Orientation::Horizontal, 0);
    surface.add_css_class("outpost-panel-surface");
    let transition = Revealer::new();
    transition.set_transition_type(RevealerTransitionType::Crossfade);
    transition.set_transition_duration(PANEL_CONTRACT.transition_ms);
    transition.set_reveal_child(false);
    transition.set_child(Some(content));

    let viewport = ScrolledWindow::new();
    viewport.set_policy(
        PolicyType::Never,
        if content.has_css_class("outpost-fixed-panel") {
            PolicyType::Never
        } else {
            PolicyType::Automatic
        },
    );
    viewport.set_min_content_width(PANEL_CONTRACT.width);
    viewport.set_max_content_width(PANEL_CONTRACT.width);
    viewport.set_min_content_height(PANEL_CONTRACT.height);
    viewport.set_max_content_height(PANEL_CONTRACT.height);
    viewport.set_propagate_natural_width(false);
    viewport.set_propagate_natural_height(false);
    viewport.set_child(Some(&transition));
    surface.append(&viewport);

    popover.set_has_arrow(false);
    popover.set_child(Some(&surface));
    popover.connect_map({
        let transition = transition.clone();
        move |popover| {
            transition.set_reveal_child(false);
            let popover = popover.downgrade();
            let transition = transition.clone();
            gtk::glib::idle_add_local_once(move || {
                if popover.upgrade().is_some_and(|popover| popover.is_mapped()) {
                    transition.set_reveal_child(true);
                }
            });
        }
    });
    popover.connect_unmap(move |_| transition.set_reveal_child(false));
}

fn find_revealer(widget: &Widget) -> Option<Revealer> {
    if let Ok(revealer) = widget.clone().downcast::<Revealer>() {
        return Some(revealer);
    }
    let mut child = widget.first_child();
    while let Some(current) = child {
        if let Some(revealer) = find_revealer(&current) {
            return Some(revealer);
        }
        child = current.next_sibling();
    }
    None
}

fn animated_popdown(popover: &Popover) {
    let Some(revealer) = find_revealer(popover.upcast_ref()) else {
        popover.popdown();
        return;
    };
    revealer.set_reveal_child(false);
    let popover = popover.clone();
    gtk::glib::timeout_add_local_once(
        Duration::from_millis(u64::from(PANEL_CONTRACT.transition_ms)),
        move || popover.popdown(),
    );
}

pub fn icon_button(icon: &str, tooltip: &str) -> Button {
    let button = Button::new();
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(24);
    button.set_child(Some(&image));
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
    button
}

pub fn date_panel_button(tooltip: &str, content: &impl IsA<Widget>) -> PanelButton {
    let button = Button::new();
    button.add_css_class("outpost-date-button");
    button.add_css_class("outpost-status-button");
    button.set_size_request(STATUS_TRAY_WIDTH, STATUS_CONTRACT.target + 6);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));

    let clock = GtkBox::new(Orientation::Vertical, 0);
    clock.set_halign(Align::Center);
    let date = Label::new(None);
    date.add_css_class("outpost-date-day");
    let time = Label::new(None);
    time.add_css_class("outpost-date-time");
    clock.append(&date);
    clock.append(&time);
    let update_clock = move || {
        let (date_text, time_text) = crate::date_labels();
        date.set_text(&date_text);
        time.set_text(&time_text);
        gtk::glib::ControlFlow::Continue
    };
    update_clock();
    gtk::glib::timeout_add_seconds_local(30, update_clock);
    button.set_child(Some(&clock));

    let popover = Popover::new();
    popover.add_css_class("outpost-status-popover");
    popover.set_position(gtk::PositionType::Right);
    popover.set_offset(PANEL_RAIL_OFFSET, 0);
    popover.set_autohide(STATUS_CONTRACT.autohide);
    attach_status_popover(&popover, content);
    panel_control(button, popover)
}

pub fn panel_button(icon: &str, tooltip: &str, content: &impl IsA<Widget>) -> PanelButton {
    let button = icon_button(icon, tooltip);
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);

    let popover = Popover::new();
    popover.add_css_class("outpost-panel");
    popover.set_position(gtk::PositionType::Right);
    popover.set_offset(PANEL_RAIL_OFFSET, 0);
    popover.set_autohide(PANEL_AUTOHIDE);
    attach_panel_popover(&popover, content);
    panel_control(button, popover)
}

pub fn status_panel_button(icon: &str, tooltip: &str, content: &impl IsA<Widget>) -> PanelButton {
    let button = icon_button(icon, tooltip);
    button.add_css_class("outpost-status-button");
    button.set_size_request(STATUS_CONTRACT.target, STATUS_CONTRACT.target);
    button.set_halign(Align::Center);

    let popover = Popover::new();
    popover.add_css_class("outpost-status-popover");
    popover.set_position(gtk::PositionType::Right);
    popover.set_offset(0, 0);
    popover.set_autohide(STATUS_CONTRACT.autohide);
    attach_status_popover(&popover, content);
    panel_control(button, popover)
}

fn attach_status_popover(popover: &Popover, content: &impl IsA<Widget>) {
    let surface = GtkBox::new(Orientation::Vertical, 0);
    surface.add_css_class("outpost-status-surface");
    let transition = Revealer::new();
    transition.set_transition_type(RevealerTransitionType::Crossfade);
    transition.set_transition_duration(PANEL_CONTRACT.transition_ms);
    transition.set_reveal_child(false);
    transition.set_child(Some(content));
    surface.append(&transition);
    popover.set_has_arrow(false);
    popover.set_child(Some(&surface));
    popover.connect_map({
        let transition = transition.clone();
        move |_| transition.set_reveal_child(true)
    });
    popover.connect_unmap(move |_| transition.set_reveal_child(false));
}

fn panel_control(button: Button, popover: Popover) -> PanelButton {
    button.add_css_class("outpost-panel-control");
    popover.set_parent(&button);
    popover.connect_map({
        let button = button.clone();
        move |_| button.add_css_class("active")
    });
    popover.connect_unmap({
        let button = button.clone();
        move |_| button.remove_css_class("active")
    });
    button.connect_clicked({
        let popover = popover.clone();
        move |_| {
            if popover.is_visible() {
                animated_popdown(&popover);
            } else {
                popover.popup();
            }
        }
    });
    PanelButton { button, popover }
}

/// Keep rail panels non-modal so one rail click can crossfade to another panel.
/// Mapping a panel fades every peer out while its own deferred reveal fades in.
pub fn coordinate_panel_buttons(buttons: &[PanelButton]) {
    let popovers = buttons.iter().map(PanelButton::popover).collect::<Vec<_>>();
    for active in &popovers {
        let peers = popovers.clone();
        let active = active.clone();
        active.clone().connect_map(move |_| {
            for peer in &peers {
                if peer != &active {
                    // A delayed popdown can outlive a later reopen and close the
                    // panel on the user's first click. Peer switching must be
                    // synchronous; the newly mapped panel still fades in.
                    peer.popdown();
                }
            }
        });
    }
}

pub fn large_panel(title: &str, subtitle: &str) -> GtkBox {
    panel(title, subtitle)
}

pub fn dismiss_containing_panel(widget: &impl IsA<Widget>) {
    let Some(widget) = widget.ancestor(Popover::static_type()) else {
        return;
    };
    if let Ok(popover) = widget.downcast::<Popover>() {
        animated_popdown(&popover);
    }
}

pub fn dismiss_containing_panel_now(widget: &impl IsA<Widget>) {
    let Some(widget) = widget.ancestor(Popover::static_type()) else {
        return;
    };
    if let Ok(popover) = widget.downcast::<Popover>() {
        popover.popdown();
    }
}

fn panel(title: &str, subtitle: &str) -> GtkBox {
    let content = GtkBox::new(Orientation::Vertical, 16);
    content.add_css_class("outpost-panel-content");
    content.set_size_request(PANEL_WIDTH, PANEL_HEIGHT);

    let heading = Label::new(Some(title));
    heading.add_css_class("outpost-panel-title");
    heading.set_halign(Align::Start);
    heading.set_hexpand(true);
    content.append(&heading);

    if !subtitle.is_empty() {
        let description = Label::new(Some(subtitle));
        description.add_css_class("outpost-panel-subtitle");
        description.set_halign(Align::Start);
        description.set_wrap(true);
        content.append(&description);
    }
    content
}

pub fn recent_strip() -> GtkBox {
    let strip = GtkBox::new(Orientation::Horizontal, 24);
    for icon in [
        "document-new-symbolic",
        "folder-symbolic",
        "document-new-symbolic",
    ] {
        let item = GtkBox::new(Orientation::Horizontal, 12);
        item.set_hexpand(true);
        let image = Image::from_icon_name(icon);
        image.set_pixel_size(26);
        item.append(&image);
        let lines = GtkBox::new(Orientation::Vertical, 7);
        lines.set_hexpand(true);
        let primary = GtkBox::new(Orientation::Horizontal, 0);
        primary.add_css_class("outpost-recent-primary");
        primary.set_size_request(106, 9);
        primary.set_halign(Align::Start);
        let secondary = GtkBox::new(Orientation::Horizontal, 0);
        secondary.add_css_class("outpost-recent-secondary");
        secondary.set_size_request(52, 7);
        secondary.set_halign(Align::Start);
        lines.append(&primary);
        lines.append(&secondary);
        item.append(&lines);
        strip.append(&item);
    }
    strip
}

pub fn small_panel(title: &str, detail: &str) -> GtkBox {
    let content = GtkBox::new(Orientation::Vertical, 7);
    content.add_css_class("outpost-status-content");
    let header = GtkBox::new(Orientation::Vertical, 2);
    header.add_css_class("outpost-status-header");
    let heading = Label::new(Some(title));
    heading.add_css_class("outpost-status-title");
    heading.set_halign(Align::Start);
    header.append(&heading);
    if !detail.is_empty() {
        let description = Label::new(Some(detail));
        description.add_css_class("outpost-panel-subtitle");
        description.set_halign(Align::Start);
        description.set_wrap(true);
        header.append(&description);
    }
    content.append(&header);
    content
}

pub fn search_field(placeholder: &str) -> SearchEntry {
    let search = SearchEntry::new();
    search.add_css_class("outpost-search");
    search.set_placeholder_text(Some(placeholder));
    search.set_hexpand(true);
    search
}

pub fn card(icon: &str, title: &str, detail: &str) -> Button {
    let content = GtkBox::new(Orientation::Vertical, 8);
    content.set_halign(Align::Center);
    content.set_valign(Align::Center);
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(36);
    content.append(&image);
    let title_label = Label::new(Some(title));
    title_label.add_css_class("outpost-card-title");
    let detail_label = Label::new(Some(detail));
    detail_label.add_css_class("outpost-card-detail");
    detail_label.set_wrap(true);
    detail_label.set_justify(gtk::Justification::Center);
    content.append(&title_label);
    if !detail.is_empty() {
        content.append(&detail_label);
    }

    let button = Button::new();
    button.add_css_class("outpost-card");
    button.set_child(Some(&content));
    button.set_size_request(153, 110);
    button
}

pub fn card_grid(columns: i32, cards: &[Button]) -> Grid {
    let grid = Grid::new();
    grid.set_row_spacing(14);
    grid.set_column_spacing(14);
    grid.set_halign(Align::Start);
    for (index, card) in cards.iter().enumerate() {
        let index = i32::try_from(index).expect("Gate 5 panel card count fits i32");
        grid.attach(card, index % columns, index / columns, 1, 1);
    }
    grid
}

pub fn section_title(text: &str) -> Label {
    let title = Label::new(Some(text));
    title.add_css_class("outpost-section-title");
    title.set_halign(Align::Start);
    title
}

pub fn divider() -> Separator {
    Separator::new(Orientation::Horizontal)
}

pub fn list_row(icon: &str, title: &str, detail: &str, trailing: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 14);
    row.set_margin_start(12);
    row.set_margin_end(12);
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(28);
    row.append(&image);

    let labels = GtkBox::new(Orientation::Vertical, 2);
    labels.set_hexpand(true);
    let title_label = Label::new(Some(title));
    title_label.add_css_class("outpost-card-title");
    title_label.set_halign(Align::Start);
    let detail_label = Label::new(Some(detail));
    detail_label.add_css_class("outpost-card-detail");
    detail_label.set_halign(Align::Start);
    labels.append(&title_label);
    if !detail.is_empty() {
        labels.append(&detail_label);
    }
    row.append(&labels);

    if !trailing.is_empty() {
        let trailing_label = Label::new(Some(trailing));
        trailing_label.add_css_class("outpost-card-detail");
        row.append(&trailing_label);
    }

    let button = Button::new();
    button.add_css_class("outpost-list-row");
    button.set_child(Some(&row));
    button.set_hexpand(true);
    button
}

pub fn nav_row(icon: &str, title: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(22);
    let label = Label::new(Some(title));
    label.set_halign(Align::Start);
    label.set_hexpand(true);
    row.append(&image);
    row.append(&label);
    let button = Button::new();
    button.add_css_class("outpost-nav-row");
    button.set_child(Some(&row));
    button
}

pub fn place_row(icon: &str, title: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 9);
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(16);
    let title = Label::new(Some(title));
    title.add_css_class("outpost-file-name");
    title.set_halign(Align::Start);
    title.set_hexpand(true);
    row.append(&image);
    row.append(&title);
    let button = Button::new();
    button.add_css_class("outpost-place-row");
    button.set_child(Some(&row));
    button
}

pub fn file_row(icon: &str, name: &str, kind: &str, size: &str) -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 9);
    row.set_margin_start(8);
    row.set_margin_end(8);
    let image = Image::from_icon_name(icon);
    image.set_pixel_size(18);
    row.append(&image);
    let name = Label::new(Some(name));
    name.add_css_class("outpost-file-name");
    name.set_halign(Align::Start);
    name.set_ellipsize(gtk::pango::EllipsizeMode::End);
    name.set_hexpand(true);
    row.append(&name);
    let kind = Label::new(Some(kind));
    kind.add_css_class("outpost-file-detail");
    kind.set_width_chars(14);
    kind.set_halign(Align::Start);
    row.append(&kind);
    let size = Label::new(Some(size));
    size.add_css_class("outpost-file-detail");
    size.set_width_chars(10);
    size.set_halign(Align::End);
    row.append(&size);
    let button = Button::new();
    button.add_css_class("outpost-file-row");
    button.set_child(Some(&row));
    button.set_hexpand(true);
    button
}
