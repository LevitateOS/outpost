//! Project the shared tooling from a player's eye. Fixed rails and the
//! milled deck can be lit once; moving hardware always follows the rig.
use super::*;
use cairo::{Context, Format, ImageSurface};
use std::f64::consts::{PI, TAU};
pub const W: usize = 560;
pub const H: usize = 680;
type Pt = (f64, f64);
const ICE: u32 = 0x38ffe2;
const GOLD: u32 = 0xffb51c;
const RED: u32 = 0xff624c;
const STEEL: u32 = 0xe1ac71;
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
fn bolt(c: &Context, p: Pt, r: f64) {
    disc(c, p, r, r * 0.82, DARK);
    disc(c, p, r * 0.74, r * 0.59, STEEL);
    disc(c, p, r * 0.45, r * 0.39, 0x252330);
    disc(
        c,
        (p.0 - r * 0.38, p.1 - r * 0.34),
        r * 0.24,
        r * 0.16,
        WHITE,
    );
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
enum JetKind {
    Reactor,
    Standard,
    Loft,
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Finish {
    #[default]
    Timber,
    Frontier,
    Flux,
}
impl Finish {
    pub const ALL: [Self; 3] = [Self::Timber, Self::Frontier, Self::Flux];
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    fn paint(self, frontier: u32, flux: u32) -> u32 {
        match self {
            Self::Timber | Self::Frontier => frontier,
            Self::Flux => flux,
        }
    }
    fn artwork(self) -> &'static [u8] {
        match self {
            Self::Timber => include_bytes!("../data/timber.png"),
            Self::Frontier => include_bytes!("../data/sunset.png"),
            Self::Flux => include_bytes!("../data/flux.png"),
        }
    }
}
pub struct View {
    finish: Finish,
    theme: reactor_theme::Theme,
    eye: Vector<f32>,
    ahead: Vector<f32>,
    right: Vector<f32>,
    up: Vector<f32>,
    center_y: f32,
    lens: f32,

    base: ImageSurface,
}
impl View {
    fn camera(side: bool, finish: Finish) -> Self {
        let eye = if side {
            vector![1570., 1610., 1830.]
        } else {
            vector![304., 935., 1280.]
        };
        let ahead = (vector![304., 0., if side { 560. } else { 680. }] - eye).normalize();
        let right = ahead.cross(&Vector::y()).normalize();
        Self {
            finish,
            theme: reactor_theme::Theme::load(),
            eye,
            ahead,
            right,
            up: right.cross(&ahead),
            center_y: if side { 351. } else { 383. },
            lens: if side { 820. } else { 789. },
            base: ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap(),
        }
    }
    pub fn new(_g: &Rig, side: bool) -> Self {
        Self::themed(side, Finish::default())
    }
    pub fn themed(side: bool, finish: Finish) -> Self {
        let v = Self::camera(side, finish);
        let c = Context::new(&v.base).unwrap();
        v.machine(&c, side);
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
            (4., width + 1., self.finish.paint(0x6b3920, 0x263433)),
            (height * 0.6, width, 0x291609),
            (height, width, trim),
            (
                height + 1.,
                width * 0.58,
                self.finish.paint(0x8d542f, 0x514d49),
            ),
            (
                height + 2.,
                width * 0.21,
                self.finish.paint(0xffe3b5, 0xfff9e8),
            ),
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
            bolt(c, p, width * 0.59);
        }
    }
    // The Loft uses a lower profile version of the same sprung assembly.
    fn jet_body(
        &self,
        c: &Context,
        (x, z): (f32, f32),
        r: f64,
        k: u32,
        t: f64,
        kind: JetKind,
    ) -> Pt {
        let height = if matches!(kind, JetKind::Loft) {
            0.62
        } else {
            1.
        };
        let reactor = matches!(kind, JetKind::Reactor);
        let (a, b) = self.at(x, z, 0.);
        let travel = (t * PI).sin() as f32 * 4.;
        let top = self.at(x, z, 29. * height - travel);
        disc(c, (a + 2., b + 3.), r * 1.24, r * 0.87, 0x060b10);
        for (h, sz, col) in [
            (3., 1.12, STEEL),
            (5., 1.08, DARK),
            (9., 0.85, tint(k, 0.72)),
            (15., 0.8, k),
            (20., 0.84, DARK),
            (23., 1.03, self.finish.paint(0x683419, 0x292828)),
        ] {
            disc(c, self.at(x, z, h * height), r * sz, r * sz * 0.67, col);
        }
        if reactor {
            let front = self.at(x, z, 9.);
            for n in 0..11 {
                let angle = (n as f64 + 0.5) * PI / 11.;
                let x = front.0 + r * 0.87 * angle.cos();
                let y = front.1 + r * 0.58 * angle.sin();
                let glass = [(x, y - 3.), (x, y + 2.)];
                line(
                    c,
                    &glass,
                    4.3 * angle.sin() + 0.6,
                    self.finish.paint(0x058b85, 0x007854),
                );
                line(
                    c,
                    &glass,
                    2.4 * angle.sin() + 0.3,
                    self.finish.paint(ICE, 0x48ffad),
                );
                line(c, &[(x, y - 1.), (x, y)], 1.6 * angle.sin(), WHITE);
            }
        }
        ellipse(c, top, r * 1.09, r * 0.76);
        finish(
            c,
            (top.0 - r, top.1 - r * 0.4),
            (top.0 + r, top.1 + r * 0.3),
            &[
                (0., self.finish.paint(0x5d2f15, 0x342f27)),
                (0.24, WHITE),
                (0.4, self.finish.paint(0xc07945, 0xb7afa1)),
                (0.61, self.finish.paint(0x4f2915, 0x373334)),
                (0.89, STEEL),
                (1., WHITE),
            ],
        );
        disc(c, top, r * 0.91, r * 0.61, DARK);
        disc(c, top, r * 0.78, r * 0.52, tint(k, 0.65 + t));
        disc(c, top, r * 0.65, r * 0.44, 0x281a14);
        top
    }
    fn jet(&self, c: &Context, i: usize, g: &Rig) {
        let (x, z) = JETS[i];
        let r = self.radius(x, z, jet_radius(i));
        let t = g.rules.flash[i] as f64 / 42.;
        let k = if i < 2 {
            if self.finish == Finish::Timber {
                0xffbe36
            } else {
                self.finish.paint(0xff7341, 0xfff1d1)
            }
        } else if i < 5 {
            ICE
        } else {
            GOLD
        };
        let reactor = i < 2;
        let top = self.jet_body(
            c,
            (x, z),
            r,
            if reactor || UPKICKS.contains(&i) {
                ICE
            } else {
                k
            },
            t,
            if reactor {
                JetKind::Reactor
            } else {
                JetKind::Standard
            },
        );
        if reactor {
            disc(
                c,
                top,
                r * 0.85,
                r * 0.58,
                if self.finish == Finish::Frontier {
                    0x311e20
                } else {
                    0x052e23
                },
            );
        }
        if UPKICKS.contains(&i) {
            disc(
                c,
                top,
                r * 0.86,
                r * 0.58,
                self.finish.paint(0xb1682d, 0xdac084),
            );
            disc(
                c,
                top,
                r * 0.78,
                r * 0.52,
                self.finish.paint(0x302015, 0x101111),
            );
        }
        if r > 18. {
            for j in 0..8 {
                let a = j as f64 * TAU / 8.;
                bolt(
                    c,
                    (top.0 + 0.986 * r * a.cos(), top.1 + 0.684 * r * a.sin()),
                    1.35,
                );
            }
        }
        if reactor && self.finish != Finish::Frontier {
            // Fluted glass, compressed with the moving cap on impact.
            c.save().unwrap();
            c.translate(top.0, top.1);
            c.scale(r, r * 0.67);
            let timber = self.finish == Finish::Timber;
            let petals = if timber { 12 } else { 16 };
            for _ in 0..petals {
                c.rotate(TAU / petals as f64);
                c.move_to(0.24, 0.);
                c.curve_to(0.46, -0.13, 0.84, -0.21, 0.84, 0.);
                c.curve_to(0.84, 0.19, 0.48, 0.12, 0.24, 0.);
                finish(
                    c,
                    (0.35, -0.1),
                    (0.68, 0.09),
                    &[
                        (0., 0x36dfab),
                        (0.38, 0x11705b),
                        (0.75, 0x092e22),
                        (1., 0x86ffca),
                    ],
                );
                if timber {
                    c.move_to(0.29, 0.);
                    c.curve_to(0.53, -0.1, 0.69, -0.19, 0.83, -0.04);
                    c.set_line_width(0.05);
                    ink(c, 0xf2bd5d);
                    c.stroke().unwrap();
                }
                line(c, &[(0.42, -0.075), (0.72, -0.11)], 0.021, 0xcaffde);
            }
            c.restore().unwrap();
            disc(c, top, 0.36 * r, 0.25 * r, 0xd1a559);
            glow(c, top, r, 0xffe6a8, 0.31);
        } else if reactor {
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
            glow(c, top, r * 1.22, 0xff640e, 0.86);
        }
        if UPKICKS.contains(&i) {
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
            lamp(
                c,
                top,
                r * if reactor && self.finish != Finish::Frontier {
                    0.32
                } else {
                    0.44
                },
                k,
                true,
            );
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
            poly(c, &blade, self.finish.paint(0xb66619, 0xb9ae9e));
            line(c, &blade[..3], 1.5, 0xffde80);
            line(c, &blade[3..], 1.3, 0x653308);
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
                line(c, &bar, 5., if on { GOLD } else { 0x00948b });
                line(c, &bar, 2., if on { WHITE } else { ICE });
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
            let k = if lit {
                ICE
            } else {
                if self.finish == Finish::Frontier {
                    0xb49aff
                } else {
                    0x8ceac6
                }
            };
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
                let p = point(0.5, 2.);
                let on = r.bank_show > 0 && (r.bank_show / 28 + i as u32).is_multiple_of(3);
                let k = if r.jackpot { GOLD } else { ICE };
                glow(
                    c,
                    p,
                    if on { 34. } else { 19. },
                    k,
                    if on { 0.95 } else { 0.42 },
                );
                lamp(c, p, if on { 10. } else { 8. }, k, true);
                continue;
            }
            let lit = r.lit_target(g.ticks) == i;
            let k = if lit { GOLD } else { STEEL };
            for (inset, h, col) in [(0.01, 33., DARK), (0.07, 30., k), (0.13, 26., 0x301a0a)] {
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
            // Chase from the completed bank to the live jackpot.
            for n in 0..5 {
                let p = self.at(354. + 20. * n as f32, 604. - 11. * n as f32, 1.);
                let on = (g.ticks / 22) % 5 == n;
                lamp(c, p, 4., GOLD, on);
                if on {
                    glow(c, p, 14., GOLD, 0.68);
                }
            }
            for n in 0..10 {
                let a = n as f32 * std::f32::consts::TAU / 10.;
                lamp(
                    c,
                    self.at(VORTEX.0 + 55. * a.cos(), VORTEX.1 + 55. * a.sin(), 2.),
                    5.,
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
    // The decal was painted in player view. Project it onto the same floor
    // in the inspection camera once, when building the static cabinet.
    fn deck(&self, c: &Context, side: bool) {
        let mut art = ImageSurface::create_from_png(&mut self.finish.artwork()).unwrap();
        let sx = art.width() as f64 / W as f64;
        let sy = art.height() as f64 / H as f64;
        if !side {
            c.save().unwrap();
            c.scale(1. / sx, 1. / sy);
            c.set_source_surface(&art, 0., 0.).unwrap();
            c.source().set_filter(cairo::Filter::Best);
            c.paint().unwrap();
            c.restore().unwrap();
            return;
        }
        // Filter the fine wave engraving before sampling at inspection scale.
        let (sx, sy) = if self.finish != Finish::Frontier {
            let filtered = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
            let ctx = Context::new(&filtered).unwrap();
            ctx.scale(1. / sx, 1. / sy);
            ctx.set_source_surface(&art, 0., 0.).unwrap();
            ctx.source().set_filter(cairo::Filter::Best);
            ctx.paint().unwrap();
            art = filtered;
            (1., 1.)
        } else {
            (sx, sy)
        };
        let player = Self::camera(false, self.finish);
        let mut image = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        let stride = art.stride() as usize;
        let src = art.data().unwrap();
        {
            let mut dst = image.data().unwrap();
            for (i, pixel) in dst.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let ray = self.ahead * self.lens
                    + self.right * ((i % W) as f32 - W as f32 * 0.5)
                    + self.up * (self.center_y - (i / W) as f32);
                let mut point = self.eye - ray * (self.eye.y / ray.y);
                for _ in 0..4 {
                    point = self.eye + ray * ((floor(point.x, point.z) - self.eye.y) / ray.y);
                }
                let (x, y) = player.project(point);
                if (0.0..W as f64).contains(&x) && (0.0..H as f64).contains(&y) {
                    let offset = (y * sy) as usize * stride + (x * sx) as usize * 4;
                    pixel.copy_from_slice(&src[offset..offset + 4]);
                }
            }
        }
        c.set_source_surface(&image, 0., 0.).unwrap();
        c.paint().unwrap();
    }
    // Side panels stand outside the collision rails. In inspection view the
    // near wall is cut away so the launch tube remains visible.
    fn cabinet(&self, c: &Context, side: bool) {
        let shell = self.finish.paint(0x804223, 0x39383a);
        let trim = self.finish.paint(0xf1b56b, 0xe5d8c3);
        let light = if self.finish == Finish::Frontier {
            0xffad43
        } else {
            0x55ffcf
        };
        let width = OUTER.last().unwrap().0;
        let rear = -45.;
        let back = |x, h| self.project(vector![x, h, rear]);
        let ends = [-6., width + 6.];
        let across = |h| ends.map(|x| back(x, h));
        for p in [
            back(-6., 0.),
            back(-6., 125.),
            back(width + 6., 125.),
            back(width + 6., 0.),
        ] {
            c.line_to(p.0, p.1);
        }
        finish(
            c,
            back(0., 0.),
            back(0., 125.),
            &[(0., DARK), (0.5, tint(shell, 0.6)), (1., DARK)],
        );
        if side {
            line(
                c,
                &[back(width + 6., 0.), back(width + 6., 125.)],
                4.,
                shell,
            );
        }
        line(c, &across(125.), 6., shell);
        line(c, &across(123.), 1.5, trim);
        line(c, &across(37.), 2., tint(trim, 0.65));
        // Fill the unused space outside the curved back rail.
        for right in [false, true] {
            let x = |u| if right { width - u } else { u };
            let z = if right { GATE } else { 166. };
            poly(
                c,
                &[
                    back(x(-6.), 0.),
                    back(width / 2., 0.),
                    self.at(width / 2., 0., 0.),
                    self.at(x(0.), z, 0.),
                    self.at(x(-6.), z, 0.),
                ],
                tint(shell, 0.26),
            );
            for n in 0..3 {
                let z = 6. + n as f32 * 23.;
                let path = [
                    self.at(x(13.), z, 1.),
                    self.at(x(94. - n as f32 * 22.), z, 1.),
                ];
                line(c, &path, 5., DARK);
                line(c, &path, 1.4, tint(trim, 0.7));
            }
        }
        for right in [false, true] {
            if right && side {
                continue;
            }
            let point = |z: f32, h: f32, offset: f32| {
                let x = if right { width + offset } else { -offset };
                self.project(vector![x, h, z])
            };
            let base = |z| point(z, 0., 6.);
            let cap = |z| point(z, 125., 6.);
            let rim = |z| point(z, 125., 24.);
            let front = APRON;
            for p in [base(rear), cap(rear), cap(front), base(front)] {
                c.line_to(p.0, p.1);
            }
            finish(
                c,
                base(rear),
                base(front),
                &[
                    (0., tint(shell, 0.25)),
                    (0.25, shell),
                    (0.47, tint(shell, 0.36)),
                    (0.74, tint(shell, 0.8)),
                    (1., tint(shell, 0.26)),
                ],
            );
            for (h, w, color) in [
                (32., 6., DARK),
                (38., 1.4, trim),
                (105., 4., DARK),
                (115., 1.2, trim),
            ] {
                line(c, &[point(rear, h, 6.), point(front, h, 6.)], w, color);
            }
            for z in [150., 495., 840.] {
                let strip = [point(z, 73., 6.), point(z + 92., 73., 6.)];
                line(c, &strip, 6., DARK);
                line(c, &strip, 2., light);
                glow(c, point(z + 46., 73., 6.), 17., light, 0.35);
                for d in [-28., 120.] {
                    bolt(c, point(z + d, 73., 6.), 2.35);
                }
            }
            for p in [cap(rear), rim(rear), rim(front), cap(front)] {
                c.line_to(p.0, p.1);
            }
            finish(
                c,
                cap(rear),
                cap(front),
                &[
                    (0., shell),
                    (0.28, trim),
                    (0.41, shell),
                    (0.81, tint(shell, 0.58)),
                    (1., trim),
                ],
            );
            if self.finish == Finish::Timber {
                // Follow the grain along the raised face and bevel.
                for i in 0..96 {
                    let z = (i * 187 % 1000) as f32;
                    let end = (z + 25. + (i * 37 % 157) as f32).min(front);
                    let offset = 7. + (i * 31 % 67) as f32 / 4.;
                    let shade = if i % 4 == 0 { trim } else { DARK };
                    line(
                        c,
                        &[point(z, 125., offset), point(end, 125., offset + 0.6)],
                        0.5,
                        shade,
                    );
                }
            }
            line(c, &[cap(rear), cap(front)], 1.6, trim);
            line(c, &[rim(rear), rim(front)], 2., DARK);
            for z in [42., 355., 710., 1010.] {
                bolt(c, point(z, 125., 15.), 3.1);
            }
        }
    }
    fn machine(&self, c: &Context, side: bool) {
        ink(c, DARK);
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let f = |x, z| self.at(x, z, 0.);
        let hull = OUTER.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>();
        if self.finish == Finish::Timber && !side {
            // Keep the oak surround outside the rails in the player camera.
            self.deck(c, false);
            c.save().unwrap();
            c.rectangle(0., 36., W as f64, H as f64 - 36.);
            c.new_sub_path();
            for &(x, y) in &hull {
                c.line_to(x, y);
            }
            c.close_path();
            c.set_fill_rule(cairo::FillRule::EvenOdd);
            c.clip();
            self.cabinet(c, false);
            c.restore().unwrap();
        } else {
            self.cabinet(c, side);
            c.save().unwrap();
            for &(x, y) in &hull {
                c.line_to(x, y);
            }
            c.clip();
            self.deck(c, side);
            c.restore().unwrap();
        }
        line(c, &hull, 18., self.finish.paint(0x59321d, 0x252426));
        line(c, &hull, 12., DARK);
        line(c, &[f(559., GATE), f(608., GATE)], 4., GOLD);
        let (x, z) = VORTEX;
        let pt = |r: f32, a: f32| f(x + 0.53 * r * a.cos(), z + 0.53 * r * a.sin());
        for (r, k) in [
            (94., DARK),
            (90., STEEL),
            (86., 0x774720),
            (81., 0xecb06a),
            (78., 0x031615),
            (68., 0x04242a),
            (53., 0x064442),
            (37., 0x077a79),
            (31., 0x22d0c5),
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
            line(c, &arm, 3.6, 0x007570);
            line(c, &arm, 1.25, 0x6cfff1);
        }
        for j in 0..8 {
            bolt(c, pt(86., j as f32 * std::f32::consts::FRAC_PI_4), 1.8);
        }
        glow(c, pt(55., -1.), 21., 0x23ffd6, 0.8);
        glow(c, pt(47., 2.), 17., 0x08d8ec, 0.65);
        poly(c, &[f(558., 253.), f(520., 314.), f(557., 325.)], 0x473327);
        let basin = REBOUND.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>();
        poly(c, &basin, 0x231508);
        self.loft_housing(c);
        // Recessed threshold at the apron.
        let drain = [f(254., APRON - 14.), f(305., APRON - 14.)];
        line(c, &drain, 16., 0x414852);
        line(c, &drain, 14., DARK);
        rails(|pts, t| {
            if [BANK_WALL, REBOUND, SIDE_WALL, SILL].contains(&pts) {
                return;
            }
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
                    self.finish.paint(STEEL, 0xa9a397)
                },
            )
        });
    }
    // Leave the side shot and return to the inlane open.
    fn loft_housing(&self, c: &Context) {
        use loft::*;
        let t = &self.theme;
        // Feather the pocket floor into the open entrance and inlane.
        for z in [480., 565., 650.] {
            glow(
                c,
                self.at(52., z, 0.),
                self.radius(52., z, 100.),
                t.bed,
                0.85,
            );
        }
        let rim = REBOUND
            .iter()
            .rev()
            .chain(&BANK_WALL[2..])
            .copied()
            .collect::<Vec<_>>();
        self.rail(c, &BANK_WALL[..2], 17., 6., t.steel);
        self.rail(c, &rim, 17., 6., t.steel);
        self.rail(c, SIDE_WALL, 17., 6., t.steel);
        self.rail(c, &HEEL, 12., 5., t.steel);
        let sill = SILL
            .iter()
            .map(|&(x, z)| self.at(x, z, 3.))
            .collect::<Vec<_>>();
        line(c, &sill, 5., DARK);
        line(c, &sill, 1.5, tint(t.steel, 0.6));
    }
    fn sling_cover(&self, c: &Context, side: usize) {
        let points = SLING.map(|(x, z)| self.at(mirror(x, side), z, 19.));
        let [top, heel, tip, _] = points;
        poly(c, &points, DARK);
        c.save().unwrap();
        for (x, y) in points {
            c.line_to(x, y);
        }
        c.clip();
        let at = |x, z| self.at(mirror(x, side), z, 19.);
        if self.finish != Finish::Frontier {
            let origin = at(136., 902.);
            let radius = self.radius(136., 902., 65.);
            let lens =
                cairo::RadialGradient::new(origin.0, origin.1, 0., origin.0, origin.1, radius);
            for (stop, k) in [
                (0., 0xffda89),
                (0.22, self.finish.paint(0x924014, 0x305045)),
                (0.56, self.finish.paint(0x59241a, 0x142320)),
                (1., self.finish.paint(0x2d100a, 0x080c0d)),
            ] {
                let (r, g, b) = rgb(k);
                lens.add_color_stop_rgb(stop, r, g, b);
            }
            c.set_source(&lens).unwrap();
            c.paint().unwrap();
            for n in -5..=5 {
                let a = n as f32 * 0.28;
                let ray = [origin, at(136. + 96. * a.sin(), 902. - 96. * a.cos())];
                line(c, &ray, 2., 0x090c0a);
                line(c, &ray, 0.94, 0xffda8d);
            }
            glow(c, origin, 13., 0xffd283, 0.95);
        } else {
            let center = at(130., 878.);
            let radius = self.radius(130., 878., 56.);
            let g = cairo::RadialGradient::new(center.0, center.1, 0., center.0, center.1, radius);
            for (stop, k) in [
                (0., 0xfff6b6),
                (0.5, 0xffb019),
                (0.85, 0xbd4b06),
                (1., 0x753005),
            ] {
                let (r, gc, b) = rgb(k);
                g.add_color_stop_rgb(stop, r, gc, b);
            }
            c.set_source(&g).unwrap();
            c.paint().unwrap();
            // The relay tower printed on each amber lens is also its hit lamp.
            let ink = 0x62300b;
            line(
                c,
                &[at(121., 895.), at(130., 869.), at(139., 901.)],
                1.6,
                ink,
            );
            line(
                c,
                &[
                    at(125., 884.),
                    at(138., 898.),
                    at(122., 894.),
                    at(135., 884.),
                ],
                1.2,
                ink,
            );
            line(c, &[at(130., 870.), at(130., 858.)], 1.4, ink);
            for sign in [-1., 1.] {
                for dx in [7., 11.] {
                    let wave = [-1., 0., 1.]
                        .map(|j: f32| at(130. + sign * (dx - 2. * j.abs()), 866. + 6. * j));
                    line(c, &wave, 1.15, ink);
                }
            }
            disc(c, at(130., 865.), 2.5, 2., ink);
            disc(c, at(130., 865.), 1.5, 1.2, WHITE);
        }
        c.restore().unwrap();
        line(c, &points, 4.5, DARK);
        line(c, &points, 2.1, STEEL);
        if self.finish == Finish::Timber {
            let stitched = points.map(|(x, y)| {
                (
                    0.8 * x + 0.2 * (top.0 + heel.0 + tip.0) / 3.,
                    0.8 * y + 0.2 * (top.1 + heel.1 + tip.1) / 3.,
                )
            });
            c.save().unwrap();
            line(c, &points, 3., 0x652d13);
            c.set_dash(&[2., 2.5], 0.);
            line(c, &stitched, 0.85, 0xffd99a);
            c.restore().unwrap();
        } else {
            line(c, &[heel, tip], 1.4, self.finish.paint(0xffdd90, 0x48ffcf));
        }
        for p in [heel, tip, top] {
            bolt(c, p, 4.);
        }
    }
    fn loft(&self, c: &Context, g: &Rig) {
        use loft::*;
        let t = &self.theme;
        let s = &g.rules.loft;
        let at = |x, z, h| self.at(x, z, h);
        // Carry the turbine's brushed trim around the pocket and its bank.
        let k = if g.rules.lanes == 3 { t.power } else { t.idle };
        if g.rules.pads[2] > 0 {
            let lip = BANK_WALL
                .iter()
                .map(|&(x, z)| at(x, z, 19.))
                .collect::<Vec<_>>();
            line(c, &lip, 2., k);
        }
        // Continuous rubber faces, with the bottom bend left bare.
        let left = [
            (LEFT, bank_z(LEFT) + 32.),
            (LEFT, HEEL[0].1 + LEFT * (PIVOT.1 - HEEL[0].1) / PIVOT.0),
            (
                PIVOT.0 * (RUBBER_END - HEEL[0].1) / (PIVOT.1 - HEEL[0].1),
                RUBBER_END,
            ),
        ];
        for (side, wall) in [left.as_slice(), SIDE_WALL].into_iter().enumerate() {
            let path = wall
                .iter()
                .take_while(|p| p.1 <= RUBBER_END)
                .map(|&(x, z)| at(x, z, 17.))
                .collect::<Vec<_>>();
            let hot = s.rubber[side] > 0 || (side == 1 && g.rules.pads[4] > 0);
            let color = if hot { t.power } else { k };
            for (width, shade) in [
                (9., DARK),
                (7., t.steel),
                (5.5, tint(color, 0.33)),
                (2.5, if hot { WHITE } else { color }),
            ] {
                line(c, &path, width, shade);
            }
            for &p in [path.first().unwrap(), path.last().unwrap()] {
                disc(c, p, 4.5, 3.6, DARK);
                disc(c, p, 3.4, 2.6, t.rim);
                disc(c, p, 1.6, 1.3, WHITE);
            }
            if hot {
                for pair in path.windows(2) {
                    let [(x, y), (u, v)] = [pair[0], pair[1]];
                    let steps = ((u - x).hypot(v - y) / 12.).ceil() as usize;
                    for j in 0..steps {
                        let f = (j as f64 + 0.5) / steps as f64;
                        glow(c, (x + f * (u - x), y + f * (v - y)), 16., color, 0.55);
                    }
                }
            }
        }
        for (i, (x, z, radius)) in POPS.into_iter().enumerate() {
            let pulse = s.pops[i] as f64 / 42.;
            let color = if pulse > 0. { t.power } else { t.idle };
            let r = self.radius(x, z, radius);
            let base = at(x, z, 2.);
            glow(c, base, r * 2.3, color, 0.3);
            disc(c, base, r * 1.47, r * 1.06, DARK);
            disc(c, base, r * f64::from(loft::BASE_SCALE), r * 0.96, t.rim);
            disc(c, base, r * 1.24, r * 0.87, t.bed);
            let top = self.jet_body(c, (x, z), r, color, pulse, JetKind::Loft);
            if i == 1 {
                for j in 0..t.segments {
                    let angle = TAU * j as f64 / t.segments as f64;
                    let spoke = |d: f64| {
                        (
                            top.0 + r * d * angle.cos(),
                            top.1 + 0.67 * r * d * angle.sin(),
                        )
                    };
                    line(c, &[spoke(0.55), spoke(0.83)], 1.6, t.rim);
                }
            }
            lamp(c, top, r * 0.48, color, true);
            if pulse > 0. {
                glow(c, top, r * 3., color, pulse);
            }
        }
        let sockets = TARGETS.map(|(x, z)| at(x, z + 10., 14.));
        line(c, &sockets, 16., DARK);
        line(c, &sockets, 13., t.steel);
        line(c, &sockets, 11., t.bed);
        for (i, p) in sockets.into_iter().enumerate() {
            let on = s.charge & (1 << i) != 0 || s.flash[i] > 0;
            let color = if on { t.power } else { t.idle };

            glow(c, p, 16., color, 0.36);
            disc(c, p, 9.5, 7.5, DARK);
            disc(c, p, 8., 6., t.steel);
            disc(c, p, 7., 5., tint(color, 0.35));
            lamp(c, p, 4.5, color, true);
            if s.flash[i] > 0 {
                glow(c, p, 22., color, s.flash[i] as f64 / 42.);
            }
        }
        let (x, z) = s.tip();
        for (h, w, k) in [
            (1., 11., DARK),
            (5., 9., 0xffe1ad),
            (9., 7., 0x8a3412),
            (
                12.,
                5.,
                if self.finish == Finish::Frontier {
                    0xf48e4b
                } else {
                    0x39bea7
                },
            ),
        ] {
            line(c, &[at(PIVOT.0, PIVOT.1, h), at(x, z, h)], w, k);
        }
        disc(c, at(PIVOT.0, PIVOT.1, 13.), 2.5, 2., t.steel);
    }
    pub fn draw(&self, c: &Context, g: &Rig, paused: bool, audio: bool) {
        c.set_source_surface(&self.base, 0., 0.).unwrap();
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let r = &g.rules;
        for (i, pad) in PADS.iter().enumerate() {
            if *pad == BANK_WALL || *pad == SIDE_WALL {
                continue;
            }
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
            self.sling_cover(c, side);
            if r.slings[side] > 0 {
                let (x, z) = if self.finish != Finish::Frontier {
                    (136., 902.)
                } else {
                    (130., 865.)
                };
                let p = self.at(mirror(x, side), z, 19.);
                glow(c, p, 35., GOLD, 0.85);
                glow(c, p, 13., WHITE, 1.);
            }
        }
        let power = g.pull.unwrap_or(0.);
        let spring = |z| self.at(SHOOTER, z, 10.);
        line(
            c,
            &[spring(996. + power * 30.), spring(APRON - 4.)],
            9.,
            0x252735,
        );
        for i in 0..13 {
            let z = 996. + power * 30. + i as f32 * (APRON - 1003. - power * 30.) / 13.;
            line(
                c,
                &[self.at(574., z + 3., 14.), self.at(594., z - 3., 14.)],
                1.6,
                STEEL,
            );
            line(
                c,
                &[self.at(578., z + 2., 14.), self.at(584., z, 14.)],
                1.45,
                WHITE,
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
                (-5., width + 1., self.finish.paint(0x813c17, 0x022521)),
                (0., width, self.finish.paint(0xffc67b, 0x00423a)),
                (4., width, self.finish.paint(0xffebbf, 0xffda94)),
                (7., width - 2., self.finish.paint(0x642812, 0x463726)),
                (9., width - 3., self.finish.paint(0xd2622e, 0x006958)),
                (10., width * 0.5, self.finish.paint(0xed8844, 0x0d8c78)),
                (13., width * 0.10, self.finish.paint(0xffda9a, 0x79ffe1)),
            ] {
                line(c, &[end(-1., h), end(1., h)], w, col);
            }
            if self.finish == Finish::Timber {
                line(c, &[end(-1., 5.), end(1., 5.)], width - 1., 0x004634);
                line(c, &[end(-1., 10.), end(1., 10.)], width - 3., 0xffc361);
                if i >= 2 {
                    line(c, &[end(-1., 10.), end(1., 10.)], width - 5., 0x049371);
                }
            }
            if self.finish != Finish::Frontier && i < 2 {
                let [a, b] = [end(-1., 10.), end(1., 10.)];
                line(c, &[a, b], width - 1., 0x442f1a);
                line(c, &[a, b], width - 3., 0xffdea5);
                line(c, &[a, b], width - 4., 0xc5af99);
                let ivory = cairo::LinearGradient::new(a.0, a.1, b.0, b.1);
                for (stop, k) in [
                    (0., 0xe4c49e),
                    (0.22, 0xfff9eb),
                    (0.63, 0xd3bda7),
                    (0.91, 0xffeed8),
                    (1., 0xf6dcbf),
                ] {
                    let (r, g, b) = rgb(k);
                    ivory.add_color_stop_rgb(stop, r, g, b);
                }
                c.set_source(&ivory).unwrap();
                c.set_line_width((width - 5.).max(1.));
                c.move_to(a.0, a.1);
                c.line_to(b.0, b.1);
                c.stroke().unwrap();
                line(c, &[end(-1., 14.), end(1., 14.)], 1., 0xfff5e0);
            }
            bolt(c, end(-1., 10.), width * 0.31);
        }

        self.loft(c, g);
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
        if self.finish == Finish::Timber {
            c.set_source_rgba(0.01, 0.045, 0.043, 0.78);
        } else {
            ink(c, DARK);
        }
        c.rectangle(0., 0., W as f64, 36.);
        c.fill().unwrap();
        line(c, &[(0., 36.), (W as f64, 36.)], 1., 0xb87536);
        label(c, 76., 25., 22., &format!("{:08}", r.score), 0xffeac3);
        label(c, 180., 23., 13., &format!("BALL {}/3", g.turn), STEEL);
        if g.ready() && g.pull.is_none() && !paused && !g.over() {
            let name = match self.finish {
                Finish::Timber => "[T] TIMBER",
                Finish::Frontier => "[T] FRONTIER",
                Finish::Flux => "[T] FLUX",
            };
            label(c, 275., 23., 11., name, 0xc4cfc8);
        }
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
        } else if r.bank_show > 0 {
            format!("+{}K  VORTEX LIT", r.bank_award / 1000)
        } else if g.balls.iter().any(|b| matches!(b.state, Hold::Spiral(_))) {
            "VORTEX".into()
        } else if r.loft.remaining > 0 {
            format!("LOFT 2X  {}s", r.loft.remaining.div_ceil(240))
        } else if g.balls.iter().any(|b| matches!(b.state, Hold::Loft(_))) {
            format!("LEFT FLIP  {}/3", r.loft.charge.count_ones())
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
    if let Ok(path) = std::env::var("OUTPOST_SIDE_FRAME") {
        let image = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        side.draw(&Context::new(&image).unwrap(), &Rig::default(), false, true);
        image
            .write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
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

#[test]
fn loft_hit_feedback() {
    let mut g = Rig::default();
    let v = View::new(&g, false);
    let render = |g: &Rig| {
        let img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        v.draw(&Context::new(&img).unwrap(), g, false, true);
        img
    };
    let mut idle = render(&g);
    g.rules.loft.pops.fill(21);
    g.rules.loft.rubber.fill(24);
    let mut hit = render(&g);
    if let Ok(path) = std::env::var("OUTPOST_LOFT_FRAME") {
        hit.write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
    let stride = hit.stride() as usize;
    let before = idle.data().unwrap();
    let after = hit.data().unwrap();
    for (x, z) in loft::POPS
        .map(|(x, z, _)| (x, z))
        .into_iter()
        .chain([(loft::LEFT, 540.), SIDE_WALL[2]])
    {
        let (u, v) = v.at(x, z, 17.);
        let offset = v.round() as usize * stride + u.round() as usize * 4;
        assert_ne!(
            before[offset - 12..offset + 12],
            after[offset - 12..offset + 12]
        );
    }
}

#[test]
fn frontier_deck_lights_both_slingshots() {
    for side in [false, true] {
        let v = View::themed(side, Finish::Frontier);
        let mut image = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        let c = Context::new(&image).unwrap();
        for i in 0..2 {
            v.sling_cover(&c, i);
        }
        drop(c);
        let data = image.data().unwrap();
        for i in 0..2 {
            let (x, y) = v.at(mirror(145., i), 870., 19.);
            let yellow = data
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
                .filter(|(index, px)| {
                    let color = u32::from_ne_bytes(**px);
                    ((index % W) as f64 - x).abs() < 35.
                        && ((index / W) as f64 - y).abs() < 35.
                        && color >> 16 & 255 > 210
                        && color & 255 < 75
                        && color >> 8 & 255 > 125
                })
                .count();
            assert!(
                yellow > 8,
                "side camera {side} sling {i} has {yellow} yellow pixels"
            );
        }
    }
}

#[test]
fn flux_and_frontier_share_the_same_projection() {
    let rig = Rig::default();
    for side in [false, true] {
        let frontier = View::themed(side, Finish::Frontier);
        let flux = View::themed(side, Finish::Flux);
        for &(x, z) in OUTER.iter().chain(&JETS) {
            assert_eq!(frontier.at(x, z, 0.), flux.at(x, z, 0.));
        }
        let render = |v: &View| {
            let image = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
            v.draw(&Context::new(&image).unwrap(), &rig, false, true);
            image
        };
        let mut a = render(&flux);
        let mut b = render(&frontier);
        if let Ok(path) = std::env::var(if side {
            "OUTPOST_FLUX_SIDE_FRAME"
        } else {
            "OUTPOST_FLUX_FRAME"
        }) {
            a.write_to_png(&mut std::fs::File::create(path).unwrap())
                .unwrap();
        }
        assert!(
            a.data()
                .unwrap()
                .iter()
                .zip(b.data().unwrap().iter())
                .filter(|(a, b)| a != b)
                .count()
                > W * H / 4
        );
    }
}

#[test]
fn flux_hit_lights_follow_the_caps_and_fans() {
    let mut rig = Rig::default();
    let view = View::themed(false, Finish::Flux);
    let render = |g: &Rig| {
        let image = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        view.draw(&Context::new(&image).unwrap(), g, false, true);
        image
    };
    let mut idle = render(&rig);
    rig.rules.flash[..2].fill(21);
    rig.rules.slings[..2].fill(12);
    let mut hit = render(&rig);
    let before = idle.data().unwrap();
    let after = hit.data().unwrap();
    for (i, &(x, z)) in JETS.iter().take(2).enumerate() {
        for (u, v) in [view.at(x, z, 25.), view.at(mirror(136., i), 902., 19.)] {
            let offset = (v.round() as usize * W + u.round() as usize) * 4;
            assert_ne!(
                before[offset - 20..offset + 20],
                after[offset - 20..offset + 20]
            );
        }
    }
}

#[test]
fn timber_is_default_and_cycles_through_all_finishes() {
    let mut current = Finish::default();
    let g = Rig::default();
    let player = View::new(&g, false);
    assert_eq!(player.finish, Finish::Timber);
    for expected in [Finish::Timber, Finish::Frontier, Finish::Flux] {
        assert_eq!(current, expected);
        let view = View::themed(false, current);
        for &(x, z) in OUTER.iter().chain(&JETS) {
            assert_eq!(player.at(x, z, 0.), view.at(x, z, 0.));
        }
        if current == Finish::Frontier
            && let Ok(path) = std::env::var("OUTPOST_FRONTIER_FRAME")
        {
            let img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
            view.draw(&Context::new(&img).unwrap(), &g, false, true);
            img.write_to_png(&mut std::fs::File::create(path).unwrap())
                .unwrap();
        }
        current = current.next();
    }
    assert_eq!(current, Finish::Timber);
}
