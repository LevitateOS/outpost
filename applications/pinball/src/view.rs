//! Project the shared tooling from a player's eye. Fixed rails and the
//! milled deck can be lit once; moving hardware always follows the rig.
use super::*;
use cairo::{Context, Format, ImageSurface};
use std::f64::consts::{PI, TAU};
pub const W: usize = 560;
pub const H: usize = 680;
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
            center_y: if side { 351. } else { 383. },
            lens: if side { 820. } else { 789. },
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
            (W as f32 * 0.5 + s * d.dot(&self.right)) as f64,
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
        for &(x, z) in points.iter().step_by(if points == OUTER { 5 } else { 1 }) {
            let p = self.at(x, z, height + 2.);
            disc(c, p, width * 0.68, width * 0.51, 0x1a2731);
            disc(c, p, width * 0.43, width * 0.33, STEEL);
            disc(c, p, width * 0.2, width * 0.15, DARK);
        }
    }
    fn jet(&self, c: &Context, i: usize, g: &Rig) {
        let (x, z) = JETS[i];
        let r = self.radius(x, z, jet_radius(i));
        let (a, b) = self.at(x, z, 0.);
        let t = g.rules.flash[i] as f64 / 42.;
        let top = self.at(x, z, 29. - (t * PI).sin() as f32 * 4.);
        let k = if i < 2 {
            0xff7341
        } else if i < 5 {
            ICE
        } else {
            GOLD
        };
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
        if i < 2 {
            for n in 0..12 {
                let a = n as f64 * TAU / 12.;
                let point = |d: f64| (top.0 + r * d * a.cos(), top.1 + r * d * a.sin() * 0.67);
                line(
                    c,
                    &[point(0.6), point(0.86)],
                    3.,
                    if n % 3 == 0 { WHITE } else { GOLD },
                );
            }
            disc(c, top, r * 0.52, r * 0.35, 0x773016);
        }
        if i == UPKICK {
            for offset in [-0.12, 0.17] {
                let (u, v) = (top.0, top.1 + offset * r);
                line(
                    c,
                    &[
                        (u - 0.35 * r, v + 0.11 * r),
                        (u, v - 0.12 * r),
                        (u + 0.35 * r, v + 0.11 * r),
                    ],
                    r * 0.12,
                    if t > 0. { WHITE } else { GOLD },
                );
            }
        } else {
            lamp(c, top, r * 0.44, k, true);
        }
        if t > 0. {
            glow(c, top, r * 3.7, k, t);
            disc(c, top, r * t * 0.85, r * t * 0.62, WHITE);
        }
    }
    fn ball(&self, c: &Context, v: Vector<f32>, scale: f32) {
        let (x, y) = self.project(v);
        let r = self.project(v + self.right * RADIUS * scale).0 - x;
        let shadow = self.project(v - Vector::y() * (RADIUS - 1.));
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
    fn turbine(&self, c: &Context, r: &Rules) {
        let (x, z) = TURBINE;
        let charged = r.lanes == 3;
        let k = if charged { GOLD } else { ICE };
        let point = |angle: f32, radius: f32, h: f32| {
            self.at(x + radius * angle.cos(), z + radius * angle.sin(), h)
        };
        let ring = |radius: f32, h: f32, col| {
            let pts = (0..48)
                .map(|j| point(j as f32 * std::f32::consts::TAU / 48., radius, h))
                .collect::<Vec<_>>();
            poly(c, &pts, col);
        };
        ring(ROTOR_RADIUS + 3., 0., DARK);
        ring(ROTOR_RADIUS, 1., STEEL);
        ring(ROTOR_RADIUS - 3., 1., 0x091724);
        let phase = r.rotor.turns * std::f32::consts::TAU * if r.reverse { 1. } else { -1. };
        for j in 0..7 {
            let a = phase + j as f32 * std::f32::consts::TAU / 7.;
            let blade = [
                point(a, 8., 2.),
                point(a + 0.12, 25., 3.),
                point(a + 0.48, 37., 3.),
                point(a + 0.8, 35., 3.),
                point(a + 0.64, 22., 3.),
                point(a + 0.2, 8., 3.),
            ];
            poly(c, &blade, tint(k, 0.6));
            line(c, &blade[..3], 1.5, k);
            line(c, &blade[2..4], 1.4, WHITE);
        }
        let hub = self.at(x, z, 5.);
        disc(c, hub, 7., 5., STEEL);
        lamp(c, hub, 4., k, charged || r.rotor.speed > 0.);
        if r.rotor.speed > 0. {
            glow(c, hub, 44., k, 0.1 * r.rotor.speed as f64);
        }
        for (i, (a, b)) in LANES.into_iter().enumerate() {
            let on = r.lanes & (1 << i) != 0;
            let track = |u: f32, v: f32| {
                self.at(a + u + if i == 0 { v * 0.27 } else { -v * 0.27 }, b + v, 2.)
            };
            for sign in [-1., 1.] {
                let edge = [
                    track(sign * (LANE_HALF + 5.), -46.),
                    track(sign * LANE_HALF, -24.),
                    track(sign * LANE_HALF, 24.),
                    track(sign * (LANE_HALF + 5.), 46.),
                ];
                line(c, &edge, 4., DARK);
                line(c, &edge, 1.4, if on { GOLD } else { STEEL });
            }
            for j in -1..=1 {
                let v = j as f32 * 21.;
                let bar = [track(-14., v), track(14., v)];
                line(c, &bar, 10., DARK);
                line(c, &bar, 5., if on { GOLD } else { 0x348889 });
                if on {
                    glow(c, track(0., v), 21., GOLD, 0.38);
                }
            }
        }
    }
    fn mechanisms(&self, c: &Context, g: &Rig) {
        let r = &g.rules;
        for (i, (x, z)) in SPINNERS.into_iter().enumerate() {
            let phase = r.wheels[i].turns as f64 * TAU;
            let lit = r.spun & (1 << i) != 0 || r.guard > 0;
            let k = if lit { ICE } else { 0xb49aff };
            let axis = [x - HALF_GATE, x + HALF_GATE].map(|a| self.at(a, z, 18.));
            line(c, &axis, 5., DARK);
            line(c, &axis, 2., STEEL);
            for pt in axis {
                lamp(c, pt, 3., k, lit);
            }
            let at = |u: f32, v: f32| {
                self.at(
                    x + u,
                    z + v * phase.sin() as f32,
                    18. + v * phase.cos() as f32,
                )
            };
            poly(
                c,
                &[at(-28., -12.), at(28., -12.), at(28., 12.), at(-28., 12.)],
                DARK,
            );
            for n in -2..=2 {
                let u = n as f32 * 10.;
                poly(
                    c,
                    &[
                        at(u - 5., -9.),
                        at(u + 1., -9.),
                        at(u + 5., 9.),
                        at(u - 1., 9.),
                    ],
                    if phase.cos() > 0. { k } else { GOLD },
                );
            }
            line(c, &[at(-26., 0.), at(26., 0.)], 1., WHITE);
        }
        for (i, w) in BANK.windows(2).enumerate() {
            let [(x, z), (a, b)] = [w[0], w[1]];
            let point = |t: f32, h: f32| self.at(x + (a - x) * t, z + (b - z) * t, h);
            line(c, &[point(0.06, 0.), point(0.94, 0.)], 6., DARK);
            if r.down & (1 << i) != 0 {
                line(c, &[point(0.14, 1.), point(0.86, 1.)], 2., ICE);
                continue;
            }
            let lit = r.lit_target(g.ticks) == i;
            let k = if lit { GOLD } else { STEEL };
            for (inset, h, col) in [(0.01, 33., DARK), (0.07, 30., k), (0.13, 26., 0x39261c)] {
                poly(
                    c,
                    &[
                        point(inset, 1.),
                        point(1. - inset, 1.),
                        point(1. - inset, h),
                        point(inset, h),
                    ],
                    col,
                );
            }
            line(c, &[point(0.12, 30.), point(0.88, 30.)], 1.6, WHITE);
            lamp(c, point(0.5, 15.), 6., k, lit);
        }
        if r.jackpot {
            for n in 0..10 {
                let a = n as f32 * std::f32::consts::TAU / 10.;
                lamp(
                    c,
                    self.at(VORTEX.0 + 55. * a.cos(), VORTEX.1 + 55. * a.sin(), 2.),
                    3.,
                    GOLD,
                    !(g.ticks / 18 + n).is_multiple_of(3),
                );
            }
        }
        if g.shapes[g.post].is_enabled() {
            line(
                c,
                &[self.at(POST.0, POST.1, 0.), self.at(POST.0, POST.1, 21.)],
                16.,
                STEEL,
            );
            lamp(c, self.at(POST.0, POST.1, 23.), 8., ICE, true);
        }
    }
    fn machine(&self, c: &Context) {
        ink(c, DARK);
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let f = |x, z| self.at(x, z, 0.);
        let hull = OUTER.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>();
        poly(c, &hull, 0x23303c);
        line(c, &hull, 18., 0x425363);
        line(c, &hull, 12., DARK);
        line(c, &[f(559., GATE), f(608., GATE)], 4., GOLD);
        let (x, z) = VORTEX;
        let pt = |r: f32, a: f32| f(x + 0.53 * r * a.cos(), z + 0.53 * r * a.sin());
        for (r, k) in [
            (94., DARK),
            (90., STEEL),
            (86., 0x243f50),
            (81., ICE),
            (78., 0x09212a),
            (68., 0x113844),
            (53., 0x135261),
            (37., 0x09717c),
            (31., ICE),
            (27., DARK),
            (22., 0x010406),
        ] {
            let ring = (0..96)
                .map(|j| pt(r, j as f32 * 0.06545))
                .collect::<Vec<_>>();
            poly(c, &ring, k);
        }
        for n in 0..3 {
            let arm = (0..64)
                .map(|j| pt(76. - 0.82 * j as f32, n as f32 * 2.094 + 0.059 * j as f32))
                .collect::<Vec<_>>();
            line(c, &arm, 1.4, 0x39c9cc);
        }
        poly(c, &[f(558., 253.), f(520., 314.), f(557., 325.)], 0x473327);
        let basin = REBOUND.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>();
        poly(c, &basin, 0x153841);
        rails(|pts, t| {
            self.rail(
                c,
                pts,
                if pts == DIVIDER { 26. } else { 17. },
                if pts == DIVIDER {
                    10.
                } else if pts == OUTER {
                    7.
                } else {
                    5.
                },
                if matches!(t, Part::Sling(_)) {
                    GOLD
                } else {
                    STEEL
                },
            )
        });
    }
    fn bumper_deck(&self, c: &Context, r: &Rules) {
        let local = |x, z, h| self.project(vector![x, deck::bed(z) + h, z]);
        let rim = |h| deck::WALLS.map(|(x, z)| local(x, z, h));
        let outline = rim(0.);
        let base = rim(-11.);
        for i in [0, 1, 3, 4] {
            poly(
                c,
                &[base[i], base[i + 1], outline[i + 1], outline[i]],
                0x392517,
            );
            line(c, &[base[i], base[i + 1]], 1.6, 0xb4763d);
        }
        for (i, &(x, y)) in outline.iter().enumerate() {
            if i == 0 {
                c.move_to(x, y);
            } else {
                c.line_to(x, y);
            }
        }
        c.close_path();
        finish(
            c,
            outline[2],
            outline[5],
            &[
                (0., 0x14333e),
                (0.39, 0x285662),
                (0.77, 0x15313b),
                (1., 0x0f2029),
            ],
        );
        for side in [0, 3] {
            for (h, w, k) in [(1., 5., 0x291b15), (5., 3.8, 0xaa693b), (7., 1.3, 0xffdaa0)] {
                line(c, &rim(h)[side..side + 3], w, k);
            }
        }
        for lane in 0..3 {
            let x = deck::lane_x(lane);
            let flap = [
                local(x - 14., deck::SWITCH, 0.),
                local(x + 14., deck::SWITCH, 0.),
            ];
            line(c, &flap, 3., DARK);
            line(c, &flap, 1., STEEL);
        }
        for (j, (x, z)) in deck::POPS.into_iter().enumerate() {
            let flash = r.deck_flash[j] as f64 / 42.;
            let at = |h| local(x, z, h);
            let center = at(0.);
            let radius = self.project(vector![x + deck::SKIRT, deck::bed(z), z]).0 - center.0;
            let cap = at(16. - (flash * PI).sin() as f32 * 4.);
            let accent = if j == 2 { GOLD } else { ICE };
            disc(c, at(-5.), radius * 1.12, radius * 0.93, 0x08141a);
            for (h, size, k) in [
                (0., 1.04, 0xb07d44),
                (2., 0.96, 0x251e1c),
                (5., 0.84, accent),
                (9., 0.84, DARK),
            ] {
                disc(c, at(h), radius * size, radius * size * 0.78, k);
            }
            ellipse(c, cap, radius, radius * 0.76);
            finish(
                c,
                (cap.0 - radius, cap.1 - radius * 0.38),
                (cap.0 + radius, cap.1 + radius * 0.38),
                &[
                    (0., 0x733817),
                    (0.26, 0xffe5ad),
                    (0.45, 0xb0743a),
                    (0.65, 0x603316),
                    (0.88, 0xf1ad63),
                    (1., 0x7e461c),
                ],
            );
            disc(c, cap, radius * 0.77, radius * 0.56, 0x12252f);
            for i in 0..6 {
                let a = i as f64 * TAU / 6.;
                disc(
                    c,
                    (
                        cap.0 + radius * 0.63 * a.cos(),
                        cap.1 + radius * 0.45 * a.sin(),
                    ),
                    1.,
                    0.8,
                    0xffdfad,
                );
            }
            lamp(c, cap, radius * 0.43, accent, true);
            if flash > 0. {
                glow(c, cap, radius * 2.4, accent, flash);
                disc(c, cap, radius * 0.72 * flash, radius * 0.53 * flash, WHITE);
            }
        }
    }
    fn switchback(&self, c: &Context, g: &Rig) {
        use deck::{ARC, LIP};
        let end = LIP + ARC;
        let projected = |lane, dy| {
            deck::path(lane)
                .iter()
                .map(|p| self.project(*p + Vector::y() * dy))
                .collect::<Vec<_>>()
        };
        let tracks = [0, 1, 2].map(|i| projected(i, 0.));
        let chute = &tracks[1][end + 2..];
        let w = self.radius(90., 600., deck::PITCH);
        c.save().unwrap();
        c.set_line_cap(cairo::LineCap::Butt);
        for lane in [0, 2] {
            let shadow = deck::path(lane)
                .iter()
                .map(|p| self.at(p.x + 5., p.z + 4., 1.))
                .collect::<Vec<_>>();
            line(c, &shadow[..=end + 1], w, 0x0c141a);
        }
        for (x, z) in [(19., 550.), (139., 535.), (16., 683.), (99., 686.)] {
            let foot = self.at(x, z, 0.);
            let top = self.project(vector![x, 59., z]);
            line(c, &[foot, top], 8., DARK);
            line(c, &[foot, top], 5., 0x987349);
            line(c, &[foot, top], 1., WHITE);
            disc(c, foot, 5., 3., STEEL);
        }
        // Smoked glass keeps the lower shot visible through the elevated fan.
        c.push_group();
        for (size, k) in [
            (1.12, DARK),
            (1.04, STEEL),
            (0.94, 0x124554),
            (0.71, 0x092936),
        ] {
            for tr in &tracks {
                line(c, &tr[..=end + 1], w * size, k);
            }
        }
        // Keep the approach and collector free of transverse seams.
        for tr in &tracks {
            line(c, &tr[LIP..=end + 1], w * 0.83, 0x103745);
        }
        let edge = |pts: &[Pt], side: f64| {
            let border = pts
                .iter()
                .enumerate()
                .map(|(i, &(x, y))| {
                    let (a, b) = pts[i.saturating_sub(1)];
                    let (u, v) = pts[(i + 1).min(pts.len() - 1)];
                    let d = w * side / (u - a).hypot(v - b);
                    (x + (v - b) * d, y - (u - a) * d)
                })
                .collect::<Vec<_>>();
            line(c, &border, 4.4, 0x1f1410);
            line(c, &border, 2.8, 0xac6f3e);
            line(c, &border, 0.9, 0xffdb9d);
        };
        edge(&tracks[0][..=end + 1], -0.5);
        edge(&tracks[2][..=end + 1], 0.5);
        line(c, chute, w, 0x111b22);
        edge(chute, 0.5);
        edge(chute, -0.5);
        self.bumper_deck(c, &g.rules);
        for pair in tracks.windows(2) {
            let divider = (end..=end + 1)
                .map(|n| ((pair[0][n].0 + pair[1][n].0) / 2., pair[0][n].1))
                .collect::<Vec<_>>();
            line(c, &divider, 3., STEEL);
            disc(c, divider[0], 2.5, 2., WHITE);
        }
        let tip = tracks[0][0];
        let funnel = [
            self.at(deck::ENTRY - 28., deck::MOUTH, 0.),
            self.at(deck::ENTRY + 28., deck::MOUTH, 0.),
            (tracks[0][2].0 + w * 0.43, tracks[0][2].1),
            (tracks[0][2].0 - w * 0.43, tracks[0][2].1),
        ];
        poly(c, &funnel, 0x103745);
        for (i, j) in [(0, 3), (1, 2)] {
            line(c, &[funnel[i], funnel[j]], 3., STEEL);
            lamp(c, funnel[i], 3., ICE, true);
        }
        c.set_line_cap(cairo::LineCap::Round);
        for i in 0..3 {
            let x = deck::lane_x(i);
            let lit = i == g.rules.deck_light;
            let k = if lit { GOLD } else { ICE };
            let at = |dx, z| {
                self.project(vector![
                    x + dx,
                    deck::HEIGHT - 10. * (z - deck::SPLIT) / (deck::SWITCH - deck::SPLIT),
                    z
                ])
            };
            line(
                c,
                &[at(0., 555.), at(0., 598.)],
                w * 0.56,
                if lit { 0x764211 } else { 0x071e2a },
            );
            line(c, &[at(-8., 553.), at(0., 562.), at(8., 553.)], 2., k);
            let p = at(0., deck::SWITCH - 21.);
            disc(c, p, w * 0.29, w * 0.21, STEEL);
            lamp(c, p, w * 0.27, k, lit);
            if lit {
                glow(c, p, w * 0.92, GOLD, 0.4);
            }
        }
        let mouth = tip;
        for &(x, y) in &tracks[0][..3] {
            line(
                c,
                &[
                    (x - w * 0.31, y - 1.),
                    (x - 2., y - w * 0.27),
                    (x + w * 0.29, y - 4.),
                ],
                2.6,
                ICE,
            );
        }
        line(
            c,
            &[
                (mouth.0 - w * 0.48, mouth.1 + 3.),
                (mouth.0 + w * 0.46, mouth.1 - 3.),
            ],
            2.,
            GOLD,
        );
        for n in (2..ARC).step_by(3) {
            lamp(
                c,
                tracks[1][LIP + n],
                2.1,
                ICE,
                (g.ticks / 24 + (ARC - n) as u32 / 3).is_multiple_of(4),
            );
        }
        c.pop_group_to_source().unwrap();
        c.paint_with_alpha(
            if g.balls.iter().any(|b| {
                let p = g.bodies[b.id].translation();
                b.state == Hold::Free && p.x < 190. && (440.0..800.).contains(&p.z)
            }) {
                0.36
            } else {
                0.94
            },
        )
        .unwrap();
        c.restore().unwrap();
    }
    pub fn draw(&self, c: &Context, g: &Rig, paused: bool, audio: bool) {
        c.set_source_surface(&self.base, 0., 0.).unwrap();
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let r = &g.rules;
        for (i, pad) in PADS.iter().enumerate() {
            let pts = pad
                .iter()
                .map(|&(x, z)| self.at(x, z, 19.))
                .collect::<Vec<_>>();
            let lit = r.pads[i] > 0;
            line(c, &pts, 7., DARK);
            line(
                c,
                &pts,
                4.,
                if lit {
                    WHITE
                } else if i == 1 && r.jackpot {
                    ICE
                } else {
                    GOLD
                },
            );
            for &p in &pts {
                lamp(c, p, 3., GOLD, lit || r.burst > 0);
                if lit {
                    glow(c, p, 20., GOLD, r.pads[i] as f64 / 80.);
                }
            }
        }
        for (n, &(x, z)) in DIVIDER[2..12].iter().step_by(2).enumerate() {
            let on = if r.burst > 0 {
                (r.burst / 18 + n as u32).is_multiple_of(2)
            } else {
                (n as u32) < r.hits % 5
            };
            lamp(c, self.at(x, z, 30.), 3., ICE, on);
        }
        let hot = r.slings[2] > 0;
        let face = KICKER.map(|(x, z)| self.at(x, z, 18.));
        line(c, &face, 7., 0x713311);
        line(c, &face, 4., if hot { WHITE } else { GOLD });
        for p in face {
            disc(c, p, 4., 3., DARK);
            disc(c, p, 2.5, 2., STEEL);
        }
        lamp(c, self.at(545., 303., 13.), 5., GOLD, hot);
        self.turbine(c, r);
        self.mechanisms(c, g);
        for i in 0..JETS.len() {
            self.jet(c, i, g);
        }
        for side in 0..2 {
            lamp(
                c,
                self.at(mirror(132., side), 879., 8.),
                10.,
                GOLD,
                r.slings[side] > 0,
            );
        }
        let power = g.pull.unwrap_or(0.);
        let spring = |z| self.at(SHOOTER, z, 10.);
        line(
            c,
            &[spring(996. + power * 30.), spring(APRON - 4.)],
            9.,
            0x4a535c,
        );
        for i in 0..13 {
            let z = 996. + power * 30. + i as f32 * (APRON - 1003. - power * 30.) / 13.;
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
                self.at(570., 996. + power * 30., 14.),
                self.at(598., 996. + power * 30., 14.),
            ],
            6.,
            GOLD,
        );
        for (i, &id) in g.bats.iter().enumerate() {
            let pose = g.bodies[id].position();
            let end = |k: f32, h: f32| {
                self.project((pose * point![if i == 0 { k } else { -k } * BAT * 0.5, h, 0.]).coords)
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
        self.switchback(c, g);
        for b in &g.balls {
            if matches!(b.state, Hold::Queued(_)) {
                continue;
            }
            let p = *g.bodies[b.id].translation();
            let scale = if let Hold::Spiral(n) = b.state {
                let t = n as f32 / SPIN_TICKS as f32;
                glow(c, self.at(VORTEX.0, VORTEX.1, 0.), 39., ICE, 0.32);
                1. - t * t
            } else {
                1.
            };
            if scale > 0.04 {
                self.ball(c, p, scale);
            }
        }
        if g.balls.len() >= 2 {
            glow(c, self.at(VORTEX.0, VORTEX.1, 14.), 35., ICE, 0.35);
        }
        ink(c, DARK);
        c.rectangle(0., 0., W as f64, 36.);
        c.fill().unwrap();
        line(c, &[(0., 36.), (W as f64, 36.)], 1., 0x394755);
        label(c, 76., 25., 22., &format!("{:08}", r.score), WHITE);
        label(c, 180., 23., 13., &format!("BALL {}/3", g.turn), STEEL);
        let status = if paused {
            "PAUSED".into()
        } else if g.over() {
            "R  NEW GAME".into()
        } else if g.pull.is_some() {
            format!("{} {:3}%", "POWER", (power * 100.) as u32)
        } else if g.ready() {
            if r.saved && r.message == "SHOOT AGAIN" {
                "SAVED · SPACE".into()
            } else {
                "HOLD SPACE".into()
            }
        } else if g.balls.iter().any(|b| matches!(b.state, Hold::Spiral(_))) {
            "VORTEX".into()
        } else if r.notice > 0 {
            r.message.into()
        } else if g.balls.len() > 1 {
            format!("MULTIBALL ×{}", g.balls.len())
        } else if r.lanes == 3 && !r.jackpot {
            "TURBINE 15K".into()
        } else {
            if r.jackpot {
                "VORTEX 100K".into()
            } else if r.guard > 0 {
                format!("POST {}s", r.guard.div_ceil(240))
            } else if r.down != 7 {
                format!("DROP TARGETS {}/3", r.down.count_ones())
            } else {
                "VORTEX 25K".into()
            }
        };
        label(c, 408., 24., 14., &status, ICE);
        if !audio {
            label(c, 532., 24., 10., "MUTE", RED);
        }
    }
}
#[test]
fn render_table() {
    let side = View::new(&Rig::default(), true);
    for &(x, z) in OUTER {
        let (u, v) = side.at(x, z, 0.);
        assert!(
            (0.0..W as f64).contains(&u) && (36.0..H as f64).contains(&v),
            "{u} {v}"
        );
    }
    let g = Rig::default();
    let v = View::new(&g, false);
    let img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
    v.draw(&Context::new(&img).unwrap(), &g, false, true);
    if let Ok(path) = std::env::var("OUTPOST_FRAME") {
        img.write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
    for &(x, z) in OUTER {
        let (px, py) = v.at(x, z, 0.);
        assert!((0.0..W as f64).contains(&px) && (36.0..H as f64).contains(&py));
    }
    assert!(v.radius(200., 950., RADIUS) > 1.35 * v.radius(200., 90., RADIUS));
}
