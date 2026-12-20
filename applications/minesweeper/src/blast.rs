//! One frame-clock driven loss effect. Shatter a snapshot so the real buttons
//! keep their focus, layout and final revealed state throughout the blast.
use gtk::{
    cairo::{Context, Format, ImageSurface, RadialGradient},
    glib,
    prelude::*,
};
use outpost_minesweeper::model::Game;
use std::{f64::consts::TAU, time::Instant};

const WAVE: f64 = 0.58;
const END: f64 = 1.85;

pub fn cancel(field: &gtk::Overlay) {
    if let Some(layer) = field.last_child().and_downcast::<gtk::DrawingArea>() {
        field.remove_overlay(&layer);
    }
}

pub fn play(field: &gtk::Overlay, grid: &gtk::Grid, game: &Game, x: usize, y: usize) {
    if !grid.settings().is_gtk_enable_animations() {
        return;
    }
    let (w, h) = (field.width(), field.height());
    let snapshot = gtk::Snapshot::new();
    gtk::WidgetPaintable::new(Some(grid)).snapshot(&snapshot, w.into(), h.into());
    let Some(node) = snapshot.to_node() else {
        return;
    };
    let Ok(image) = ImageSurface::create(Format::Rgb24, w, h) else {
        return;
    };
    let Ok(ctx) = Context::new(&image) else {
        return;
    };
    node.draw(&ctx);
    drop(ctx);

    let preset = game.preset();
    // A bad chord detonates the first unflagged adjacent mine in row order.
    let hit = y * preset.width + x;
    let origin = if game.cells()[hit].mine {
        hit
    } else {
        game.cells()
            .iter()
            .enumerate()
            .position(|(i, c)| {
                c.mine
                    && !c.flagged
                    && (i % preset.width).abs_diff(x) <= 1
                    && (i / preset.width).abs_diff(y) <= 1
            })
            .unwrap_or(hit)
    };
    let tiles = tiles(
        preset.width,
        preset.height,
        origin,
        w.into(),
        h.into(),
        |i| game.cells()[i].mine,
    );
    let layer = gtk::DrawingArea::new();
    layer.set_can_target(false);
    let start = Instant::now();
    layer.set_draw_func(move |_, c, _, _| paint(c, &image, &tiles, start.elapsed().as_secs_f64()));
    field.add_overlay(&layer);
    field.set_clip_overlay(&layer, true);
    let field = field.downgrade();
    layer.add_tick_callback(move |layer, _| {
        if start.elapsed().as_secs_f64() >= END {
            if let Some(field) = field.upgrade() {
                field.remove_overlay(layer);
            }
            return glib::ControlFlow::Break;
        }
        layer.queue_draw();
        glib::ControlFlow::Continue
    });
}

struct Tile {
    x: f64,
    y: f64,
    size: f64,
    delay: f64,
    angle: f64,
    mine: bool,
    seed: f64,
}

fn tiles(
    cols: usize,
    rows: usize,
    hit: usize,
    w: f64,
    h: f64,
    mine: impl Fn(usize) -> bool,
) -> Vec<Tile> {
    let (dx, dy) = (w / cols as f64, h / rows as f64);
    let (ox, oy) = (hit % cols, hit / cols);
    let radius = (ox.max(cols - 1 - ox) as f64 * dx).hypot(oy.max(rows - 1 - oy) as f64 * dy);
    (0..cols * rows)
        .map(|i| {
            let (x, y) = ((i % cols) as f64, (i / cols) as f64);
            let (u, v) = ((x - ox as f64) * dx, (y - oy as f64) * dy);
            Tile {
                x: (x + 0.5) * dx,
                y: (y + 0.5) * dy,
                size: dx.max(dy),
                delay: WAVE * u.hypot(v) / radius,
                angle: v.atan2(u),
                mine: mine(i),
                seed: (i as f64 + 1.) * 2.399963,
            }
        })
        .collect()
}

fn paint(c: &Context, image: &ImageSurface, tiles: &[Tile], t: f64) {
    let fade = ((END - t) / 0.55).clamp(0., 1.);
    if fade == 0. {
        return;
    }
    c.set_source_rgba(0.055, 0.071, 0.08, fade);
    c.paint().unwrap();
    let shake = 9. * (1. - t / 0.95).max(0.).powi(2);
    c.translate(shake * (t * 97.).sin(), shake * (t * 131.).sin());
    for tile in tiles {
        let age = (t - tile.delay).max(0.);
        if age >= 0.8 {
            continue;
        }
        let s = tile.size;
        let a = tile.angle + 0.42 * tile.seed.sin();
        let distance = s * age * (4. + tile.seed.cos());
        c.save().unwrap();
        c.translate(
            tile.x + distance * a.cos(),
            tile.y + distance * a.sin() + s * age * (13. * age - 6.),
        );
        c.rotate(age * tile.seed.sin() * 6.);
        let scale = (1. + age * 2.) * (1. - age / 0.8);
        c.scale(scale, scale);
        c.rectangle(-s / 2., -s / 2., s, s);
        c.clip();
        c.set_source_surface(image, -tile.x, -tile.y).unwrap();
        c.paint().unwrap();
        if age > 0. && age < 0.38 {
            let heat = 1. - age / 0.38;
            c.rectangle(-s / 2. + 1., -s / 2. + 1., s - 2., s - 2.);
            c.set_source_rgba(1., 0.32, 0.025, 0.62 * heat);
            c.fill_preserve().unwrap();
            c.set_source_rgba(1., 0.82, 0.38, heat * heat);
            c.set_line_width(1.5);
            c.stroke().unwrap();
        }
        c.restore().unwrap();
    }
    c.set_line_cap(gtk::cairo::LineCap::Round);
    for tile in tiles.iter().filter(|tile| tile.mine) {
        let age = t - tile.delay;
        if !(0.0..1.25).contains(&age) {
            continue;
        }
        let s = tile.size;
        let power = if tile.delay == 0. { 1.65 } else { 1. };
        c.save().unwrap();
        c.translate(tile.x, tile.y);
        if age < 0.45 {
            let glow = 1. - age / 0.45;
            let r = s * power * (0.4 + age * 6.);
            let fire = RadialGradient::new(0., 0., 0., 0., 0., r * 1.5);
            fire.add_color_stop_rgba(0., 1., 1., 0.88, glow);
            fire.add_color_stop_rgba(0.32, 1., 0.57, 0.04, glow);
            fire.add_color_stop_rgba(1., 1., 0.12, 0., 0.);
            c.set_source(&fire).unwrap();
            c.rectangle(-2. * r, -2. * r, 4. * r, 4. * r);
            c.fill().unwrap();
            c.arc(0., 0., r, 0., TAU);
            c.set_line_width(3. * glow);
            c.set_source_rgba(1., 0.89, 0.54, glow);
            c.stroke().unwrap();
        }
        for i in 0..if power > 1. { 40 } else { 12 } {
            let a = tile.seed + i as f64 * 2.399963;
            let life = 0.9 + 0.34 * (a * 7.).sin();
            if age >= life {
                continue;
            }
            let speed = s * power * (4.5 + 2.5 * (a * 3.).cos());
            let (vx, vy) = (speed * a.cos(), speed * a.sin() - s * 2.);
            let (x, y) = (vx * age, vy * age + 6. * s * age * age);
            let alpha = (1. - age / life).sqrt() * fade;
            c.set_line_width(1.6 * alpha);
            c.set_source_rgba(1., 0.48, 0.05, alpha);
            c.move_to(x - vx * 0.046, y - (vy + 12. * s * age) * 0.046);
            c.line_to(x, y);
            c.stroke().unwrap();
            let r = alpha * (2.8 + 2.3 * (a + age * 25.).sin());
            c.set_source_rgba(1., 0.97, 0.76, alpha);
            c.set_line_width(1.4);
            c.move_to(x - r, y);
            c.line_to(x + r, y);
            c.move_to(x, y - r);
            c.line_to(x, y + r);
            c.stroke().unwrap();
        }
        c.restore().unwrap();
    }
}

#[test]
fn wave_starts_at_hit_and_reaches_every_tile_before_fading() {
    for p in outpost_minesweeper::model::PRESETS {
        let hit = p.width + 2;
        let field = tiles(p.width, p.height, hit, 360., 300., |i| i == hit);
        assert_eq!(field.len(), p.width * p.height);
        assert_eq!(field[hit].delay, 0.);
        assert!(
            field
                .iter()
                .all(|t| t.mine || (t.delay > 0. && t.delay <= WAVE + 1e-9))
        );
        let image = ImageSurface::create(Format::Rgb24, 360, 300).unwrap();
        for time in [0.1, 0.55, 1.0, END] {
            let mut frame = ImageSurface::create(Format::ARgb32, 360, 300).unwrap();
            paint(&Context::new(&frame).unwrap(), &image, &field, time);
            assert_eq!(frame.data().unwrap().iter().any(|&b| b != 0), time < END);
        }
    }
}
