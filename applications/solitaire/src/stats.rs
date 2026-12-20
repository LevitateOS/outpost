use crate::{Ui, button, game::Record};
use gtk::prelude::*;
use std::{cell::RefCell, rc::Rc};

pub const CSS: &str = "
.sol .ledger { background: #102521; padding: 22px 32px; }
.ledger .title {font-size: 26px; font-weight: bold; color: #fff6df;}
.ledger .muted {color: #a6c6bc; font-size: 14px;}
.ledger .value {font-size: 28px; font-weight: bold; color:#ffd08b;}
.ledger .metric {background:#203a34; padding: 12px; border-radius: 9px;}
.ledger .results {background:#182e29; padding:16px 20px; border-radius: 9px;}
.ledger progressbar trough {background:#344e46; min-height:6px; border:none;}
.ledger progressbar progress {background:#49cbb3; min-height:6px; border:none;}
.sol .ledger button.reset {background:#342725; color:#ffb4a8; border-color:#894b40;}
.sol .ledger button.reset:hover {background:#603630;}
";
fn label(s: &str, class: &str) -> gtk::Label {
    let l = gtk::Label::new(Some(s));
    l.add_css_class(class);
    l.set_xalign(0.);
    l
}
fn rate(wins: u64, played: u64) -> String {
    if played == 0 {
        "—".into()
    } else {
        format!("{:.1}%", 100. * wins as f64 / played as f64)
    }
}
fn best(seconds: u64) -> String {
    if seconds == 0 {
        "—".into()
    } else {
        format!("{}:{:02}", seconds / 60, seconds % 60)
    }
}
pub fn overall_rate(records: &[Record; 4]) -> String {
    let sum = |f: fn(&Record) -> u64| records.iter().map(f).fold(0u64, u64::saturating_add);
    rate(sum(|r| r.wins), sum(|r| r.played))
}
fn results(records: [Record; 4]) -> gtk::Box {
    use gtk::Orientation::{Horizontal, Vertical};
    let body = gtk::Box::new(Vertical, 18);
    let metrics = gtk::Box::new(Horizontal, 12);
    metrics.set_homogeneous(true);
    let sum = |f: fn(&Record) -> u64| records.iter().map(f).fold(0u64, u64::saturating_add);
    let n = sum(|r| r.played);
    let w = sum(|r| r.wins);
    let fastest = records
        .iter()
        .map(|r| r.best)
        .filter(|&s| s > 0)
        .min()
        .unwrap_or(0);
    for (name, value) in [
        ("Games", n.to_string()),
        ("Wins", w.to_string()),
        ("Win rate", overall_rate(&records)),
        ("Fastest win", best(fastest)),
    ] {
        let card = gtk::Box::new(Vertical, 4);
        card.add_css_class("metric");
        card.append(&label(name, "muted"));
        card.append(&label(&value, "value"));
        metrics.append(&card)
    }
    body.append(&metrics);
    let grid = gtk::Grid::builder()
        .column_spacing(18)
        .row_spacing(16)
        .build();
    grid.add_css_class("results");
    for (i, name) in [
        "Mode",
        "Games",
        "Wins",
        "Win rate",
        "",
        "Best time",
        "Fewest moves",
        "Best score",
    ]
    .iter()
    .enumerate()
    {
        grid.attach(&label(name, "muted"), i as i32, 0, 1, 1)
    }
    for (i, r) in records.iter().enumerate() {
        let mode = format!(
            "{}   ·   Draw {}",
            if i < 2 { "Classic" } else { "Vegas" },
            if i % 2 == 0 { 1 } else { 3 }
        );
        let row = i as i32 + 1;
        let fewest = if r.wins > 0 {
            r.fewest.to_string()
        } else {
            "—".into()
        };
        for (col, value) in [
            (0, mode),
            (1, r.played.to_string()),
            (2, r.wins.to_string()),
            (3, rate(r.wins, r.played)),
            (5, best(r.best)),
            (6, fewest),
            (
                7,
                match r.peak_home {
                    None => "—".into(),
                    Some(n) if i < 2 => (u16::from(n) * 10).to_string(),
                    Some(n) => {
                        let score = i32::from(n) * 5 - 52;
                        format!("{}${}", if score < 0 { "−" } else { "" }, score.abs())
                    }
                },
            ),
        ] {
            grid.attach(&label(&value, "cell"), col, row, 1, 1);
        }
        let meter = gtk::ProgressBar::new();
        meter.set_hexpand(true);
        meter.set_valign(gtk::Align::Center);
        meter.set_fraction(r.wins as f64 / r.played.max(1) as f64);
        grid.attach(&meter, 4, row, 1, 1)
    }
    body.append(&grid);
    body
}
pub fn install(
    win: &gtk::ApplicationWindow,
    pages: &gtk::Stack,
    open: &gtk::Button,
    state: Rc<RefCell<Ui>>,
) {
    use gtk::Orientation::{Horizontal, Vertical};
    let page = gtk::Box::new(Vertical, 16);
    page.add_css_class("ledger");
    let header = gtk::Box::new(Horizontal, 12);
    let title = label("Statistics", "title");
    title.set_hexpand(true);
    header.append(&title);
    let back = button("Back to game");
    back.add_css_class("on");
    header.append(&back);
    page.append(&header);
    let content = gtk::Box::new(Vertical, 0);
    page.append(&content);
    let foot = gtk::Box::new(Horizontal, 12);
    let note = label(
        "Current deal excluded until it ends. Replayed and abandoned games count.",
        "muted",
    );
    note.set_hexpand(true);
    foot.append(&note);
    let reset = button("Reset statistics");
    reset.add_css_class("reset");
    foot.append(&reset);
    page.append(&foot);
    pages.add_named(&page, Some("stats"));
    let rebuild = {
        let st = state.clone();
        let reset = reset.downgrade();
        Rc::new(move || {
            let records = st.borrow().game.completed();
            if let Some(child) = content.first_child() {
                content.remove(&child)
            }
            content.append(&results(records));
            if let Some(b) = reset.upgrade() {
                b.set_sensitive(records.iter().any(|r| r.played != 0))
            }
        })
    };
    let weak = pages.downgrade();
    let weak_back = back.downgrade();
    let reload = rebuild.clone();
    open.connect_clicked(move |_| {
        reload();
        if let Some(p) = weak.upgrade() {
            p.set_visible_child_name("stats")
        }
        if let Some(b) = weak_back.upgrade() {
            b.grab_focus();
        }
    });
    let weak = pages.downgrade();
    back.connect_clicked(move |_| {
        if let Some(p) = weak.upgrade() {
            p.set_visible_child_name("game")
        }
    });
    let weak = win.downgrade();
    reset.connect_clicked(move |_|{
 let Some(w)=weak.upgrade() else{return};
 let d=gtk::MessageDialog::builder().transient_for(&w).modal(true).text("Reset all statistics?").secondary_text("This permanently clears records for all four modes. Your current cards and undo history will stay in place.").build();
 d.add_button("Cancel",gtk::ResponseType::Cancel);
 d.add_button("Reset statistics",gtk::ResponseType::Accept);
 d.set_default_response(gtk::ResponseType::Cancel);
 let st=state.clone();let reload=rebuild.clone();
 d.connect_response(move|dialog,r|{
 if r==gtk::ResponseType::Accept{
 let mut u=st.borrow_mut();u.game.reset_stats();u.persist();drop(u);reload();
 }
 dialog.close()
 });d.present()
 });
}
#[test]
fn summary_values() {
    assert_eq!(rate(0, 0), "—");
    assert_eq!(rate(1, 3), "33.3%");
    assert_eq!(best(98), "1:38")
}
