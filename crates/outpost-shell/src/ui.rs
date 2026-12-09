use gtk::gdk::prelude::PopupExt;
use gtk::{
    Align, ArrowType, Box as GtkBox, Button, DrawingArea, Grid, Image, Label, MenuButton,
    Orientation, Overlay, PolicyType, Popover, Revealer, RevealerTransitionType, ScrolledWindow,
    SearchEntry, Separator, Widget, prelude::*,
};
use outpost_tokens::{CONTROL_TARGET, PANEL_HEIGHT, PANEL_WIDTH};
use std::{cell::Cell, rc::Rc, time::Duration};

pub const PANEL_RAIL_OFFSET: i32 = 0;
pub const PANEL_AUTOHIDE: bool = false;
const PANEL_POINTER_SIZE: i32 = 12;
const PANEL_POINTER_HALF_HEIGHT: f64 = 9.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PanelContract {
    pub width: i32,
    pub height: i32,
    pub transition_ms: u32,
    pub has_close_control: bool,
}

pub const PANEL_CONTRACT: PanelContract = PanelContract {
    width: PANEL_WIDTH,
    height: PANEL_HEIGHT,
    transition_ms: 200,
    has_close_control: false,
};

pub fn panel_pointer_y(target_y: f64, panel_height: f64) -> f64 {
    target_y.clamp(
        PANEL_POINTER_HALF_HEIGHT + 1.0,
        panel_height - PANEL_POINTER_HALF_HEIGHT - 1.0,
    )
}

pub fn panel_pointer_y_from_surfaces(
    control_y: f64,
    control_height: f64,
    popup_y: f64,
    panel_height: f64,
) -> f64 {
    panel_pointer_y(control_y + control_height / 2.0 - popup_y, panel_height)
}

fn attach_panel_popover(button: &MenuButton, popover: &Popover, content: &impl IsA<Widget>) {
    let root = Overlay::new();
    let surface = GtkBox::new(Orientation::Horizontal, 0);
    surface.add_css_class("outpost-panel-surface");
    surface.set_margin_start(PANEL_POINTER_SIZE - 1);
    let transition = Revealer::new();
    transition.set_transition_type(RevealerTransitionType::Crossfade);
    transition.set_transition_duration(PANEL_CONTRACT.transition_ms);
    transition.set_reveal_child(false);
    transition.set_child(Some(content));

    let viewport = ScrolledWindow::new();
    viewport.set_policy(PolicyType::Never, PolicyType::Never);
    viewport.set_min_content_width(PANEL_CONTRACT.width);
    viewport.set_max_content_width(PANEL_CONTRACT.width);
    viewport.set_min_content_height(PANEL_CONTRACT.height);
    viewport.set_max_content_height(PANEL_CONTRACT.height);
    viewport.set_propagate_natural_width(false);
    viewport.set_propagate_natural_height(false);
    viewport.set_child(Some(&transition));
    surface.append(&viewport);
    root.set_child(Some(&surface));

    let pointer_y = Rc::new(Cell::new(None));
    let pointer = DrawingArea::new();
    pointer.set_can_target(false);
    pointer.set_halign(Align::Fill);
    pointer.set_valign(Align::Fill);
    pointer.set_hexpand(true);
    pointer.set_vexpand(true);
    pointer.set_draw_func({
        let pointer_y = Rc::clone(&pointer_y);
        move |area, context, _width, _height| {
            let Some(y) = pointer_y.get() else {
                return;
            };
            let style = area.style_context();
            let surface = style
                .lookup_color("outpost_panel_surface")
                .unwrap_or_else(|| gtk::gdk::RGBA::new(0.094, 0.122, 0.129, 1.0));
            let border = style
                .lookup_color("outpost_panel_border")
                .unwrap_or_else(|| gtk::gdk::RGBA::new(1.0, 1.0, 1.0, 0.17));

            context.move_to(f64::from(PANEL_POINTER_SIZE), y - PANEL_POINTER_HALF_HEIGHT);
            context.line_to(1.0, y);
            context.line_to(f64::from(PANEL_POINTER_SIZE), y + PANEL_POINTER_HALF_HEIGHT);
            context.close_path();
            context.set_source_rgba(
                f64::from(surface.red()),
                f64::from(surface.green()),
                f64::from(surface.blue()),
                f64::from(surface.alpha()),
            );
            let _ = context.fill_preserve();
            context.set_source_rgba(
                f64::from(border.red()),
                f64::from(border.green()),
                f64::from(border.blue()),
                f64::from(border.alpha()),
            );
            context.set_line_width(1.0);
            let _ = context.stroke();
        }
    });
    root.add_overlay(&pointer);
    root.set_clip_overlay(&pointer, false);

    popover.set_has_arrow(false);
    popover.set_child(Some(&root));
    button.set_popover(Some(popover));
    popover.connect_map({
        let button = button.clone();
        let root = root.clone();
        let pointer = pointer.clone();
        let transition = transition.clone();
        move |_| {
            let button = button.clone();
            let root = root.clone();
            let pointer = pointer.clone();
            let transition = transition.clone();
            let pointer_y = Rc::clone(&pointer_y);
            gtk::glib::idle_add_local_once(move || {
                transition.set_reveal_child(true);
                let Some(rail_root) = button.root() else {
                    return;
                };
                let Some(control) =
                    button.compute_point(&rail_root, &gtk::graphene::Point::new(0.0, 0.0))
                else {
                    return;
                };
                let Some(surface) = root.native().and_then(|native| native.surface()) else {
                    return;
                };
                let Ok(popup) = surface.dynamic_cast::<gtk::gdk::Popup>() else {
                    return;
                };
                pointer_y.set(Some(panel_pointer_y_from_surfaces(
                    f64::from(control.y()),
                    f64::from(button.height()),
                    f64::from(popup.position_y()),
                    f64::from(root.height()),
                )));
                pointer.queue_draw();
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

pub fn date_panel_button(
    date: &str,
    time: &str,
    tooltip: &str,
    content: &impl IsA<Widget>,
) -> MenuButton {
    let button = MenuButton::new();
    button.add_css_class("outpost-date-button");
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET + 6);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
    button.set_direction(ArrowType::Right);

    let clock = GtkBox::new(Orientation::Vertical, 0);
    clock.set_halign(Align::Center);
    let date = Label::new(Some(date));
    date.add_css_class("outpost-date-day");
    let time = Label::new(Some(time));
    time.add_css_class("outpost-date-time");
    clock.append(&date);
    clock.append(&time);
    MenuButton::set_child(&button, Some(&clock));

    let popover = Popover::new();
    popover.add_css_class("outpost-panel");
    popover.set_position(gtk::PositionType::Right);
    popover.set_offset(PANEL_RAIL_OFFSET, 0);
    popover.set_autohide(PANEL_AUTOHIDE);
    attach_panel_popover(&button, &popover, content);
    button
}

pub fn panel_button(icon: &str, tooltip: &str, content: &impl IsA<Widget>) -> MenuButton {
    let button = MenuButton::new();
    button.set_icon_name(icon);
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
    button.set_direction(ArrowType::Right);

    let popover = Popover::new();
    popover.add_css_class("outpost-panel");
    popover.set_position(gtk::PositionType::Right);
    popover.set_offset(PANEL_RAIL_OFFSET, 0);
    popover.set_autohide(PANEL_AUTOHIDE);
    attach_panel_popover(&button, &popover, content);
    button
}

/// Keep rail panels non-modal so one rail click can replace another panel.
/// Mapping a panel closes every peer in the same rail group.
pub fn coordinate_panel_buttons(buttons: &[MenuButton]) {
    let popovers = buttons
        .iter()
        .filter_map(MenuButton::popover)
        .collect::<Vec<_>>();
    for active in &popovers {
        let peers = popovers.clone();
        let active = active.clone();
        active.clone().connect_map(move |_| {
            for peer in &peers {
                if peer != &active {
                    animated_popdown(peer);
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
    panel(title, detail)
}

pub fn search_field(placeholder: &str) -> SearchEntry {
    let search = SearchEntry::new();
    search.add_css_class("outpost-search");
    search.set_placeholder_text(Some(placeholder));
    search.set_hexpand(true);
    search
}

pub fn path_button() -> Button {
    let row = GtkBox::new(Orientation::Horizontal, 12);
    let home = Image::from_icon_name("user-home-symbolic");
    home.set_pixel_size(22);
    row.append(&home);
    row.append(&Label::new(Some("Home")));
    row.append(&Label::new(Some("›")));
    row.append(&Label::new(Some("Projects")));
    let button = Button::new();
    button.add_css_class("outpost-path");
    button.set_child(Some(&row));
    button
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
