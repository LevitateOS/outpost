use crate::{Ui, button, game::Theme};
use gtk::{
    Orientation::{Horizontal, Vertical},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

pub const CSS: &str = "
.sol, .game-menu {background:#161f20;color:#f4ebdc;font-size:15px;}
.sol button, .game-menu button {color:#f4ebdc;background:#2b3737;border:1px solid #455151;box-shadow:none;padding:5px 12px;min-height:24px;border-radius:6px;font-weight:600;}
.sol button:hover, .game-menu button:hover {background:#384e4b;}
.sol button.on, .game-menu button.on {color:#221a0e;background:#ffb34c;border-color:#ffc875;}
.game-menu {padding:8px;min-width:180px;}
.game-menu button {background:transparent;border-color:transparent;}
.sol .actions {padding:5px 10px;background:linear-gradient(to right,#102827,#152022);}
.sol .actions button {background:transparent;border:none;font-weight:normal;padding:5px 10px;}
.sol .actions button:hover {background:rgba(134,216,196,0.13);color:#fff7e7;}
.sol .actions button:active {background:#24534d;}
.sol .actions button:disabled {opacity:0.48;}
.sol .actions button.on, .sol .stats, .notice {color:#ffcb80;font-weight:bold;}
.sol .actions button + button {border-left:1px solid #425352;border-radius:0;}
.sol .actions image { -gtk-icon-size:18px; }
.sol .ledger checkbutton {padding:9px 12px;border:1px solid #49615c;border-radius:6px;}
.sol .ledger checkbutton:hover {background:#284941;}
.sol .ledger checkbutton:checked {border-color:#e9ae55;color:#ffd08b;}
.sol .ledger checkbutton radio, .sol .ledger checkbutton check {
    min-width:14px;min-height:14px;margin-right:9px;border:1px solid #96b6ad;border-radius:3px;
}
.sol .ledger checkbutton radio {border-radius:50%;}
.sol .ledger checkbutton:checked radio, .sol .ledger checkbutton:checked check {
    background:#ffbc58;box-shadow:inset 0 0 0 3px #163530;border-color:#ffbc58;
}
.sol .ledger checkbutton:focus-visible, .sol button:focus-visible, .game-menu button:focus-visible {
    outline:2px solid #8cd3c8;outline-offset:1px;
}
";
pub fn action(name: &str, icon: &str) -> gtk::Button {
    let row = gtk::Box::new(Horizontal, 7);
    row.append(&gtk::Image::from_icon_name(icon));
    row.append(&gtk::Label::new(Some(name)));
    let b = gtk::Button::new();
    b.set_child(Some(&row));
    b
}

pub fn settings(
    pages: &gtk::Stack,
    open: &gtk::Button,
    stats: &gtk::Button,
    state: Rc<RefCell<Ui>>,
    area: &gtk::DrawingArea,
) {
    let page = gtk::Box::new(Vertical, 16);
    page.add_css_class("ledger");
    let head = gtk::Box::new(Horizontal, 10);
    let title = gtk::Label::new(Some("Settings"));
    title.add_css_class("title");
    title.set_hexpand(true);
    title.set_xalign(0.);
    head.append(&title);
    let back = button("Back to game");
    back.add_css_class("on");
    head.append(&back);
    page.append(&head);

    let options = gtk::Box::new(Vertical, 10);
    options.add_css_class("results");
    let label = gtk::Label::new(Some("Table theme"));
    label.set_xalign(0.);
    label.add_css_class("muted");
    options.append(&label);
    let choices = gtk::Box::new(Horizontal, 20);
    choices.set_homogeneous(true);
    let mut first = None;
    for (theme, name) in [
        (Theme::Paper, "Outpost paper"),
        (Theme::Emerald, "Emerald felt"),
        (Theme::Midnight, "Midnight felt"),
    ] {
        let choice = gtk::CheckButton::with_label(name);
        if first.is_none() {
            first = Some(choice.clone())
        } else {
            choice.set_group(first.as_ref())
        }
        choice.set_active(state.borrow().game.theme == theme);
        let st = state.clone();
        let area = area.downgrade();
        choice.connect_toggled(move |w| {
            if w.is_active() {
                let mut u = st.borrow_mut();
                u.game.theme = theme;
                u.persist();
                if let Some(a) = area.upgrade() {
                    a.queue_draw()
                }
            }
        });
        choices.append(&choice)
    }
    options.append(&choices);
    options.append(&gtk::Separator::new(Horizontal));
    let sound = gtk::CheckButton::with_label("Card sounds");
    sound.set_halign(gtk::Align::Start);
    sound.set_active(!state.borrow().game.muted);
    sound.connect_toggled(move |w| {
        let mut u = state.borrow_mut();
        u.game.muted = !w.is_active();
        u.persist()
    });
    options.append(&sound);
    page.append(&options);
    let help = gtk::Label::new(Some(
        "Space draws   ·   H hints   ·   Ctrl+Z undoes   ·   Ctrl+Y redoes   ·   S opens statistics\nDouble-click a card to send it home. Right-click the table to send all eligible cards.\n\nClassic awards 10 points per card sent home. Vegas starts at −$52 and pays $5 per card.\nVegas allows one pass in Draw 1 and three passes in Draw 3.",
    ));
    help.set_xalign(0.);
    help.set_wrap(true);
    help.add_css_class("muted");
    page.append(&help);
    stats.set_halign(gtk::Align::Start);
    page.append(stats);
    pages.add_named(&page, Some("settings"));
    for (b, name) in [(open, "settings"), (&back, "game")] {
        let weak = pages.downgrade();
        b.connect_clicked(move |_| {
            if let Some(p) = weak.upgrade() {
                p.set_visible_child_name(name)
            }
        });
    }
}
