//! Project the shared tooling from a player's eye. Fixed rails and the
//! milled deck can be lit once; moving hardware always follows the rig.
use super::*;
use cairo::{Context, Format, ImageSurface};
use std::f64::consts::{PI, TAU};
pub const W: usize = 512;
pub const H: usize = 710;
type Pt = (f64, f64);
const ICE: u32 = 0x54f6e3;
const GOLD: u32 = 0xffb552;
const RED: u32 = 0xff624c;
const STEEL: u32 = 0xa8bbc3;
const DARK: u32 = 0x080e15;
const WHITE: u32 = 0xf6fbff;
fn rgb(k: u32) -> (f64, f64, f64) {
    let f = |n: u32| ((k >> n) & 255) as f64 / 255.;
    (f(16), f(8), f(0))
}
fn ink(c: &Context, k: u32) {
    let (r, g, b) = rgb(k);
    c.set_source_rgb(r, g, b);
}
fn tint(k: u32, s: f64) -> u32 {
    let f = |n: u32| ((((k >> n) & 255) as f64 * s).min(255.) as u32) << n;
    f(16) | f(8) | f(0)
}
fn ellipse(c: &Context, (x, y): Pt, r: f64, h: f64) {
    c.save().unwrap();
    c.translate(x, y);
    c.scale(r, h);
    c.arc(0., 0., 1., 0., TAU);
    c.restore().unwrap();
}
fn disc(c: &Context, p: Pt, r: f64, h: f64, k: u32) {
    ink(c, k);
    ellipse(c, p, r, h);
    c.fill().unwrap();
}
fn line(c: &Context, path: &[Pt], w: f64, k: u32) {
    c.new_path();
    ink(c, k);
    c.set_line_width(w);
    for &(x, y) in path {
        c.line_to(x, y);
    }
    c.stroke().unwrap();
}
fn poly(c: &Context, path: &[Pt], k: u32) {
    c.new_path();
    ink(c, k);
    for &(x, y) in path {
        c.line_to(x, y);
    }
    c.close_path();
    c.fill().unwrap();
}
fn glow(c: &Context, (x, y): Pt, r: f64, k: u32, strength: f64) {
    let (a, b, d) = rgb(k);
    let g = cairo::RadialGradient::new(x, y, 0., x, y, r);
    for (t, l) in [(0., 1.), (0.36, 0.4), (1., 0.)] {
        g.add_color_stop_rgba(t, a, b, d, l * strength);
    }
    c.set_source(&g).unwrap();
    c.arc(x, y, r, 0., TAU);
    c.fill().unwrap();
}
fn label(c: &Context, x: f64, y: f64, size: f64, s: &str, k: u32) {
    ink(c, k);
    c.select_font_face(
        "Monospace",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Bold,
    );
    c.set_font_size(size);
    c.move_to(x - c.text_extents(s).unwrap().x_advance() / 2., y);
    c.show_text(s).unwrap();
}
fn lamp(c: &Context, p: Pt, r: f64, k: u32, on: bool) {
    disc(c, p, r + 1.5, r * 0.73 + 1., 0x52616b);
    disc(c, p, r + 1., r * 0.73 + 0.6, DARK);
    if on {
        glow(c, p, 3.1 * r, k, 0.66);
    }
    disc(c, p, r * 0.84, r * 0.58, if on { k } else { tint(k, 0.24) });
    if on {
        disc(c, p, r * 0.49, r * 0.31, WHITE);
    }
}
fn finish(c: &Context, top: Pt, bottom: Pt, colors: &[(f64, u32)]) {
    let g = cairo::LinearGradient::new(top.0, top.1, bottom.0, bottom.1);
    for &(v, k) in colors {
        let (r, gc, b) = rgb(k);
        g.add_color_stop_rgb(v, r, gc, b);
    }
    c.set_source(&g).unwrap();
    c.fill().unwrap();
}
pub struct View {
    eye: Vector<f32>,
    ahead: Vector<f32>,
    right: Vector<f32>,
    up: Vector<f32>,
    center_y: f32,
    lens: f32,
    base: ImageSurface,
}
impl View {
    pub fn new(_g: &Rig, side: bool) -> Self {
        let eye = if side {
            vector![1570., 1610., 1830.]
        } else {
            vector![304., 935., 1280.]
        };
        let ahead = (vector![304., 0., if side { 560. } else { 680. }] - eye).normalize();
        let right = ahead.cross(&Vector::y()).normalize();
        let v = Self {
            eye,
            ahead,
            right,
            up: right.cross(&ahead),
            center_y: if side { 351. } else { 375. },
            lens: if side { 1020. } else { 706. },
            base: ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap(),
        };
        let c = Context::new(&v.base).unwrap();
        v.machine(&c);
        v
    }
    pub fn project(&self, v: Vector<f32>) -> Pt {
        let d = v - self.eye;
        let s = self.lens / d.dot(&self.ahead);
        (
            (256. + s * d.dot(&self.right)) as f64,
            (self.center_y - s * d.dot(&self.up)) as f64,
        )
    }
    fn at(&self, x: f32, z: f32, h: f32) -> Pt {
        self.project(vector![x, floor(x, z) + h, z])
    }
    fn radius(&self, x: f32, z: f32, r: f32) -> f64 {
        let v = vector![x, floor(x, z), z];
        self.project(v + self.right * r).0 - self.project(v).0
    }
    fn rail(&self, c: &Context, points: &[(f32, f32)], height: f32, width: f64, trim: u32) {
        let mut top = Vec::new();
        for edge in points.windows(2) {
            let [(x, z), (a, b)] = [edge[0], edge[1]];
            let steps = ((a - x).hypot(b - z) / 30.).ceil() as usize;
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                top.push((x + (a - x) * t, z + (b - z) * t));
            }
        }
        top.push(*points.last().unwrap());
        for (h, w, k) in [
            (0., width + 4., DARK),
            (4., width + 1., 0x354454),
            (height * 0.6, width, 0x101820),
            (height, width, trim),
            (height + 1., width * 0.58, 0x485666),
            (height + 2., width * 0.21, 0xe6f3ff),
        ] {
            let path = top
                .iter()
                .map(|&(x, z)| self.at(x, z, h))
                .collect::<Vec<_>>();
            line(c, &path, w, k);
        }
        if points.len() > 3 && points != OUTER {
            return;
        }
        for &(x, z) in points {
            let p = self.at(x, z, height + 2.);
            disc(c, p, width * 0.68, width * 0.51, 0x1a2731);
            disc(c, p, width * 0.43, width * 0.33, STEEL);
            disc(c, p, width * 0.2, width * 0.15, DARK);
        }
    }
    fn machine(&self, c: &Context) {
        ink(c, 0x080c11);
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        // Brushed cabinet surround. Its light troughs are outside the
        // steel wall and follow the same vanishing point.
        for w in (0..24).rev() {
            let mut path = OUTER.map(|(x, z)| self.at(x, z, 0.)).to_vec();
            path.push(path[0]);
            let col = match w {
                22 => 0x80929a,
                18 => 0x425260,
                10 => 0x090f15,
                _ => tint(0x26333d, 1. - (w % 7) as f64 * 0.1),
            };
            line(c, &path, 2. * (w as f64 + 1.), col);
        }
        for &(x, z) in &OUTER {
            let p = self.at(x, z, 0.);
            c.line_to(p.0, p.1);
        }
        c.close_path();
        finish(
            c,
            (250., 38.),
            (250., 694.),
            &[
                (0., 0x203440),
                (0.4, 0x0b1721),
                (0.62, 0x132733),
                (1., 0x0a111a),
            ],
        );
        let deck = |x, z| self.at(x, z, 0.);
        for side in 0..2 {
            let f = |x, z| deck(mirror(x, side), z);
            let outer = if side == 0 { 48. } else { 0. };
            let lip = [
                f(outer, START),
                f(GAP.0, START),
                f(GAP.0, 330.),
                f(outer, 330.),
            ];
            for (x, y) in lip {
                c.line_to(x, y);
            }
            c.close_path();
            finish(
                c,
                lip[0],
                lip[3],
                &[(0., STEEL), (0.09, 0x3b5066), (0.88, 0x101c29), (1., DARK)],
            );
        }
        for x in (12..560).step_by(14) {
            for z in (10..1100).step_by(14) {
                let p = self.at(x as f32, z as f32, 0.);
                disc(c, p, 0.58, 0.44, 0x354854);
            }
        }
        let ramp = vault_outline().map(|(x, z)| deck(x, z));
        for (x, y) in ramp {
            c.line_to(x, y);
        }
        c.close_path();
        finish(
            c,
            ramp[0],
            ramp[3],
            &[
                (0., 0x995520),
                (0.15, 0x442914),
                (0.5, 0x211b17),
                (0.88, 0x593515),
                (1., 0x98501c),
            ],
        );
        let cap = [
            deck(vault_edge(CREST), CREST),
            deck(WALL, 380.),
            deck(WALL, CREST),
        ];
        poly(c, &cap, 0x394553);
        for z in (450..FOOT as i32).step_by(10) {
            let z = z as f32;
            line(
                c,
                &[deck(vault_edge(z) + 6., z), deck(WALL - 6., z)],
                0.75,
                0x694327,
            );
        }
        for (side, rubber) in DEFLECTOR.into_iter().enumerate() {
            let f = |x, z| self.at(mirror(x, side), z, 0.);
            let k = if side == 0 { ICE } else { GOLD };
            if side == 0 {
                let mut lane = vec![f(0., GATE)];
                lane.extend(GUIDE.iter().map(|&(x, z)| f(x, z)));
                lane.extend([f(ENTRY.0, ENTRY.1), f(0., 680.)]);
                for (x, y) in lane {
                    c.line_to(x, y);
                }
                c.close_path();
                finish(
                    c,
                    f(0., 500.),
                    f(55., 500.),
                    &[
                        (0., 0x16716d),
                        (0.15, 0x0a3838),
                        (0.5, 0x0a2129),
                        (0.88, 0x0c4747),
                        (1., 0x0b3335),
                    ],
                );
                for x in [7., 41.] {
                    line(c, &[f(x, 270.), f(x, 302.), f(x, 535.)], 1., tint(k, 0.65));
                }
                for z in (298..578).step_by(16) {
                    line(c, &[f(9., z as f32), f(39., z as f32)], 0.7, tint(k, 0.31));
                }
                let p = f(38., 598.);
                label(c, p.0, p.1, 10., "UP", k);
            }
            let deflector = rubber.map(|(x, z)| f(x, z));
            poly(c, &deflector, 0x243640);
            let ring = SLING.map(|(x, z)| f(x, z));
            poly(c, &ring, 0x143545);
            for j in 0..3 {
                let y = 824. + j as f32 * 24.;
                line(
                    c,
                    &[
                        f(277., y),
                        f(222. - j as f32 * 13., y - 24.),
                        f(184. - j as f32 * 15., y - 22.),
                    ],
                    1.,
                    0x35505c,
                );
            }
        }
        let wedge = WEDGE.map(|(x, z)| self.at(x, z, 16.));
        for (x, y) in wedge {
            c.line_to(x, y);
        }
        c.close_path();
        finish(
            c,
            wedge[0],
            wedge[2],
            &[(0., 0x334150), (0.48, WHITE), (1., 0x40556a)],
        );
        for side in 0..2 {
            let f = |x, z| self.at(mirror(x, side), z, 0.);
            for j in 0..16 {
                let z = 820. + j as f32 * 9.;
                let v = (z - 820.) / 145.;
                let x = 18. + v.powi(3) * 30.;
                line(c, &[f(x - 10., z), f(x + 10., z)], 1., 0x213241);
            }
        }
        for (i, &(x, z)) in JETS.iter().enumerate() {
            let p = self.at(x, z, 0.);
            let r = self.radius(x, z, jet_radius(i) + 5.);
            disc(c, p, r, r * 0.71, 0x476373);
            disc(c, p, r - 1., r * 0.71 - 1., 0x111d2a);
        }
        for j in (0..4).rev() {
            let r = 21. + j as f64 * 2.5;
            disc(
                c,
                self.at(LOCK.0, LOCK.1, 0.),
                r,
                r * 0.75,
                if j % 2 == 0 { DARK } else { 0x375160 },
            );
        }
        rails(|path, kind| {
            self.rail(
                c,
                path,
                if kind == Part::Wall { 19. } else { 16. },
                if path == OUTER { 9. } else { 4.4 },
                if matches!(kind, Part::Sling(_)) {
                    GOLD
                } else {
                    STEEL
                },
            )
        });
        for side in 0..2 {
            let path = SLING.map(|(x, z)| self.at(mirror(x, side), z, 19.));
            for h in (0..14).rev() {
                let rim = path.map(|(x, y)| (x, y + h as f64 * 0.55));
                line(c, &rim, 14., if h == 6 { STEEL } else { DARK });
            }
            for (x, y) in path {
                c.line_to(x, y);
            }
            c.close_path();
            finish(
                c,
                path[0],
                path[2],
                &[(0., 0x2a1b10), (0.65, 0x866038), (1., 0x161c24)],
            );
            line(c, &path, 10., 0x874012);
            line(c, &path, 6., GOLD);
            line(c, &path, 2., 0xfff1b9);
            for &(x, y) in &path[..3] {
                disc(c, (x, y), 4.5, 3.5, 0x0b1015);
                disc(c, (x, y), 3., 2.2, STEEL);
                disc(c, (x - 0.6, y - 0.8), 1.8, 1.1, WHITE);
            }
        }
        line(c, &[deck(0., APRON), deck(608., APRON)], 3., STEEL);
        let (a, b) = self.at(280., 1112., 0.);
        label(c, a, b, 10., "O U T P O S T", STEEL);
    }
    fn jet(&self, c: &Context, i: usize, g: &Rig) {
        let (x, z) = JETS[i];
        let r = self.radius(x, z, jet_radius(i));
        let (a, b) = self.at(x, z, 0.);
        let t = g.rules.flash[i] as f64 / if z < START { 78. } else { 42. };
        let top = self.at(x, z, 29. - (t * PI).sin() as f32 * 4.);
        let k = if i < 5 || i == 7 { ICE } else { GOLD };
        disc(c, (a + 2., b + 3.), r * 1.24, r * 0.87, 0x060b10);
        for (h, sz, col) in [
            (3., 1.12, STEEL),
            (5., 1.08, DARK),
            (9., 0.85, tint(k, 0.72)),
            (15., 0.8, k),
            (20., 0.84, DARK),
            (23., 1.03, 0x415269),
        ] {
            disc(c, self.at(x, z, h), r * sz, r * sz * 0.67, col);
        }
        ellipse(c, top, r * 1.09, r * 0.76);
        finish(
            c,
            (top.0 - r, top.1 - r * 0.4),
            (top.0 + r, top.1 + r * 0.3),
            &[
                (0., 0x293847),
                (0.24, WHITE),
                (0.4, 0x647785),
                (0.61, 0x273644),
                (0.89, STEEL),
                (1., WHITE),
            ],
        );
        disc(c, top, r * 0.91, r * 0.61, DARK);
        disc(c, top, r * 0.78, r * 0.52, tint(k, 0.65 + t));
        disc(c, top, r * 0.65, r * 0.44, 0x1e303d);
        lamp(c, top, r * 0.44, k, true);
        if t > 0. {
            glow(c, top, r * 3.7, k, t);
            disc(c, top, r * t * 0.85, r * t * 0.62, WHITE);
        }
    }
    fn ball(&self, c: &Context, v: Vector<f32>) {
        let (x, y) = self.project(v);
        let r = self.project(v + self.right * RADIUS).0 - x;
        let shadow = self.at(v.x, v.z, 1.);
        disc(
            c,
            (shadow.0 + 1., shadow.1 + 2.),
            r * 1.12,
            r * 0.74,
            0x020506,
        );
        let g = cairo::RadialGradient::new(x - r * 0.28, y - r * 0.52, 0., x, y, r);
        for (pos, k) in [
            (0., WHITE),
            (0.23, WHITE),
            (0.55, 0xa1c7d9),
            (0.6, 0x263644),
            (0.75, 0x080b12),
            (0.92, 0x99aeba),
            (1., WHITE),
        ] {
            let (a, b, d) = rgb(k);
            g.add_color_stop_rgb(pos, a, b, d);
        }
        c.set_source(&g).unwrap();
        ellipse(c, (x, y), r, r);
        c.fill().unwrap();
    }
    pub fn draw(&self, c: &Context, g: &Rig, paused: bool, audio: bool) {
        c.set_source_surface(&self.base, 0., 0.).unwrap();
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let r = &g.rules;
        let t = g.ticks;
        let multi = g.balls.len() > 1 || r.queued > 0;
        for side in 0..2 {
            let k = if side == 0 { ICE } else { GOLD };
            let edge = if side == 0 { -22. } else { 630. };
            for j in 0..15 {
                let z = 167. + j as f32 * 58.;
                let u = self.at(edge, z, 0.);
                let v = self.at(edge, z + 38., 0.);
                let hot = r.party > 0 && (j + t / 10) % 5 < 3
                    || r.route_lamps[side] > 0 && (t / 6 + j) % 6 < 2;
                line(c, &[u, v], 3., if hot { k } else { tint(k, 0.28) });
                if hot {
                    glow(c, u, 19., k, 0.5);
                }
            }
        }
        for (i, &(x, z)) in BRICKS.iter().enumerate() {
            let p = |dx, h| self.at(x + dx, z, h);
            line(c, &[p(-18., 0.), p(18., 0.)], 4., DARK);
            if r.bricks & (1 << i) == 0 {
                let k = if i < 4 { GOLD } else { ICE };
                let face = [
                    p(-18., 1.),
                    p(-18., 27.),
                    p(18., 27.),
                    p(18., 1.),
                    p(-18., 1.),
                ];
                poly(c, &face, tint(k, 0.4));
                line(c, &face, 1.6, k);
                line(c, &[p(-16., 24.), p(16., 24.)], 2., WHITE);
                lamp(c, p(0., 12.), 3., k, true);
            }
        }
        for (i, (x, z)) in ROLLOVERS.into_iter().enumerate() {
            let p = self.at(x, z, 1.);
            disc(c, p, 8., 6., ICE);
            disc(c, p, 7., 5., DARK);
            lamp(c, p, 4., ICE, true);
            if r.rollover[i] > 0 {
                glow(c, p, 24., ICE, 0.85);
            }
        }
        let eye = self.at(EYE.0, EYE.1, 21.);
        for (size, col) in [
            (12., STEEL),
            (10., DARK),
            (8., GOLD),
            (6., DARK),
            (4., WHITE),
        ] {
            disc(c, eye, size, size, col);
        }
        if r.eye > 0 {
            glow(c, eye, 40., GOLD, r.eye as f64 / 108.);
        }
        let a = (r.gate as f32 / 40.) * 1.3;
        line(
            c,
            &[
                self.at(607., GATE, 16.),
                self.at(607. - 46. * a.cos(), GATE - 46. * a.sin(), 16.),
            ],
            3.,
            GOLD,
        );
        lamp(c, self.at(607., GATE, 16.), 5., GOLD, true);
        rails(|path, kind| {
            if kind != Part::Active && path != OUTER {
                return;
            }
            for edge in path.windows(2) {
                let [(x, z), (u, v)] = [edge[0], edge[1]];
                if path == OUTER && (z.max(v) > 140. || (x - u).abs() > 200.) {
                    continue;
                }
                let count = ((x - u).hypot(z - v) / 36.).ceil() as usize;
                for j in 0..count {
                    let pt = |offset| {
                        let f = (j as f32 + offset) / count as f32;
                        self.at(x + (u - x) * f, z + (v - z) * f, 19.)
                    };
                    let hot = r.rails[usize::from(x > 280.)] > 0;
                    line(c, &[pt(0.16), pt(0.84)], 3., if hot { WHITE } else { ICE });
                    if hot {
                        glow(c, pt(0.5), 15., ICE, 0.45);
                    }
                }
            }
        });
        for side in 0..2 {
            let k = if side == 0 { ICE } else { GOLD };
            let p = |x, z| self.at(mirror(x, side), z, 1.);
            if side == 0 {
                for j in 0..8 {
                    let z = 508. - j as f32 * 34.;
                    let on = r.route_lamps[side] > 0
                        || multi
                        || r.rescue_lit()
                        || r.breach() && r.prize() == 0
                        || r.combo > 0 && r.last_route != side;
                    let bright = (t / 14) % 8 == j;
                    line(
                        c,
                        &[p(14., z + 6.), p(24., z - 5.), p(34., z + 6.)],
                        if bright { 3. } else { 2. },
                        if bright || on { k } else { tint(k, 0.43) },
                    );
                }
            }
            // The inserts sit on the approach from the opposite bat.
            let lit = multi
                || r.route_lamps[side] > 0
                || (r.combo > 0 && r.last_route != side)
                || if side == 0 {
                    r.rescue_lit() || r.breach() && r.prize() == 0
                } else {
                    r.prize() > 0
                };
            for j in 0..3 {
                let d = j as f32;
                let (x, z) = if side == 0 {
                    (80. + d * 26., 618. + d * 20.)
                } else {
                    (89. + d * 13., 584. + d * 24.)
                };
                let peak = p(x - 6., z - 8.);
                let hot = lit && (t / 18 + j).is_multiple_of(3);
                if hot {
                    glow(c, peak, 18., k, 0.52);
                }
                let arrow = [p(x - 11., z + 4.), peak, p(x + 9., z - 6.)];
                line(c, &arrow, 6., DARK);
                line(
                    c,
                    &arrow,
                    3.,
                    if hot {
                        WHITE
                    } else if lit {
                        k
                    } else {
                        tint(k, 0.60)
                    },
                );
            }
            if !r.kick_spent[side] || r.kick_flash[side] > 0 {
                let lift = r.kick_flash[side] as f32 * 0.35;
                line(c, &[p(11., 878. - lift), p(35., 878. - lift)], 5., k);
                lamp(c, p(23., 857. - lift), 5., k, true);
                if lift > 0. {
                    glow(c, p(23., 848. - lift), 41., k, 0.85);
                }
            }
            lamp(c, p(69., 874.), 6., ICE, r.returns[side] > 0);
            for i in 0..6 {
                let a = p(19., 230. + i as f32 * 92.);
                if r.party > 0 && (t / 13 + i).is_multiple_of(3) {
                    glow(c, a, 42., k, 0.72);
                    disc(c, a, 3., 2., WHITE);
                }
            }
            let a = self.at(mirror(134., side), 882., 20.);
            disc(c, a, 14., 10., DARK);
            disc(c, a, 12., 8., GOLD);
            lamp(c, a, 9., GOLD, true);
            if r.slings[side] > 0 {
                glow(c, a, 47., GOLD, r.slings[side] as f64 / 48.);
            }
        }
        for i in 0..JETS.len() {
            self.jet(c, i, g);
        }
        for (i, (x, z)) in BANK.into_iter().enumerate() {
            let face = |d: f32, h| self.at(x + d * 0.755, z + d * 0.656, h);
            line(c, &[face(-14., 0.), face(14., 0.)], 4., DARK);
            if r.bank & (1 << i) == 0 {
                if matches!(r.mission, Mission::Rescue | Mission::FinishRescue)
                    && r.rescue_hits & (1 << i) == 0
                    && !r.rescue_lit()
                {
                    glow(c, face(0., 12.), 25., GOLD, 0.65);
                }
                let shape = [
                    face(-13., 0.),
                    face(-13., 29.),
                    face(13., 29.),
                    face(13., 0.),
                    face(-13., 0.),
                ];
                poly(c, &shape, 0x794322);
                line(c, &shape, 1.8, GOLD);
                lamp(c, face(0., 15.), 3., GOLD, true);
            }
        }
        for (i, (x, z)) in SPINNERS.into_iter().enumerate() {
            let rotor = r.rotors[i];
            let a = rotor.phase * std::f32::consts::TAU;
            let k = [ICE, WHITE, GOLD, ICE, GOLD][i];
            let w = spinner_width(i);
            let end = |dx, h| self.at(x + dx, z, h);
            if rotor.rate.abs() > 0. {
                glow(c, end(0., 15.), 36., k, 0.75);
            }
            for dx in [-w, w] {
                line(c, &[end(dx, 0.), end(dx, 19.)], 4., STEEL);
                disc(c, end(dx, 19.), 3., 2., k);
            }
            line(c, &[end(-w, 18.), end(w, 18.)], 2., WHITE);
            let edge = |dx: f32, dy: f32| self.at(x + dx, z + dy * a.sin(), 18. + dy * a.cos());
            for j in 0..8 {
                let d = j as f32 * w / 4. - w;
                for row in 0..2 {
                    let h = (row as f32 - 1.) * 10.;
                    poly(
                        c,
                        &[
                            edge(d, h),
                            edge(d + w / 4., h),
                            edge(d + w / 4., h + 10.),
                            edge(d, h + 10.),
                        ],
                        if (j + row) % 2 == 0 { k } else { DARK },
                    );
                }
            }
        }
        let vault = self.at(VAULT.0, VAULT.1, 1.);
        disc(c, vault, 18., 12., 0x536374);
        disc(c, vault, 16., 10., DARK);
        if r.prize() > 0 || multi || r.route_lamps[1] > 0 || r.combo > 0 && r.last_route == 0 {
            glow(c, vault, 36., GOLD, 0.86);
        }
        label(c, vault.0, vault.1 + 3., 9., "VAULT", GOLD);

        let charged = r.charge >= 6 || multi || r.mission == Mission::Super;
        let p = self.at(LOCK.0, LOCK.1, 0.);
        if charged {
            glow(c, p, 41., GOLD, 0.45 + 0.24 * (t as f64 / 12.).sin());
        }
        for i in 0..12 {
            let a = i as f64 * TAU / 12.;
            lamp(
                c,
                (p.0 + 17. * a.cos(), p.1 + 13. * a.sin()),
                2.8,
                if multi { GOLD } else { ICE },
                charged || i < r.charge * 2,
            );
        }
        label(
            c,
            p.0,
            p.1 + 3.,
            9.,
            if r.mission == Mission::Super {
                "SUPER"
            } else if multi {
                "POT"
            } else {
                "LOCK"
            },
            if charged { WHITE } else { STEEL },
        );
        for j in 0..6 {
            lamp(
                c,
                self.at(
                    205. + j as f32 * 30.,
                    785. + (j as f32 - 2.5).abs() * 6.,
                    1.,
                ),
                6.,
                ICE,
                r.charge > j,
            );
        }
        let (x, y) = self.at(280., 744., 1.);
        label(
            c,
            x,
            y,
            13.,
            if r.mission == Mission::Super {
                "SUPER 500K"
            } else if multi {
                "JACKPOT"
            } else if charged {
                "SHOOT LOCK"
            } else {
                "CHARGE"
            },
            if charged { GOLD } else { STEEL },
        );
        let (u, v) = self.at(280., 705., 0.);
        let (a, b) = self.at(280., 641., 1.);
        let select = g.ready() && matches!(r.mission, Mission::Breach | Mission::Rescue);
        let (mission, hint) = match r.mission {
            Mission::Super => ("SUPER JACKPOT".into(), "CENTER LOCK  500K"),
            Mission::Breach | Mission::FinishBreach if r.prize() > 0 => (
                format!("BREACH  ·  {}K", r.prize() * r.multiplier() / 1000),
                "SHOOT RIGHT VAULT",
            ),
            Mission::Breach | Mission::FinishBreach => (
                format!("BREACH  ·  {}/3", r.bricks.count_ones()),
                "BREAK UPPER BLOCKS",
            ),
            _ if r.rescue_lit() => (
                "RESCUE  ·  RAMP LIT".into(),
                if r.extra_earned {
                    "LEFT RAMP  100K"
                } else {
                    "LEFT RAMP  EXTRA BALL"
                },
            ),
            _ => (
                format!("RESCUE  ·  {}/2", r.rescue_hits.count_ones()),
                "HIT LEFT DROPS",
            ),
        };
        label(c, a, b, 13., &mission, GOLD);
        let (a, b) = self.at(280., 672., 1.);
        label(c, a, b, 11., hint, WHITE);
        let (a, b) = self.at(280., 839., 1.);
        if select {
            label(c, a, b, 12., "< BREACH    RESCUE >", ICE);
            label(c, a, b + 16., 10., "FLIP TO CHOOSE", WHITE);
        } else {
            for (x, name, done) in [
                (
                    213.,
                    "BREACH",
                    matches!(r.mission, Mission::FinishRescue | Mission::Super),
                ),
                (
                    347.,
                    "RESCUE",
                    matches!(r.mission, Mission::FinishBreach | Mission::Super),
                ),
            ] {
                let (a, b) = self.at(x, 839., 1.);
                label(c, a, b, 11., name, if done { ICE } else { STEEL });
                lamp(c, (a - 32., b - 4.), 4., ICE, done);
            }
        }
        let progress = if r.rush > 0 {
            format!("RUSH  {}s", r.rush.div_ceil(240))
        } else {
            format!("SPIN  {}/8", r.turns % 8)
        };
        label(c, u, v, 11., &progress, GOLD);
        if r.shield > 0 {
            lamp(c, self.at(280., 1055., 25.), 10., RED, true);
        }
        let power = g.pull.unwrap_or(0.);
        for j in 0..10 {
            lamp(
                c,
                self.at(SHOOTER, 934. - j as f32 * 42., 0.),
                4.,
                GOLD,
                power * 10. > j as f32,
            );
        }
        let spring = |z| self.at(SHOOTER, z, 10.);
        line(
            c,
            &[spring(996. + power * 61.), spring(1110.)],
            9.,
            0x4a535c,
        );
        for i in 0..13 {
            let z = 996. + power * 61. + i as f32 * (110. - power * 61.) / 13.;
            line(
                c,
                &[self.at(574., z + 3., 14.), self.at(594., z - 3., 14.)],
                2.,
                STEEL,
            );
        }
        line(
            c,
            &[
                self.at(570., 996. + power * 61., 14.),
                self.at(598., 996. + power * 61., 14.),
            ],
            6.,
            GOLD,
        );
        for (i, &id) in g.bats.iter().enumerate() {
            let pose = g.bodies[id].position();
            let end = |k: f32, h: f32| {
                self.project(
                    (pose
                        * point![
                            if CONTROLS[i] == 0 { k } else { -k } * length(i) * 0.5,
                            h,
                            0.
                        ])
                    .coords,
                )
            };
            let width = 2. * self.radius(pose.translation.x, pose.translation.z, 8.5);
            for (h, w, col) in [
                (-11., width + 4., 0x05090d),
                (-5., width + 1., 0x506575),
                (0., width, 0xbe5532),
                (4., width, 0xff8050),
                (8., width - 2., 0xffecc2),
                (10., width * 0.4, WHITE),
            ] {
                line(c, &[end(-1., h), end(1., h)], w, col);
            }
            disc(c, end(-1., 9.), width * 0.36, width * 0.29, 0x414857);
            disc(c, end(-1., 10.), width * 0.23, width * 0.19, STEEL);
        }
        for b in &g.balls {
            let body = &g.bodies[b.id];
            let p = *body.translation();
            if b.state == Hold::Free && body.linvel().norm() > 830. {
                let end = self.project(p);
                let from = self.project(p - body.linvel() * 0.013);
                c.set_source_rgba(0.72, 0.92, 1., 0.24);
                c.set_line_width(5.);
                c.move_to(from.0, from.1);
                c.line_to(end.0, end.1);
                c.stroke().unwrap();
            }
            if let Hold::Locked(n) | Hold::Vault(n) = b.state {
                glow(
                    c,
                    self.project(p),
                    20. + (n as f64 * 0.12).sin() * 7.,
                    ICE,
                    0.86,
                );
            }
            self.ball(c, p);
        }
        if r.extra {
            let (x, y) = self.at(280., 1090., 0.);
            label(c, x, y, 11., "EXTRA BALL BANKED", GOLD);
        } else if r.launch_save > 0 && !g.ready() && !multi {
            let (x, y) = self.at(280., 1090., 0.);
            label(
                c,
                x,
                y,
                10.,
                &format!("SAVE {}", r.launch_save.div_ceil(240)),
                ICE,
            );
        }
        ink(c, DARK);
        c.rectangle(0., 0., W as f64, 36.);
        c.fill().unwrap();
        line(c, &[(0., 36.), (W as f64, 36.)], 1., 0x394755);
        label(c, 76., 25., 22., &format!("{:08}", r.score), WHITE);
        label(c, 180., 23., 13., &format!("BALL {}/3", g.turn), STEEL);
        label(c, 249., 24., 17., &format!("{}×", r.multiplier()), GOLD);
        let status = if paused {
            "PAUSED".into()
        } else if g.over() {
            "R  NEW GAME".into()
        } else if g.pull.is_some() {
            format!("LAUNCH  {:3}%", (power * 100.) as u32)
        } else if g.ready() {
            if r.saved && r.message == "SHOOT AGAIN" {
                "SAVED · SPACE".into()
            } else if r.message == "EXTRA BALL" {
                "EXTRA · SPACE".into()
            } else {
                "HOLD SPACE".into()
            }
        } else if r.notice > 100 {
            r.message.to_string()
        } else if r.mission == Mission::Super {
            "SHOOT LOCK  500K".into()
        } else if r.rescue_lit() || r.prize() > 0 {
            hint.into()
        } else if multi {
            "RAMP · LOCK · VAULT".into()
        } else if r.combo > 0 {
            format!(
                "{} COMBO  {}s",
                if r.last_route == 0 { "VAULT" } else { "RAMP" },
                r.combo.div_ceil(240)
            )
        } else if r.breach() && !g.positions().any(|p| p.z < START) {
            "RIGHT FLIP > RAMP".into()
        } else {
            hint.into()
        };
        label(c, 389., 23., 14., &status, ICE);
        if !audio {
            disc(c, (505., 18.), 3., 3., RED);
        }
    }
}
#[test]
fn render_table() {
    let g = Rig::default();
    let v = View::new(&g, false);
    let img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
    v.draw(&Context::new(&img).unwrap(), &g, false, true);
    if let Ok(path) = std::env::var("OUTPOST_FRAME") {
        img.write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
    for (x, z) in OUTER {
        let (px, py) = v.at(x, z, 0.);
        assert!((0.0..W as f64).contains(&px) && (36.0..H as f64).contains(&py));
    }
    assert!(v.radius(200., 950., RADIUS) > 1.35 * v.radius(200., 90., RADIUS));
}
