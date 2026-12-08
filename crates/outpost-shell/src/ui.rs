use gtk::{
    Align, ArrowType, Box as GtkBox, Button, Grid, Image, Label, MenuButton, Orientation, Popover,
    SearchEntry, Widget, prelude::*,
};
use outpost_tokens::{CONTROL_TARGET, PANEL_HEIGHT, PANEL_WIDTH};

pub fn icon_button(icon: &str, tooltip: &str) -> Button {
    let button = Button::new();
    button.set_child(Some(&Image::from_icon_name(icon)));
    button.set_size_request(CONTROL_TARGET, CONTROL_TARGET);
    button.set_halign(Align::Center);
    button.set_tooltip_text(Some(tooltip));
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
    popover.set_autohide(true);
    popover.set_child(Some(content));
    button.set_popover(Some(&popover));
    button
}

pub fn large_panel(title: &str, subtitle: &str) -> GtkBox {
    let content = GtkBox::new(Orientation::Vertical, 16);
    content.add_css_class("outpost-panel-content");
    content.set_size_request(PANEL_WIDTH, PANEL_HEIGHT);

    let heading = Label::new(Some(title));
    heading.add_css_class("outpost-panel-title");
    heading.set_halign(Align::Start);
    content.append(&heading);

    let description = Label::new(Some(subtitle));
    description.add_css_class("outpost-panel-subtitle");
    description.set_halign(Align::Start);
    description.set_wrap(true);
    content.append(&description);
    content
}

pub fn small_panel(title: &str, detail: &str) -> GtkBox {
    let content = GtkBox::new(Orientation::Vertical, 12);
    content.add_css_class("outpost-panel-content");
    content.set_size_request(320, -1);
    let heading = Label::new(Some(title));
    heading.add_css_class("outpost-section-title");
    heading.set_halign(Align::Start);
    let description = Label::new(Some(detail));
    description.add_css_class("outpost-panel-subtitle");
    description.set_halign(Align::Start);
    description.set_wrap(true);
    content.append(&heading);
    content.append(&description);
    content
}

pub fn search_field(placeholder: &str) -> SearchEntry {
    let search = SearchEntry::new();
    search.set_placeholder_text(Some(placeholder));
    search.set_hexpand(true);
    search
}

pub fn card(icon: &str, title: &str, detail: &str) -> Button {
    let content = GtkBox::new(Orientation::Vertical, 8);
    content.set_halign(Align::Center);
    content.set_valign(Align::Center);
    content.append(&Image::from_icon_name(icon));
    let title_label = Label::new(Some(title));
    title_label.add_css_class("outpost-card-title");
    let detail_label = Label::new(Some(detail));
    detail_label.add_css_class("outpost-card-detail");
    detail_label.set_wrap(true);
    detail_label.set_justify(gtk::Justification::Center);
    content.append(&title_label);
    content.append(&detail_label);

    let button = Button::new();
    button.add_css_class("outpost-card");
    button.set_child(Some(&content));
    button.set_size_request(172, 126);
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
