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
    side: bool,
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
            side,
            eye,
            ahead,
            right,
            up: right.cross(&ahead),
            center_y: if side { 351. } else { 375. },
            lens: if side { 820. } else { 706. },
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
    fn jet(&self, c: &Context, i: usize, g: &Rig) {
        let (x, z) = JETS[i];
        let r = self.radius(x, z, jet_radius(i));
        let (a, b) = self.at(x, z, 0.);
        let t = g.rules.flash[i] as f64 / 42.;
        let top = self.at(x, z, 29. - (t * PI).sin() as f32 * 4.);
        let k = if i.is_multiple_of(2) { ICE } else { GOLD };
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
        let mut inside = BOWL.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>();
        inside.extend([f(350., FOOT), f(210., FOOT)]);
        poly(c, &inside, 0x3b4a59);
        // Trace the same swept lane boundaries as the colliders, including the rear turn.
        let mut orbit = OUTER[1..OUTER.len() - 2]
            .iter()
            .map(|&(x, z)| f(x, z))
            .collect::<Vec<_>>();
        orbit.extend([f(560., GATE), f(560., FOOT), f(456., FOOT)]);
        orbit.extend(BOWL.iter().rev().map(|&(x, z)| f(x, z)));
        orbit.extend([f(104., FOOT), f(0., FOOT)]);
        poly(c, &orbit, 0x16474a);
        for &(x, z) in &[
            (280., 37.),
            (230., 37.),
            (330., 37.),
            (180., 37.),
            (380., 37.),
        ] {
            let p = f(x, z);
            disc(c, p, 3., 2., STEEL);
        }
        poly(
            c,
            &POCKET.iter().map(|&(x, z)| f(x, z)).collect::<Vec<_>>(),
            0x172029,
        );
        for side in 0..2 {
            let edge = |x, z| f(mirror(x, side), z);
            poly(c, &SLING.map(|(x, z)| edge(x, z)), 0x465464);
            poly(
                c,
                &[
                    edge(0., 807.),
                    edge(47., 807.),
                    edge(44., 881.),
                    edge(0., 881.),
                ],
                0x552e30,
            );
            for z in [825., 849.] {
                line(c, &[edge(14., z), edge(23., z + 9.), edge(32., z)], 2., RED);
            }
            for z in [425., 555.] {
                let x = if z > 500. { 67. } else { 43. };
                line(
                    c,
                    &[
                        edge(x - 17., z + 13.),
                        edge(x, z - 6.),
                        edge(x + 17., z + 13.),
                    ],
                    3.,
                    ICE,
                );
            }
            let (x, y) = edge(72., 610.);
            if !self.side {
                label(c, x, y, 11., "LOOP", ICE);
            }
        }
        line(c, &[f(559., GATE), f(608., GATE)], 4., GOLD);
        rails(|pts, t| {
            self.rail(
                c,
                pts,
                17.,
                if pts == OUTER { 7. } else { 5. },
                if matches!(t, Part::Sling(_)) {
                    GOLD
                } else {
                    STEEL
                },
            )
        });
        for ((x, z), r, k) in [(WELL, 35., ICE), (VAULT, 34., GOLD)] {
            let p = f(x, z);
            let w = self.radius(x, z, r);
            disc(c, p, w, w * 0.74, k);
            disc(c, p, w - 2., w * 0.74 - 2., DARK);
            disc(c, (p.0, p.1 + 2.), w * 0.64, w * 0.38, tint(k, 0.35));
        }
        for (x, z, s) in [
            (157., 500., "SPIN"),
            (410., 460., "KICK"),
            (280., 467., "VAULT"),
        ] {
            let p = f(x, z);
            if !self.side {
                label(c, p.0, p.1, 10., s, WHITE);
            }
        }
        for x in [183., 377.] {
            line(c, &[f(x, 637.), f(x, 710.)], 1., 0x516575);
        }
        line(c, &[f(180., 1090.), f(380., 1090.)], 1., 0x475360);
    }
    pub fn draw(&self, c: &Context, g: &Rig, paused: bool, audio: bool) {
        c.set_source_surface(&self.base, 0., 0.).unwrap();
        c.paint().unwrap();
        c.set_line_cap(cairo::LineCap::Round);
        c.set_line_join(cairo::LineJoin::Round);
        let r = &g.rules;
        for i in 0..JETS.len() {
            self.jet(c, i, g);
        }
        let (sx, sz) = SPINNER;
        let flap = (r.rotor.phase * std::f32::consts::TAU).cos() * 14.;
        for i in 0..10 {
            let x = sx - 47. + 9.4 * i as f32;
            poly(
                c,
                &[(x, -flap), (x + 9.4, -flap), (x + 9.4, flap), (x, flap)]
                    .map(|(x, h)| self.at(x, sz, 17. + h)),
                if i % 2 == 0 { WHITE } else { DARK },
            );
        }
        line(
            c,
            &[self.at(sx - 50., sz, 17.), self.at(sx + 50., sz, 17.)],
            1.5,
            STEEL,
        );
        if r.bank != 7 {
            self.rail(c, &[(214., 500.), (346., 500.)], 16., 6., STEEL);
        }
        for (i, (x, z)) in BANK.into_iter().enumerate() {
            let down = r.bank & (1 << i) != 0;
            let p = |d, h| self.at(x + d, z, h);
            line(c, &[p(-18., 0.), p(18., 0.)], 5., DARK);
            if !down {
                poly(
                    c,
                    &[p(-19., 1.), p(-19., 31.), p(19., 31.), p(19., 1.)],
                    GOLD,
                );
                let (a, b) = p(0., 11.);
                if !self.side {
                    label(c, a, b, 11., &format!("{}", i + 1), DARK);
                }
            }
            lamp(c, p(0., -10.), 4., ICE, down);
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
        let center = |z, s: &str, size, k| {
            let (x, y) = if self.side {
                (256., 75. + (z - 625.) as f64 * 0.32)
            } else {
                self.at(280., z, 0.)
            };
            label(c, x, y, size, s, k);
        };
        center(
            625.,
            if r.reset {
                "COLLECTED"
            } else if r.bank == 7 {
                "SHOOT VAULT"
            } else {
                "DROP  1  2  3"
            },
            13.,
            if r.bank == 7 { ICE } else { GOLD },
        );
        center(679., &format!("VAULT  {}K", r.prize() / 1000), 16., WHITE);
        for j in 0..4 {
            lamp(
                c,
                self.at(220. + 40. * j as f32, 725., 0.),
                5.,
                ICE,
                r.boost >= j,
            );
        }
        center(
            783.,
            if r.boost == 3 {
                "MAX VALUE"
            } else {
                "LOOP OR KICK TO DOUBLE"
            },
            11.,
            ICE,
        );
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
        if r.turns > 0 && !self.side {
            let (x, y) = self.at(153., 401., 0.);
            label(c, x, y, 10., &format!("{}/6", r.turns % 6), WHITE);
        }
        for p in g.positions() {
            self.ball(c, p);
        }
        if r.launch_save > 0 && !g.ready() {
            center(
                1090.,
                &format!("SAVE {}", r.launch_save.div_ceil(240)),
                11.,
                ICE,
            );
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
            format!("LAUNCH  {:3}%", (power * 100.) as u32)
        } else if g.ready() {
            if r.saved && r.message == "SHOOT AGAIN" {
                "SAVED · SPACE".into()
            } else {
                "HOLD SPACE".into()
            }
        } else if r.notice > 0 {
            r.message.into()
        } else if r.combo > 0 {
            format!("LOOP AGAIN  {}s", r.combo.div_ceil(240))
        } else if r.bank == 7 {
            "VAULT OPEN".into()
        } else {
            format!("DROPS  {}/3", r.bank.count_ones())
        };
        label(c, 350., 24., 15., &status, ICE);
        if !audio {
            label(c, 480., 24., 10., "MUTE", RED);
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
