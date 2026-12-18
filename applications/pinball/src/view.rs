//! One depth buffer for all playfield hardware. Camera rays intersect Rapier's
//! live colliders, including ramp bevels, moving blades and airborne balls.
use super::*;
pub const W: usize = 520;
pub const H: usize = 712;
pub struct View {
    art: cairo::ImageSurface,
    offset: (f32, f32),
    eye: Point<f32>,
    forward: Vector<f32>,
    right: Vector<f32>,
    up: Vector<f32>,
    lens: f32,
    depth: Vec<f32>,
    base: Vec<u32>,
}
fn color(rgb: u32, k: f32, shine: f32) -> u32 {
    let ch = |s: u32| ((((rgb >> s) & 255) as f32 * k + shine).clamp(0., 255.) as u32) << s;
    ch(16) | ch(8) | ch(0)
}
fn finish(
    part: Part,
    local: Vector<f32>,
    pos: Point<f32>,
    n: Vector<f32>,
    ray: &Ray,
    rim: bool,
) -> u32 {
    let light = vector![-0.38, 0.86, 0.34];
    let reflect = ray.dir - 2. * n * n.dot(&ray.dir);
    let l = n.dot(&light).max(0.);
    let shine = reflect.normalize().dot(&light).max(0.);
    let grain = ((pos.x * 13.21 + pos.z * 7.936).sin() * 13754.).fract();
    let r = local.x.hypot(local.z);
    let brass = |h: f32| {
        let band = 0.22
            + 0.54 * (h * 0.19).cos().abs().powi(5)
            + 0.28 * (pos.x * 0.11 + pos.z * 0.027).cos()
            + 0.08 * grain;
        color(0xbf6325, band.max(0.12), 12. + 80. * shine.powi(16))
    };
    if !rim && n.y.abs() < 0.2 && matches!(part, Part::Wall | Part::Amber | Part::Teal) {
        let h = pos.y;
        if (h - 9.).abs() < 1. || (h - 24.).abs() < 1. {
            return 0xe8a557;
        }
        if part == Part::Amber && (h - 16.).abs() < 4. {
            return 0xff980e;
        }
        if part == Part::Teal && h > 37. && h < 42. {
            return 0x28cfc1;
        }
        return brass(h);
    }
    let base = match part {
        Part::Deck => {
            let vein =
                (pos.x * 0.12 + pos.z * 0.031 + 2. * (pos.z * 0.05 + pos.x * 0.027).sin()).sin();
            if pos.x > 401. {
                return 0x211619;
            }
            if pos.z > 654. && (pos.x - 200.).abs() < 28. + (pos.z - 654.) * 0.34 {
                return 0x080d10;
            }
            if vein > 0.999 && pos.z > 350. {
                return 0x39312b;
            }
            if (pos.x < 37. || pos.x > 363. && pos.x < 399.) && pos.z > 455. {
                return 0x521e19;
            }
            return color(0x14212b, 0.66 + 0.14 * vein + grain * 0.13, 0.);
        }
        Part::Ball => {
            let band = reflect.y;
            let steel = if band > 0.45 {
                0xbcd8ea
            } else if band > 0.1 {
                0x6a9bb3
            } else if band > -0.13 {
                0x17273b
            } else if band > -0.43 {
                0x92562c
            } else {
                0xacc5d5
            };
            let d = local.y / RADIUS;
            return color(
                steel,
                0.74 + 0.24 * d,
                255. * shine.powi(8) + 75. * reflect.x.max(0.).powi(12),
            );
        }
        Part::Blade => {
            if n.y < 0.65 {
                0xb45a24
            } else {
                0xffedc2
            }
        }
        Part::Star(_) => 0xffae26,
        Part::Sling => 0xde3826,
        Part::Jet(i) => {
            let rad = if i < 3 { 15. } else { 21. };
            if n.y > 0.9 {
                let d = r / rad;
                if d < 0.53 {
                    return color(0xff9220, 1., 200. * (1. - d * 1.75));
                }
                if (local.x.atan2(local.z) * 12.).cos() > 0.91 {
                    return 0xffd37b;
                }
                if d < 0.6 || d > 0.89 {
                    0xffbd60
                } else {
                    0xb5281f
                }
            } else if (local.y.abs() - 9.).abs() < 1.5 {
                0xffcb72
            } else {
                return brass(local.y + 6.);
            }
        }
        Part::Teal => {
            if n.y > 0.86 {
                let edge = pos.x.min(74. - pos.x);
                if pos.z > 158. && pos.x < 74. {
                    if edge < 3. {
                        return 0xb87936;
                    }
                    let k =
                        (edge / 19.).min(1.) * (0.83 + 0.23 * (pos.z * 0.038).cos() + grain * 0.07);
                    return color(
                        0x00988d,
                        k,
                        6. + 45. * (pos.z * 0.038).cos().max(0.).powi(8),
                    );
                } else {
                    0x0f3940
                }
            } else {
                0x9b542c
            }
        }
        Part::Amber => 0xf58c26,
        Part::Post => 0xff4422,
        Part::Wall => 0x934724,
        Part::Glass => unreachable!(),
    };
    if rim {
        return color(0xffbe69, 0.45 + 0.65 * l, 8.);
    }
    color(base, 0.39 + 0.77 * l + 0.06 * grain, 120. * shine.powi(18))
}
impl View {
    pub fn project(&self, v: Vector<f32>) -> (f64, f64) {
        let d = v - self.eye.coords;
        let scale = self.lens / d.dot(&self.forward);
        (
            (260. + d.dot(&self.right) * scale) as f64,
            (392. - d.dot(&self.up) * scale) as f64,
        )
    }
    fn ray(&self, x: usize, y: usize) -> Ray {
        Ray::new(
            self.eye,
            self.forward
                + (self.right * (x as f32 + self.offset.0 - 260.)
                    + self.up * (392. - y as f32 - self.offset.1))
                    / self.lens,
        )
    }
    pub fn new(rig: &Rig, side: bool) -> Self {
        let focus = point![222., 0., 400.];
        let eye = if side {
            point![1010., 760., 1100.]
        } else {
            point![222., 960., 1100.]
        };
        let forward = (focus - eye).normalize();
        let right = forward.cross(&Vector::y()).normalize();
        let art =
            cairo::ImageSurface::create_from_png(&mut &include_bytes!("../data/frontier.png")[..])
                .unwrap();
        let mut v = Self {
            art,
            offset: (0., 0.),
            eye,
            forward,
            right,
            up: right.cross(&forward),
            lens: if side { 706. } else { 1125. },
            depth: vec![],
            base: vec![],
        };
        // Supersample static geometry once. Live objects keep the centre depth.
        let mut sums = vec![[0u16; 3]; W * H];
        for offset in [
            (-0.37, -0.12),
            (0.12, -0.37),
            (0.37, 0.12),
            (-0.12, 0.37),
            (0., 0.),
        ] {
            v.offset = offset;
            let mut base = vec![0x110f12; W * H];
            let mut depth = vec![4000.; W * H];
            for (_, shape) in rig
                .shapes
                .iter()
                .filter(|(_, s)| !dynamic(s) && part(s) != Part::Glass)
            {
                v.paint(shape, &mut base, &mut depth);
            }
            v.decorate(&mut base, &depth);
            for (sum, p) in sums.iter_mut().zip(&base) {
                for (channel, b) in sum.iter_mut().zip(p.to_le_bytes()) {
                    *channel += u16::from(b);
                }
            }
            if offset == (0., 0.) {
                v.base = sums
                    .iter()
                    .map(|s| {
                        u32::from_le_bytes([
                            (s[0] / 5) as u8,
                            (s[1] / 5) as u8,
                            (s[2] / 5) as u8,
                            0,
                        ])
                    })
                    .collect();
                v.depth = depth;
            }
        }
        v
    }
    fn paint(&self, c: &Collider, pixels: &mut [u32], depth: &mut [f32]) {
        let bb = c.compute_aabb();
        let mut x0 = W;
        let mut x1 = 0;
        let mut y0 = H;
        let mut y1 = 0;
        for x in [bb.mins.x, bb.maxs.x] {
            for y in [bb.mins.y, bb.maxs.y] {
                for z in [bb.mins.z, bb.maxs.z] {
                    let (u, v) = self.project(vector![x, y, z]);
                    x0 = x0.min(u as usize);
                    x1 = x1.max(u.ceil() as usize);
                    y0 = y0.min(v as usize);
                    y1 = y1.max(v.ceil() as usize);
                }
            }
        }
        let kind = part(c);
        for row in y0..(y1 + 1).min(H) {
            for col in x0..(x1 + 1).min(W) {
                let i = row * W + col;
                let ray = self.ray(col, row);
                if let Some(hit) =
                    c.shape()
                        .cast_ray_and_get_normal(c.position(), &ray, depth[i], true)
                {
                    depth[i] = hit.time_of_impact;
                    let q = ray.point_at(depth[i]);
                    let local = c.position().inverse_transform_point(&q).coords;
                    let rim = c.shape().as_cuboid().is_some_and(|b| {
                        (b.half_extents - local.abs())
                            .iter()
                            .filter(|&&d| d < 1.25)
                            .count()
                            >= 2
                    });
                    pixels[i] = finish(kind, local, q, hit.normal, &ray, rim);
                }
            }
        }
    }
    pub fn frame(&self, rig: &Rig) -> Vec<u32> {
        let mut pixels = self.base.clone();
        let mut depth = self.depth.clone();
        for (_, c) in rig.shapes.iter().filter(|(_, c)| dynamic(c)) {
            if part(c) == Part::Ball {
                let mut ball = c.clone();
                ball.set_translation(*rig.bodies[c.parent().unwrap()].translation());
                self.paint(&ball, &mut pixels, &mut depth);
            } else if c.is_enabled() {
                self.paint(c, &mut pixels, &mut depth);
            }
        }
        pixels
    }
}
fn dynamic(c: &Collider) -> bool {
    matches!(
        part(c),
        Part::Blade | Part::Star(_) | Part::Post | Part::Ball
    )
}
use cairo::{Context, Format, ImageSurface};
use std::f64::consts::TAU;
const GOLD: u32 = 0xffbd55;
const ICE: u32 = 0x52fff0;
fn ink(c: &Context, rgb: u32) {
    let f = |s: u32| ((rgb >> s) & 255) as f64 / 255.;
    c.set_source_rgb(f(16), f(8), f(0));
}
fn disc(c: &Context, x: f64, y: f64, r: f64, k: u32) {
    ink(c, k);
    c.arc(x, y, r, 0., TAU);
    c.fill().unwrap();
}
fn star(c: &Context, x: f64, y: f64, r: f64, k: u32) {
    ink(c, k);
    for j in 0..10 {
        let a = TAU * j as f64 / 10.;
        let d = if j % 2 == 0 { r } else { r * 0.47 };
        c.line_to(x + d * a.sin(), y - d * a.cos());
    }
    c.fill().unwrap();
}
fn glow(c: &Context, x: f64, y: f64, r: f64, k: u32) {
    let g = cairo::RadialGradient::new(x, y, 0., x, y, r);
    let f = |s: u32| ((k >> s) & 255) as f64 / 255.;
    for (d, a) in [(0., 0.95), (0.32, 0.48), (1., 0.)] {
        g.add_color_stop_rgba(d, f(16), f(8), f(0), a);
    }
    c.set_source(&g).unwrap();
    c.arc(x, y, r, 0., TAU);
    c.fill().unwrap();
}
fn label(c: &Context, x: f64, y: f64, size: f64, t: &str, k: u32) {
    ink(c, k);
    c.select_font_face(
        "Monospace",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Bold,
    );
    c.set_font_size(size);
    c.move_to(x - c.text_extents(t).unwrap().x_advance() / 2., y);
    c.show_text(t).unwrap();
}
fn surface(frame: &[u32]) -> ImageSurface {
    let mut img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
    for (b, p) in img
        .data()
        .unwrap()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(frame)
    {
        b.copy_from_slice(&p.to_ne_bytes());
    }
    img
}
impl View {
    fn crop(&self, c: &Context, [u, v, w, h]: [f64; 4], [x, y, a, b]: [f64; 4]) {
        c.save().unwrap();
        c.rectangle(x, y, a, b);
        c.clip();
        c.translate(x, y);
        c.scale(a / w, b / h);
        c.set_source_surface(&self.art, -u, -v).unwrap();
        c.paint().unwrap();
        c.restore().unwrap();
    }
    // Map small decals to the local tangent plane of the physical surface.
    fn plane(&self, c: &Context, x: f32, y: f32, z: f32) {
        let (a, b) = self.project(vector![x, y, z]);
        let (u, v) = self.project(vector![x + 1., y, z]);
        let (i, j) = self.project(vector![x, y, z + 1.]);
        c.save().unwrap();
        c.transform(cairo::Matrix::new(u - a, v - b, i - a, j - b, a, b));
    }
    fn decorate(&self, pixels: &mut [u32], depth: &[f32]) {
        let mut img = surface(pixels);
        {
            let c = Context::new(&img).unwrap();
            self.crop(&c, [0., 0., 837., 154.], [0., 0., 520., 99.]);
            for i in 0..2 {
                self.crop(
                    &c,
                    [if i == 0 { 0. } else { 816. }, 280., 20., 740.],
                    [i as f64 * 500., 99., 20., 613.],
                );
            }
        }
        let stride = self.art.stride() as usize;
        self.art
            .with_data(|art| {
                let sample = |x: usize, y: usize| {
                    let j = y * stride + x * 4;
                    u32::from_ne_bytes(art[j..j + 4].try_into().unwrap()) & 0xffffff
                };
                let mut data = img.data().unwrap();
                for (i, p) in pixels.iter_mut().enumerate() {
                    if depth[i] >= 4000. {
                        *p = u32::from_ne_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
                        continue;
                    }
                    let q = self.ray(i % W, i / W).point_at(depth[i]);
                    if q.y.abs() < 0.03 || (q.y - MESA).abs() < 0.03 {
                        for &(x, h, z) in &JETS {
                            if (h - q.y).abs() > 1. {
                                continue;
                            }
                            let dist = (q.x - x).hypot(q.z - z);
                            if dist < 54. {
                                let strength = (1. - dist / 54.).max(0.).powi(2);
                                *p = color(*p, 1. - strength, 0.) + color(0xff7009, strength, 0.);
                            }
                        }
                    }
                    if q.y.abs() < 0.03 {
                        let u = 400. + (q.x - 200.) * 2.76;
                        let v = 880. + (q.z - 464.) * 2.42;
                        if (116.0..675.).contains(&u)
                            && (770.0..1020.).contains(&v)
                            && (v < 980. || (230.0..576.).contains(&u))
                        {
                            let tex = sample(u as usize, v as usize);
                            if tex >> 16 > 47 {
                                *p = tex;
                            }
                        }
                        if (334.0..419.).contains(&q.z) && (q.x < 95. || q.x > 340. && q.x < 398.) {
                            let tex = sample(
                                if q.x < 95. {
                                    (45. + q.x * 1.55) as usize
                                } else {
                                    (753. - (400. - q.x) * 1.55) as usize
                                },
                                (622. + (q.z - 325.) * 1.43) as usize,
                            );
                            if tex >> 16 > 80 && (tex >> 8) & 255 < 105 && tex & 255 < 95 {
                                *p = tex;
                            }
                        }
                    }
                    data[i * 4..i * 4 + 4].copy_from_slice(&p.to_ne_bytes());
                }
            })
            .unwrap();
        {
            let c = Context::new(&img).unwrap();
            for sign in [1., -1.] {
                let project =
                    |x: f32, z: f32| self.project(vector![200. + sign * (x - 200.), 28., z]);
                let corners = SLING.map(|(x, z)| project(x, z));
                for (a, b) in corners {
                    c.line_to(a, b);
                }
                c.close_path();
                let stripe = cairo::LinearGradient::new(
                    corners[0].0,
                    corners[0].1,
                    corners[4].0,
                    corners[4].1,
                );
                for (d, v) in [
                    (0., 0.28),
                    (0.35, 0.94),
                    (0.51, 0.57),
                    (0.66, 0.88),
                    (1., 0.18),
                ] {
                    stripe.add_color_stop_rgb(d, v, 0.11, 0.07);
                }
                c.set_source(&stripe).unwrap();
                c.fill_preserve().unwrap();
                c.set_line_width(3.);
                ink(&c, GOLD);
                c.stroke().unwrap();
                for (a, b) in [corners[0], corners[2], corners[4]] {
                    disc(&c, a, b, 4., 0x6d341c);
                    disc(&c, a - 1., b - 1., 2., GOLD);
                }
            }
            for (x, z, angle, k) in [
                (75., 354., -0.47, ICE),
                (96., 386., -0.47, ICE),
                (328., 348., 0.46, GOLD),
                (307., 382., 0.46, GOLD),
                (201., 330., 0., ICE),
                (201., 365., 0., ICE),
                (201., 295., 0., ICE),
                (60., 492., std::f64::consts::PI, ICE),
                (340., 492., std::f64::consts::PI, ICE),
            ] {
                self.plane(&c, x, 0., z);
                c.rotate(angle);
                glow(&c, 0., 0., 15., k);
                ink(&c, k);
                c.move_to(0., -9.);
                c.line_to(8., 7.);
                c.line_to(0., 3.);
                c.line_to(-8., 7.);
                c.fill().unwrap();
                c.restore().unwrap();
            }
        }
        for (b, p) in img.data().unwrap().as_chunks::<4>().0.iter().zip(pixels) {
            *p = u32::from_ne_bytes(*b);
        }
    }
    pub fn draw(&self, c: &Context, rig: &Rig, paused: bool, audio: bool) {
        let r = &rig.rules;
        let img = surface(&self.frame(rig));
        c.set_source_surface(&img, 0., 0.).unwrap();
        c.paint().unwrap();
        let xy = |x, y, z| self.project(vector![x, y, z]);
        for (i, (x, y, z)) in JETS.into_iter().enumerate() {
            let (u, v) = xy(x, y + 30., z);
            let lit = r.flash[i] > 0;
            glow(
                c,
                u,
                v,
                if lit { 38. } else { 12. },
                if lit { 0xffeb85 } else { 0xff7c03 },
            );
            disc(c, u, v, if lit { 7. } else { 3. }, 0xfffbd7);
        }
        for (i, x) in STARS.into_iter().enumerate() {
            let (u, v) = xy(x, 16., 272.);
            if r.stars & (1 << i) == 0 {
                star(c, u, v, 7., 0x331510);
            }
            let (a, b) = xy(x, 0., 294.);
            disc(
                c,
                a,
                b,
                4.,
                if r.stars & (1 << i) == 0 {
                    0x8b3420
                } else {
                    GOLD
                },
            );
        }
        for (i, (x, z)) in PADS.into_iter().enumerate() {
            self.plane(c, x, MESA, z);
            let (a, b) = (0., 0.);
            disc(c, a, b, 9., GOLD);
            disc(c, a, b, 8., 0x123338);
            disc(
                c,
                a,
                b,
                5.,
                if r.pads & (1 << i) != 0 {
                    ICE
                } else {
                    0x0d9288
                },
            );
            c.restore().unwrap();
        }
        for ((x, z), k) in [
            (COIL, GOLD),
            (MINE, if r.overdrive > 0 { ICE } else { GOLD }),
        ] {
            self.plane(c, x, 0., z);
            let (a, b) = (0., 0.);
            for (d, col) in [
                (18., 0x622f16),
                (16., k),
                (14., 0xaa4d14),
                (12., 0x29100a),
                (9., 0x090b0d),
            ] {
                disc(c, a, b, d, col);
            }
            glow(c, a, b + 6., 10., k);
            c.restore().unwrap();
        }
        for j in 0..3 {
            let z = 282. - j as f32 * 25.;
            self.plane(c, 37., MESA * (320. - z) / 162., z);
            ink(
                c,
                if j == (rig.ticks / 30) % 3 {
                    0xffea99
                } else {
                    0x90f3dd
                },
            );
            c.set_line_width(4.);
            c.move_to(-10., 3.);
            c.line_to(0., -5.);
            c.line_to(10., 3.);
            c.stroke().unwrap();
            c.restore().unwrap();
        }
        for j in 0..10 {
            let (a, b) = xy(
                369. + 8. * (j as f32 * 0.35).sin(),
                0.,
                303. - 18. * j as f32,
            );
            let on = if rig.countdown().is_some() {
                (rig.ticks / 6 + j) % 5 < 3
            } else {
                (rig.ticks / 16) % 10 == j
            };
            disc(c, a, b, 3., if on { 0xfff7bc } else { 0xe5872c });
            if on {
                glow(c, a, b, 14., GOLD);
            }
        }
        for side in [0., 1.] {
            for j in 0..5 {
                let (a, b) = xy(20. + 360. * side, 0., 477. + j as f32 * 21.);
                glow(c, a, b, 11., 0xff1000);
                disc(c, a, b, 3., 0xff5032);
            }
            let (a, b) = xy(86. + 228. * side, 22., 610.);
            disc(c, a, b, 9., 0x632612);
            disc(c, a, b, 7., GOLD);
            disc(c, a, b, 5., 0xb15324);
        }
        let pull = rig.pull.unwrap_or_default();
        let (a, b) = xy(SHOOTER, 12., 580. + pull * 37.);
        let (end_x, end) = xy(SHOOTER, 12., 682.);
        c.save().unwrap();
        c.translate(a, b);
        c.rotate((a - end_x).atan2(end - b));
        let width = 24. * self.lens as f64 / 1125.;
        self.crop(
            c,
            [786., 1073., 43., 305.],
            [-width / 2., 0., width, (end - b).hypot(end_x - a)],
        );
        c.restore().unwrap();
        if r.shield > 0 {
            let (x, y) = xy(200., 32., 665.);
            glow(c, x, y, 21., 0xff5113);
            star(c, x, y, 8., 0xffed98);
        }
        if r.overdrive > 0 || rig.countdown().is_some() {
            let (x, z) = if r.overdrive > 0 { MINE } else { COIL };
            let (x, y) = xy(x, 0., z);
            glow(
                c,
                x,
                y,
                32. + 12. * (rig.ticks as f64 * 0.06).sin(),
                if r.overdrive > 0 { ICE } else { GOLD },
            );
        }
        // Repaint visible chrome after the emissive inserts.
        for pos in rig.positions() {
            let (x, y) = self.project(pos);
            let radius = (self.project(pos + self.right * RADIUS).0 - x).abs();
            c.save().unwrap();
            c.arc(x, y, radius, 0., TAU);
            c.clip();
            c.set_source_surface(&img, 0., 0.).unwrap();
            c.paint().unwrap();
            c.restore().unwrap();
        }
        self.crop(c, [840., 0., 282., 1402.], [520., 0., 190., 712.]);
        // Instrument display shows every live ball and a pulsing destination.
        c.save().unwrap();
        c.translate(617., 377.);
        c.scale(1., 0.75);
        disc(c, 0., 0., 69., 0x032123);
        ink(c, 0x116561);
        c.set_line_width(1.);
        for j in 1..=4 {
            c.arc(0., 0., 16. * j as f64, 0., TAU);
            c.stroke().unwrap();
        }
        c.move_to(-67., 0.);
        c.line_to(67., 0.);
        c.move_to(0., -67.);
        c.line_to(0., 67.);
        c.stroke().unwrap();
        let radar = |x: f32, z: f32| ((x as f64 - 222.) * 0.15, (z as f64 - 352.) * 0.15);
        let target = if r.overdrive > 0 {
            MINE
        } else if r.pads != 3 {
            (36., 320.)
        } else {
            (366., 305.)
        };
        let (u, v) = radar(target.0, target.1);
        glow(c, u, v, 16., GOLD);
        star(c, u, v, 7., GOLD);
        for pos in rig.positions() {
            let (u, v) = radar(pos.x, pos.z);
            glow(c, u, v, 14., ICE);
            disc(c, u, v, 3.5, 0xffffff);
        }
        c.restore().unwrap();
        ink(c, 0x110905);
        c.rectangle(532., 233., 166., 69.);
        c.fill().unwrap();
        label(c, 615., 267., 28., &format!("{:07}", r.score), GOLD);
        label(
            c,
            615.,
            291.,
            14.,
            &format!("BALL {}  BONUS ×{}", rig.turn, r.multiplier()),
            GOLD,
        );
        let status = if paused {
            "PAUSED"
        } else if rig.over() {
            "GAME OVER"
        } else if rig.ready() {
            "HOLD SPACE"
        } else if rig.countdown().is_some() {
            "ACCELERATOR"
        } else if r.overdrive > 0 {
            "HIT THE MINE"
        } else if r.notice > 0 {
            r.message
        } else if r.pads != 3 {
            "HIGH MESA"
        } else {
            "ACCELERATOR"
        };
        ink(c, 0x42150e);
        c.rectangle(548., 462., 136., 47.);
        c.fill().unwrap();
        label(
            c,
            616.,
            480.,
            if status.len() > 14 { 12. } else { 15. },
            status,
            0xffdc9a,
        );
        let sub = if let Some(n) = rig.countdown() {
            format!("FIRING IN {n}")
        } else if rig.over() {
            "R TO RESTART".into()
        } else if rig.ready() {
            format!("POWER {:3}%", (pull * 100.) as u32)
        } else if r.overdrive > 0 {
            format!("JACKPOT  {}s", r.overdrive.div_ceil(240))
        } else if r.shield > 0 {
            format!("POST UP  {}s", r.shield.div_ceil(240))
        } else {
            format!("MESA {}  COIL {}", r.pads.count_ones(), r.captures % 3)
        };
        label(c, 616., 499., 13., &sub, ICE);
        for i in 0..3 {
            let x = 566. + i as f64 * 52.;
            disc(c, x, 539., 13., 0x37120f);
            if r.stars & (1 << i) != 0 {
                glow(c, x, 539., 21., GOLD);
            }
            star(
                c,
                x,
                539.,
                9.,
                if r.stars & (1 << i) != 0 {
                    GOLD
                } else {
                    0x99684a
                },
            );
        }
        ink(c, 0x120f0d);
        c.rectangle(0., 688., 520., 24.);
        c.fill().unwrap();
        label(
            c,
            260.,
            705.,
            12.,
            if audio {
                "Z / FLIP    N NUDGE    V VIEW    P PAUSE    R RESTART"
            } else {
                "Z / FLIP   N NUDGE   V VIEW   P PAUSE   R RESET   AUDIO OFF"
            },
            0xffdfa3,
        );
    }
}
#[test]
fn render_table() {
    let g = Rig::default();
    let view = View::new(&g, false);
    let img = ImageSurface::create(Format::Rgb24, 710, 712).unwrap();
    view.draw(&Context::new(&img).unwrap(), &g, false, true);
    if let Ok(path) = std::env::var("OUTPOST_FRAME") {
        img.write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
}
