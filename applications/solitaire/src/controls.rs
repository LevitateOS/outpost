use crate::{Ui, button, game::Theme};
use gtk::{
    Orientation::{Horizontal, Vertical},
    prelude::*,
};
use std::{cell::RefCell, rc::Rc};

pub const CSS: &str = "
.game-trigger > button {border:none;box-shadow:none;}
.game-trigger > button:not(:hover):not(:checked):not(:active) {background:transparent;}
.game-trigger > button:focus-visible:not(:checked) {outline:none;color:#8cd3c8;}
.sol, .game-menu {background:#161f20;color:#f4ebdc;font-size:15px;}
.sol button, .game-menu button {color:#f4ebdc;background:#2b3737;border:1px solid #455151;box-shadow:none;padding:5px 12px;min-height:24px;border-radius:6px;font-weight:600;}
.sol button:hover, .game-menu button:hover {background:#384e4b;}
.sol button.on {color:#221a0e;background:#ffb34c;border-color:#ffc875;}
.game-menu {padding:6px;min-width:208px;}
.game-menu button {background:transparent;border:none;font-weight:normal;padding:6px 12px;}
.game-menu button:hover, .game-menu button:focus-visible {background:#304441;}
.game-menu separator {background:#43504e;min-height:1px;margin:4px 10px;}
.game-menu image {color:#bcd4cc;margin-right:5px;}
.game-menu image.mark {color:#ffbd61;}
.sol .actions {background:transparent;padding:10px 8px;}
.sol .actions button {background:transparent;border:none;box-shadow:none;border-radius:0;font-size:16px;font-weight:normal;padding:0 16px;min-height:30px;color:#e8e6dd;}
.sol .actions button + button {border-left:1px solid rgba(225,243,232,0.24);}
.sol .actions button:disabled {opacity:0.55;}
.sol .actions button.on, .notice {color:#ffcb80;}
/* Match the amber falloff in the desktop's draw_overview_actions. */
.sol .actions button:hover:not(:disabled) {
    background-image:radial-gradient(ellipse closest-side, rgba(209,148,64,0.16) 0%, rgba(209,148,64,0.09) 52%, rgba(209,148,64,0) 100%);
}
.sol .actions button:active {color:#79dcc8;}
.sol .actions image { -gtk-icon-size:19px; }
.sol .actions .stats {color:#dedfd7;font-weight:normal;padding:0 10px;}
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
.sol .ledger checkbutton:focus-visible, .sol button:focus-visible {
    outline:2px solid #8cd3c8;outline-offset:1px;
}
";
pub fn action(name: &str, icon: &str) -> gtk::Button {
    row_button(name, &gtk::Image::from_icon_name(icon))
}

pub fn draw_choice(name: &str) -> (gtk::Button, gtk::Image) {
    let mark = gtk::Image::from_icon_name("object-select-symbolic");
    mark.add_css_class("mark");
    (row_button(name, &mark), mark)
}

fn row_button(name: &str, icon: &gtk::Image) -> gtk::Button {
    let row = gtk::Box::new(Horizontal, 7);
    row.append(icon);
    row.append(&gtk::Label::new(Some(name)));
    let b = gtk::Button::new();
    b.set_child(Some(&row));
    b
}

pub fn settings(
    pages: &gtk::Stack,
    open: &gtk::Button,
    vegas: &gtk::Button,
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
        (Theme::Charcoal, "Outpost charcoal"),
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
    let preferences = gtk::Box::new(Horizontal, 20);
    preferences.append(&sound);
    preferences.append(vegas);
    vegas.set_tooltip_text(Some("Changing scoring starts a new deal"));
    options.append(&preferences);
    page.append(&options);
    let help = gtk::Label::new(Some(
        "Space draws   ·   H hints   ·   Ctrl+Z undoes   ·   Ctrl+Y redoes   ·   S opens statistics\nDouble-click a card to send it home. Right-click the table to send all eligible cards.\n\nClassic awards 10 points per card sent home. Vegas carries over between games. Each deal or replay costs $52 and pays $5 per card home.\nIn both scoring modes, Draw 1 allows three passes and Draw 3 allows unlimited passes.",
    ));
    help.set_xalign(0.);
    help.set_wrap(true);
    help.add_css_class("muted");
    page.append(&help);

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

#[cfg(target_os = "linux")]
#[test]
#[ignore = "needs a GTK display"]
#[allow(deprecated)]
fn hover_glow_fades_to_transparent_at_action_edges() {
    gtk::init().unwrap();
    let css = gtk::CssProvider::new();
    css.load_from_data(CSS);
    let root = gtk::Box::new(Vertical, 0);
    root.add_css_class("sol");
    let actions = gtk::Box::new(Horizontal, 0);
    actions.add_css_class("actions");
    root.append(&actions);
    for (hover, enabled) in [(true, true), (false, true), (true, false)] {
        let b = action("Undo", "edit-undo-symbolic");
        actions.append(&b);
        b.set_sensitive(enabled);
        if hover {
            b.set_state_flags(gtk::StateFlags::PRELIGHT, false);
        }
        let style = b.style_context();
        style.add_provider(&css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 100, 30).unwrap();
        gtk::render_background(
            &style,
            &cairo::Context::new(&surface).unwrap(),
            0.,
            0.,
            100.,
            30.,
        );
        let pixels = surface.data().unwrap();
        let alpha = |x: usize| pixels[(1500 + x) * 4 + 3];
        if hover && enabled {
            assert!(alpha(50) > alpha(25) && alpha(25) > alpha(3));
            assert!(alpha(3) < 6);
        } else {
            assert_eq!(alpha(50), 0);
        }
    }
}
