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
    lens: f32,
    base: ImageSurface,
}
impl View {
    pub fn new(_g: &Rig, side: bool) -> Self {
        let eye = if side {
            vector![1570., 1610., 1830.]
        } else {
            vector![304., 1820., 1880.]
        };
        let ahead = (vector![304., 0., 560.] - eye).normalize();
        let right = ahead.cross(&Vector::y()).normalize();
        let v = Self {
            eye,
            ahead,
            right,
            up: right.cross(&ahead),
            lens: if side { 1020. } else { 1525. },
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
            (351. - s * d.dot(&self.up)) as f64,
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
            let path = OUTER.map(|(x, z)| self.at(x, z, 0.));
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
        // Light the descending center apron independently of the
        // higher, shallower outer routes.
        let deck = |x, z| self.at(x, z, 0.);
        for (x, z) in [(89., 300.), (560., 300.), (560., 470.), (89., 470.)] {
            let p = deck(x, z);
            c.line_to(p.0, p.1);
        }
        c.close_path();
        finish(
            c,
            deck(280., 300.),
            deck(280., 470.),
            &[
                (0., 0x395467),
                (0.04, 0x253c4e),
                (0.37, 0x182936),
                (1., 0x0b1721),
            ],
        );
        for x in (12..560).step_by(14) {
            for z in (10..1100).step_by(14) {
                let p = self.at(x as f32, z as f32, 0.);
                disc(c, p, 0.58, 0.44, 0x354854);
            }
        }
        for side in 0..2 {
            let f = |x, z| self.at(mirror(x, side), z, 0.);
            let k = if side == 0 { ICE } else { GOLD };
            if side == 0 {
                poly(
                    c,
                    &[
                        f(0., 152.),
                        f(87., 152.),
                        f(87., MOUTH),
                        f(133., LINE),
                        f(0., LINE),
                    ],
                    tint(k, 0.18),
                );
                for x in [15., 69.] {
                    line(
                        c,
                        &[f(x, 270.), f(x, 302.), f(x, MOUTH), f(x + 18., 625.)],
                        1.,
                        tint(k, 0.65),
                    );
                }
                for z in (298..578).step_by(16) {
                    line(c, &[f(17., z as f32), f(67., z as f32)], 0.7, tint(k, 0.31));
                }
                let p = f(51., 611.);
                label(c, p.0, p.1, 10., "+3", k);
            }
            let deflector = DEFLECTOR.map(|(x, z)| f(x, z));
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
        for &(x, z) in &JETS {
            let p = self.at(x, z, 0.);
            let r = self.radius(x, z, jet_radius(0) + 14.);
            disc(c, p, r, r * 0.71, 0x476373);
            disc(c, p, r - 1., r * 0.71 - 1., 0x111d2a);
        }
        for j in (0..4).rev() {
            let r = 25. + j as f64 * 3.;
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
                if kind == Part::Wall { STEEL } else { GOLD },
            )
        });
        for side in 0..2 {
            let path = SLING.map(|(x, z)| self.at(mirror(x, side), z, 19.));
            poly(c, &path, 0x213747);
            line(c, &path, 2., STEEL);
            for &(x, y) in &path[..3] {
                disc(c, (x, y), 4.5, 3.5, 0x0b1015);
                disc(c, (x, y), 3., 2.2, STEEL);
            }
        }
        let (a, b) = self.at(280., 1112., 0.);
        label(c, a, b, 10., "O U T P O S T", STEEL);
    }
    fn jet(&self, c: &Context, i: usize, g: &Rig) {
        let (x, z) = JETS[i];
        let r = self.radius(x, z, jet_radius(i));
        let (a, b) = self.at(x, z, 0.);
        let t = g.rules.flash[i] as f64 / if i < 6 { 78. } else { 42. };
        let top = self.at(x, z, 29. - (t * PI).sin() as f32 * 4.);
        let k = if i < 6 {
            ICE
        } else if i >= 10 {
            0xa796ff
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
        for (i, x) in LANES.into_iter().enumerate() {
            lamp(c, self.at(x, 99., 1.), 6., GOLD, r.lanes & (1 << i) != 0);
        }
        for side in 0..2 {
            let k = if side == 0 { ICE } else { GOLD };
            let p = |x, z| self.at(mirror(x, side), z, 1.);
            if side == 0 {
                for j in 0..8 {
                    let z = 508. - j as f32 * 34.;
                    let on =
                        r.route_lamps[side] > 0 || multi || r.combo > 0 && r.last_route != side;
                    let bright = (t / 14) % 8 == j;
                    line(
                        c,
                        &[p(30., z + 6.), p(43., z - 5.), p(56., z + 6.)],
                        if bright { 3. } else { 2. },
                        if bright || on { k } else { tint(k, 0.43) },
                    );
                }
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
            let a = self.at(mirror(119., side), 884., 20.);
            lamp(c, a, 9., GOLD, true);
            if r.slings[side] > 0 {
                glow(c, a, 47., GOLD, r.slings[side] as f64 / 48.);
            }
        }
        for i in 0..JETS.len() {
            self.jet(c, i, g);
        }
        for (i, x) in BANK.into_iter().enumerate() {
            let up = r.bank & (1 << i) == 0;
            let (u, v) = self.at(x, LINE, 0.);
            let w = self.radius(x, LINE, 16.);
            line(c, &[(u - w, v), (u + w, v)], 6., DARK);
            if up {
                let (a, b) = self.at(x, LINE, 29.);
                let k = if i < 3 { ICE } else { GOLD };
                let path = [
                    (u - w, v + 1.),
                    (a - w, b),
                    (a + w, b),
                    (u + w, v + 1.),
                    (u - w, v + 1.),
                ];
                poly(c, &path, tint(k, 0.37));
                line(c, &path, 1.6, k);
                line(c, &[(a - w + 1., b - 1.), (a + w - 1., b - 1.)], 2., WHITE);
                disc(c, (u, v - 4.), 2., 2., k);
            }
            lamp(
                c,
                self.at(x, 671., 0.),
                5.,
                if i < 3 { ICE } else { GOLD },
                !up,
            );
        }
        for (i, (x, z)) in SPINNERS.into_iter().enumerate() {
            let rotor = r.rotors[i];
            let a = rotor.phase * std::f32::consts::TAU;
            let k = [ICE, WHITE, GOLD][i];
            let end = |dx, h| self.at(x + dx, z, h);
            if rotor.rate.abs() > 0. {
                glow(c, end(0., 15.), 36., k, 0.75);
            }
            for dx in [-31., 31.] {
                line(c, &[end(dx, 0.), end(dx, 19.)], 4., STEEL);
                disc(c, end(dx, 19.), 3., 2., k);
            }
            line(c, &[end(-31., 18.), end(31., 18.)], 2., WHITE);
            let edge = |dx: f32, dy: f32| self.at(x + dx, z + dy * a.sin(), 18. + dy * a.cos());
            for j in 0..8 {
                let d = j as f32 * 7. - 28.;
                for row in 0..2 {
                    let h = (row as f32 - 1.) * 10.;
                    poly(
                        c,
                        &[
                            edge(d, h),
                            edge(d + 7., h),
                            edge(d + 7., h + 10.),
                            edge(d, h + 10.),
                        ],
                        if (j + row) % 2 == 0 { k } else { DARK },
                    );
                }
            }
        }
        let vault = self.at(VAULT.0, VAULT.1, 1.);
        disc(c, vault, 21., 15., 0x536374);
        disc(c, vault, 19., 13., DARK);
        if multi || r.route_lamps[1] > 0 || r.combo > 0 && r.last_route == 0 {
            glow(c, vault, 36., GOLD, 0.86);
        }
        label(c, vault.0, vault.1 + 3., 9., "VAULT", GOLD);
        for i in 0..3 {
            lamp(
                c,
                self.at(482. + i as f32 * 21., 548., 0.),
                4.,
                GOLD,
                r.route_lamps[1] > 0 || multi,
            );
        }
        let charged = r.charge >= 6 || multi;
        let p = self.at(LOCK.0, LOCK.1, 0.);
        if charged {
            glow(c, p, 41., GOLD, 0.45 + 0.24 * (t as f64 / 12.).sin());
        }
        for i in 0..12 {
            let a = i as f64 * TAU / 12.;
            lamp(
                c,
                (p.0 + 21. * a.cos(), p.1 + 15. * a.sin()),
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
            if multi { "POT" } else { "LOCK" },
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
            if multi {
                "JACKPOT"
            } else if charged {
                "SHOOT LOCK"
            } else {
                "CHARGE"
            },
            if charged { GOLD } else { STEEL },
        );
        let (u, v) = self.at(280., 705., 0.);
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
                            if i.is_multiple_of(2) { k } else { -k } * length(i) * 0.5,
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
        if r.launch_save > 0 && !g.ready() && !multi {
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
            } else {
                "HOLD SPACE".into()
            }
        } else if r.notice > 100 {
            r.message.to_string()
        } else if multi {
            "RAMP · LOCK · VAULT".into()
        } else if charged {
            "LOCK FOR MULTIBALL".into()
        } else if r.combo > 0 {
            format!(
                "{}  {}s",
                if r.last_route == 0 { "VAULT" } else { "RAMP" },
                r.combo.div_ceil(240)
            )
        } else {
            format!("HIT TARGETS   {}/6", r.charge)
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
    assert!(v.radius(200., 950., RADIUS) > 1.2 * v.radius(200., 90., RADIUS));
}
