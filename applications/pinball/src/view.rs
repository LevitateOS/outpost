//! Project the shared tooling from a player's eye. Fixed rails and the
//! milled deck can be lit once; moving hardware always follows the rig.
use super::*;
use cairo::{Context, Format, ImageSurface};
use std::f64::consts::{PI, TAU};
pub const W: usize = 560;
pub const H: usize = 680;
type Pt = (f64, f64);
const ICE: u32 = 0x54f6e3;
const GOLD: u32 = 0xffce40;
const RUBY: u32 = 0xff304b;
const VIOLET: u32 = 0x9778e5;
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
            0xff3349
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
        if i < 2 {
            for n in 0..8 {
                let a = TAU * n as f64 / 8.;
                disc(
                    c,
                    (top.0 + r * 0.68 * a.cos(), top.1 + r * 0.44 * a.sin()),
                    r * 0.175,
                    r * 0.12,
                    0xffefd4,
                );
            }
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
                line(c, &bar, 5., if on { GOLD } else { 0x4462aa });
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
        poly(c, &hull, 0x152452);
        // Fixed speckle print on the lacquer, stable across frames and cameras.
        for n in 0..290u32 {
            let hash = n.wrapping_mul(2654435761);
            let bits = (hash ^ (hash >> 16)).wrapping_mul(0x85ebca6b);
            let x = 14. + (bits % 532) as f32;
            let z = 14. + ((bits >> 12) % 1010) as f32;
            if z < 158. && !(148.0..420.).contains(&x) {
                continue;
            }
            let (u, v) = f(x, z);
            disc(c, (u, v), 0.75, 0.64, 0x627bb0);
            if n % 27 == 0 {
                line(c, &[(u - 2., v), (u + 2., v)], 0.7, 0xadcdfd);
                line(c, &[(u, v - 2.8), (u, v + 2.8)], 0.7, 0xadcdfd);
            }
        }
        // A radio beacon under the five-pop progress lamps.
        let orbit = |r: f32| {
            (0..=64)
                .map(|n| {
                    let a = n as f32 * std::f32::consts::TAU / 64.;
                    f(290. + a.cos() * r, 786. + a.sin() * r)
                })
                .collect::<Vec<_>>()
        };
        poly(c, &orbit(81.), 0x0d1942);
        for (r, width, k) in [
            (83., 1., 0x536fbb),
            (73., 2., 0x354d94),
            (57., 1., 0x6282c1),
        ] {
            line(c, &orbit(r), width, k);
        }
        for side in [-1., 1.] {
            let at = |x, z| f(290. + side * x, 786. + z);
            for radius in [22., 34.] {
                let arc = (0..=16)
                    .map(|n| {
                        let a = n as f32 * 0.105 - 0.84;
                        at(radius * a.cos(), -19. + radius * a.sin())
                    })
                    .collect::<Vec<_>>();
                line(c, &arc, 2., 0x78c4fe);
            }
            line(c, &[at(0., -19.), at(17., 34.)], 3., 0xf09c54);
            line(c, &[at(11., 16.), at(-17., 34.)], 1.5, 0xf09c54);
        }
        disc(c, f(290., 767.), 5., 4., RUBY);
        for side in 0..2 {
            let at = |x, z| self.at(mirror(x, side), z, 17.);
            let face = SLING.map(|(x, z)| at(x, z));
            poly(c, &face, 0x3f205a);
            line(c, &face, 11., 0x981537);
            line(c, &face, 8., RUBY);
            poly(
                c,
                &[at(118., 838.), at(113., 885.), at(166., 905.)],
                0x182354,
            );
            line(
                c,
                &[at(121., 853.), at(119., 883.), at(153., 897.)],
                2.,
                0x5298fa,
            );
        }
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
                    RUBY
                } else {
                    STEEL
                },
            )
        });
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
        let w = self.radius(90., 600., deck::PITCH);
        c.save().unwrap();
        c.set_line_cap(cairo::LineCap::Butt);
        for lane in [0, 2] {
            let shadow = deck::path(lane)
                .iter()
                .map(|p| self.at(p.x + 5., p.z + 4., 1.))
                .collect::<Vec<_>>();
            line(c, &shadow, w, 0x090e2d);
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
            (1.04, 0x563779),
            (0.94, 0x604997),
            (0.71, 0x8167c5),
        ] {
            for tr in &tracks {
                line(c, tr, w * size, k);
            }
        }
        // Keep the approach and collector free of transverse seams.
        for tr in &tracks {
            line(c, &tr[LIP..=end + 2], w * 0.83, VIOLET);
        }
        // The raised shell catches light along the outer shoulder.
        let crown = tracks[1][LIP + ARC / 2];
        glow(c, crown, w * 1.55, 0xe7caff, 0.28);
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
            c.save().unwrap();
            c.translate(0., 3.);
            line(c, &border, 5., 0x1b103a);
            c.restore().unwrap();
            line(c, &border, 5., 0x271944);
            line(c, &border, 2.6, 0x694a9f);
            line(c, &border, 1., 0xe6ceff);
        };
        edge(&tracks[0], -0.5);
        edge(&tracks[2], 0.5);
        for pair in tracks.windows(2) {
            let divider = (end..=end + 2)
                .map(|n| ((pair[0][n].0 + pair[1][n].0) / 2., pair[0][n].1))
                .collect::<Vec<_>>();
            line(c, &divider, 4., 0x4f377c);
            line(c, &divider, 1.5, WHITE);
            disc(c, divider[0], 2.5, 2., WHITE);
        }
        let tip = tracks[0][0];
        let tail = tracks[0].last().unwrap();
        for (dy, k) in [(3., 0x2b1e48), (1., 0xceb5ff)] {
            line(
                c,
                &[
                    (tail.0 - w * 0.5, tail.1 + dy),
                    (tail.0 + w * 0.5, tail.1 + dy),
                ],
                2.,
                k,
            );
        }
        let funnel = [
            self.at(deck::ENTRY - 28., deck::MOUTH, 0.),
            self.at(deck::ENTRY + 28., deck::MOUTH, 0.),
            (tracks[0][2].0 + w * 0.43, tracks[0][2].1),
            (tracks[0][2].0 - w * 0.43, tracks[0][2].1),
        ];
        poly(c, &funnel, VIOLET);
        for (i, j) in [(0, 3), (1, 2)] {
            line(c, &[funnel[i], funnel[j]], 3., STEEL);
            lamp(c, funnel[i], 3., ICE, true);
        }
        c.set_line_cap(cairo::LineCap::Round);
        for i in 0..3 {
            let x = deck::lane_x(i);
            let lit = i == g.rules.deck_light;
            let at =
                |dx, z| self.project(vector![x + dx, deck::HEIGHT - (z - deck::SPLIT) / 11., z]);
            let slot = [at(0., 572.), at(0., 610.)];
            line(c, &slot, w * 0.42, 0xd5beff);
            line(c, &slot, w * 0.31, 0x30204e);
            line(c, &slot, w * 0.17, if lit { 0xffed71 } else { 0xd53858 });
            lamp(c, at(0., 562.), 4.4, if lit { GOLD } else { RUBY }, lit);
            // Recessed rollover caps mark the actual switches.
            let p = at(0., deck::SWITCH);
            let k = if lit { GOLD } else { 0x425bf9 };
            disc(c, (p.0, p.1 + 2.), w * 0.44, w * 0.33, 0x281947);
            disc(c, p, w * 0.43, w * 0.31, 0xfff1d9);
            for j in 0..6 {
                let a = j as f64 * TAU / 6.;
                disc(
                    c,
                    (p.0 + w * 0.34 * a.cos(), p.1 + w * 0.24 * a.sin()),
                    1.5,
                    1.2,
                    k,
                );
            }
            lamp(c, p, w * 0.24, k, lit);
            if !lit {
                disc(c, p, w * 0.19, w * 0.14, k);
                disc(c, (p.0 - 1., p.1 - 1.), 1.7, 1., 0xbadfff);
                disc(c, at(0., 562.), 2.8, 2., RUBY);
            }
            if lit {
                glow(c, p, w * 0.9, GOLD, 0.55);
            }
        }
        // Use the tangent of the middle route as the fan opens.
        for n in (5..ARC - 1).step_by(5) {
            let i = LIP + n;
            let (x, y) = tracks[1][i];
            let (a, b) = tracks[1][i - 1];
            let (u, v) = tracks[1][i + 1];
            let d = (u - a).hypot(v - b);
            let (dx, dy) = ((u - a) / d, (v - b) / d);
            let wing = |side: f64| (x - 3. * dx + side * dy * 8., y - 3. * dy - side * dx * 8.);
            line(
                c,
                &[wing(-1.), (x + 3. * dx, y + 3. * dy), wing(1.)],
                4.4,
                0xdccfff,
            );
        }
        for &(x, y) in &tracks[0][1..5] {
            line(c, &[(x - 7., y + 2.), (x + 7., y - 2.)], 3., 0xe0caff);
        }
        line(
            c,
            &[(tip.0 - 11., tip.1 + 3.), (tip.0 + 11., tip.1 - 3.)],
            3.,
            GOLD,
        );
        let at = |x, z| self.at(deck::ENTRY + x, deck::MOUTH + z, 1.);
        poly(
            c,
            &[
                at(3., 10.),
                at(33., 34.),
                at(21., 34.),
                at(32., 56.),
                at(15., 61.),
                at(7., 38.),
                at(-5., 43.),
            ],
            0xff4981,
        );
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
        for n in 0..5 {
            let a = (n as f32 - 2.) * 0.55;
            let on = r.hits % 5 > n || (r.burst > 0 && (r.burst / 18 + n).is_multiple_of(2));
            lamp(
                c,
                self.at(290. + 65. * a.sin(), 786. - 65. * a.cos(), 1.),
                4.8,
                GOLD,
                on,
            );
        }
        if r.burst > 0 {
            glow(c, self.at(290., 767., 1.), 35., RUBY, 0.65);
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
                7.,
                ICE,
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
                (0., width, 0x99163c),
                (4., width, 0xf52c48),
                (8., width - 2., 0xfff2d4),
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
