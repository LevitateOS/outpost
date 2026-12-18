//! One depth buffer for all playfield hardware. Camera rays intersect Rapier's
//! live colliders, including ramp bevels, moving blades and airborne balls.
use super::*;
pub const W: usize = 520;
pub const H: usize = 712;
const CENTER_Y: f32 = 363.;
pub struct View {
    art: cairo::ImageSurface,
    mechanical: ImageSurface,
    enamel: ImageSurface,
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
fn channel_edge(x: f32, z: f32) -> Option<f32> {
    CHUTE.windows(2).find_map(|pair| {
        let [(a, l, r), (b, l2, r2)] = [pair[0], pair[1]];
        let t = (z - a) / (b - a);
        (0.0..=1.)
            .contains(&t)
            .then_some((x - l - (l2 - l) * t).min(r + (r2 - r) * t - x))
    })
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
            return 0xd7b484;
        }
        return brass(h);
    }
    let base = match part {
        Part::Deck => {
            let vein =
                (pos.x * 0.12 + pos.z * 0.031 + 2. * (pos.z * 0.05 + pos.x * 0.027).sin()).sin();
            if pos.x > 401. {
                let edge = (pos.x - 422.).abs();
                if edge > 15. && edge < 17. {
                    return 0xe19749;
                }
                return color(
                    0x834524,
                    0.12 + 0.6 * (edge / 22.).powi(3) + grain * 0.04,
                    48. * (pos.z * 0.033).cos().powi(18),
                );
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
            if n.y < 0.52 {
                return brass(local.y);
            }
            if n.y < 0.66 {
                return 0xffbf66;
            }
            return color(
                0xffdfa2,
                0.85 + 0.16 * n.y + grain * 0.022,
                42. * n.y.powi(8),
            );
        }
        Part::Star(_) => 0xffae26,
        Part::Contact(_) => 0xb97842,
        Part::Housing => 0x733611,
        Part::Sling => 0xde3826,
        Part::Jet(i) => {
            let rad = jet_radius(i);
            if n.y > 0.9 {
                let d = r / rad;
                if d < 0.53 {
                    return color(
                        if i < 3 { 0x00d6c1 } else { 0xff5110 },
                        1.,
                        200. * (1. - d * 1.75),
                    );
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
                let edge = channel_edge(pos.x, pos.z).unwrap_or(0.);
                if pos.z > 158. && pos.x < 74. {
                    if edge < 0. {
                        return brass(pos.x);
                    }
                    if edge < 3. {
                        return 0xb87936;
                    }
                    let k = (edge / 14.).min(1.)
                        * (0.56 + 0.24 * (pos.z * 0.057 + pos.x * 0.03).cos() + grain * 0.09);
                    return color(
                        0xd2b89d,
                        k,
                        14. + 112. * (pos.z * 0.057 + pos.x * 0.03).cos().max(0.).powi(8),
                    );
                } else {
                    0x183444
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
            (CENTER_Y - d.dot(&self.up) * scale) as f64,
        )
    }
    fn ray(&self, x: usize, y: usize) -> Ray {
        Ray::new(
            self.eye,
            self.forward
                + (self.right * (x as f32 + self.offset.0 - 260.)
                    + self.up * (CENTER_Y - y as f32 - self.offset.1))
                    / self.lens,
        )
    }
    pub fn new(rig: &Rig, side: bool) -> Self {
        let focus = point![222., 0., 315.];
        let eye = if side {
            point![1010., 760., 1100.]
        } else {
            point![222., 1550., 1640.]
        };
        let forward = (focus - eye).normalize();
        let right = forward.cross(&Vector::y()).normalize();
        let art = cairo::ImageSurface::create_from_png(&mut &ART[..]).unwrap();
        let mut v = Self {
            art,
            mechanical: ImageSurface::create_from_png(
                &mut &include_bytes!("../data/mechanical.png")[..],
            )
            .unwrap(),
            enamel: ImageSurface::create_from_png(&mut &ENAMEL[..]).unwrap(),
            offset: (0., 0.),
            eye,
            forward,
            right,
            up: right.cross(&forward),
            lens: if side { 640. } else { 1890. },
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
            let mut depth = vec![f32::INFINITY; W * H];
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
                let id = c.parent().unwrap();
                if rig
                    .balls
                    .iter()
                    .any(|b| b.id == id && matches!(b.state, Hold::Turret(_)))
                {
                    continue;
                }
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
        Part::Blade | Part::Contact(_) | Part::Star(_) | Part::Post | Part::Ball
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
        Self::detail(c, &self.art, [u, v, w, h], [x, y, a, b]);
    }
    fn detail(c: &Context, source: &ImageSurface, [u, v, w, h]: [f64; 4], [x, y, a, b]: [f64; 4]) {
        c.save().unwrap();
        c.rectangle(x, y, a, b);
        c.clip();
        c.translate(x, y);
        c.scale(a / w, b / h);
        c.set_source_surface(source, -u, -v).unwrap();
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
            ink(&c, 0x22150c);
            c.paint().unwrap();
            for side in [false, true] {
                c.save().unwrap();
                if side {
                    c.translate(W as f64, 0.);
                    c.scale(-1., 1.);
                }
                let metal = cairo::LinearGradient::new(0., 0., 78., 6.);
                for (at, lum) in [
                    (0., 0.28),
                    (0.04, 0.8),
                    (0.08, 0.11),
                    (0.2, 0.23),
                    (0.23, 0.82),
                    (0.24, 0.21),
                    (0.68, 0.07),
                    (0.96, 0.5),
                    (1., 0.12),
                ] {
                    metal.add_color_stop_rgb(at, lum, lum * 0.56, lum * 0.29);
                }
                c.set_source(&metal).unwrap();
                c.rectangle(0., 34., 82., 660.);
                c.fill().unwrap();
                for i in 0..9 {
                    let y = 64. + i as f64 * 74.;
                    let x = 40. - i as f64 * 3.4;
                    disc(&c, x, y, 6., 0x220f04);
                    disc(&c, x, y, 4., 0xf49b3a);
                    glow(&c, x, y, 17., 0xff7410);
                    disc(&c, x, y, 2., 0xfff6bb);
                }
                c.restore().unwrap();
            }
        }
        let stride = self.enamel.stride() as usize;
        self.enamel
            .with_data(|print| {
                let mut data = img.data().unwrap();
                for (i, p) in pixels.iter_mut().enumerate() {
                    let out = &mut data[i * 4..i * 4 + 4];
                    if !depth[i].is_finite() {
                        *p = u32::from_ne_bytes(out.try_into().unwrap());
                        continue;
                    }
                    let q = self.ray(i % W, i / W).point_at(depth[i]);
                    if (q.y.abs() < 0.03 || (q.y - MESA).abs() < 0.03) && (0.0..400.).contains(&q.x)
                    {
                        let u = (q.x / 400. * self.enamel.width() as f32) as usize;
                        let v = (if q.z < 469. {
                            q.z / 946.
                        } else {
                            (q.z - 40.) / 665.
                        })
                        .clamp(0., 1.) as f64
                            * (self.enamel.height() - 1) as f64;
                        let j = v as usize * stride + u * 4;
                        let tex =
                            u32::from_ne_bytes(print[j..j + 4].try_into().unwrap()) & 0xffffff;
                        if q.z < 654. || (q.x - 200.).abs() > 21. {
                            *p = tex;
                            if q.z >= 320.
                                && let Some(edge) = channel_edge(q.x, q.z)
                                && edge > 0.
                            {
                                let k = (edge / 17.).min(1.)
                                    * (0.54 + 0.26 * (q.z * 0.09 + q.x * 0.03).cos());
                                *p = color(0xb9a18b, k, 12.);
                            }
                            if q.y < 1. && q.x > 346. && q.z < 260. {
                                let edge = ((q.x - 375.) / 26.).abs().min(1.);
                                *p = color(
                                    0xa57548,
                                    0.42 - 0.25 * edge,
                                    60. * (q.z * 0.047 + q.x * 0.02).sin().powi(12),
                                );
                            }
                            if q.z > 448. && q.z < 600. && (q.x - 200.).abs() > 159. {
                                let edge = ((q.x - 200.).abs() - 180.).abs();
                                *p = color(0x8e2d13, 0.2 + 0.47 * (edge / 20.).powi(3), 0.);
                            }
                        }
                        for &(x, h, z) in &JETS {
                            if (h - q.y).abs() < 1. {
                                let light = (1. - (q.x - x).hypot(q.z - z) / 51.).max(0.).powi(2);
                                *p = color(*p, 1. - light, 0.)
                                    + color(if h > 0. { 0x21ffe2 } else { 0xff760a }, light, 0.);
                            }
                        }
                    }
                    out.copy_from_slice(&p.to_ne_bytes());
                }
            })
            .unwrap();
        {
            let c = Context::new(&img).unwrap();
            // The saddle illustration sits inside the shot fan, clear of moving blades.
            self.plane(&c, 200., 0., 537.);
            c.move_to(-130., -64.);
            c.line_to(130., -64.);
            c.line_to(80., 31.);
            c.line_to(66., 70.);
            c.line_to(0., 98.);
            c.line_to(-66., 70.);
            c.line_to(-80., 31.);
            c.close_path();
            c.clip();
            Self::detail(
                &c,
                &self.mechanical,
                [157., 804., 518., 283.],
                [-130., -64., 260., 163.],
            );
            c.restore().unwrap();
            // Carved rock surrounding the raised rail and the satellite return.
            let (u, v) = self.project(vector![120., MESA, -69.]);
            c.save().unwrap();
            c.translate(u, v);
            c.move_to(-65., 0.);
            c.line_to(-28., -32.);
            c.line_to(8., -48.);
            c.line_to(58., -17.);
            c.line_to(74., 10.);
            c.line_to(-50., 9.);
            c.close_path();
            c.clip();
            Self::detail(
                &c,
                &self.mechanical,
                [139., 18., 227., 110.],
                [-65., -48., 139., 61.],
            );
            c.restore().unwrap();
            self.mesa_lane(&c);
            self.trim(&c);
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
                c.set_line_width(7.);
                ink(&c, 0x6c250d);
                c.stroke_preserve().unwrap();
                c.set_line_width(3.);
                ink(&c, GOLD);
                c.stroke().unwrap();
                c.save().unwrap();
                c.translate(
                    (corners[0].0 + corners[2].0 + corners[4].0) / 3.,
                    (corners[0].1 + corners[2].1 + corners[4].1) / 3.,
                );
                c.scale(sign as f64, 1.);
                c.arc(0., 0., 10., 0., TAU);
                c.clip();
                Self::detail(
                    &c,
                    &self.mechanical,
                    [161., 884., 49., 51.],
                    [-10., -10., 20., 20.],
                );
                c.restore().unwrap();
                for (a, b) in [corners[0], corners[2], corners[4]] {
                    disc(&c, a, b, 4., 0x6d341c);
                    disc(&c, a - 1., b - 1., 2., GOLD);
                }
            }
            for (i, (x, h, z)) in JETS.into_iter().enumerate() {
                let (u, v) = self.project(vector![x, h + JET_HEIGHT, z]);
                let (a, b) = self.project(vector![x, h, z]);
                let d = (self
                    .project(vector![x + jet_radius(i), h + JET_HEIGHT, z])
                    .0
                    - u)
                    .abs();
                c.save().unwrap();
                c.translate(u, v);
                c.scale(d, d);
                c.arc(0., 0., 1., std::f64::consts::PI, TAU);
                let base = (b - v) / d;
                c.arc((a - u) / d, base, 1., 0., std::f64::consts::PI);
                c.close_path();
                c.clip();
                self.crop(
                    &c,
                    if i < 3 {
                        [153., 124., 53., 55.]
                    } else {
                        [157., 421., 119., 106.]
                    },
                    [-1.26, -0.85, 2.52, 1.54 + base],
                );
                c.restore().unwrap();
            }
            self.plane(&c, 57., 2., 343.);
            self.crop(&c, [159., 673., 64., 56.], [-18., -16., 36., 32.]);
            c.restore().unwrap();
        }
        if self.eye.x == 222. {
            let c = Context::new(&img).unwrap();
            Self::detail(
                &c,
                &self.mechanical,
                [0., 1196., 860., 49.],
                [0., 683., 520., 29.],
            );
            for x in [16., 90., 430., 504.] {
                c.save().unwrap();
                c.arc(x, 698., 5., 0., TAU);
                c.clip();
                self.crop(&c, [859., 382., 26., 25.], [x - 6., 692., 12., 12.]);
                c.restore().unwrap();
            }
        }
        for (b, p) in img.data().unwrap().as_chunks::<4>().0.iter().zip(pixels) {
            *p = u32::from_ne_bytes(*b);
        }
    }
    fn insert(&self, c: &Context, lit: bool) {
        self.crop(
            c,
            if lit {
                [478., 489., 38., 31.]
            } else {
                [479., 535., 37., 29.]
            },
            [-9., -8., 18., 16.],
        );
        if lit {
            glow(c, 0., 0., 17., GOLD);
        }
    }
    fn mesa_lane(&self, c: &Context) {
        // Continue the brushed ramp around the banked turn to the splitter.
        let wall = |points: &[(f32, f32)], z: f32| {
            points.windows(2).find_map(|p| {
                let [(x, a), (u, b)] = [p[0], p[1]];
                let t = (z - a) / (b - a);
                (0.0..=1.).contains(&t).then_some(x + (u - x) * t)
            })
        };
        let mut prev: Option<((f64, f64), (f64, f64))> = None;
        for z in (-84..=158).rev() {
            let z = z as f32;
            let l = wall(&MESA_TURN, z).unwrap_or(0.);
            let r = wall(&MESA_SPLIT, z).unwrap_or(if z < 0. {
                102. + (-31. - z) * 0.95
            } else {
                74.
            });
            let a = self.project(vector![l, MESA, z]);
            let b = self.project(vector![r, MESA, z]);
            if let Some((u, v)) = prev {
                let grad = cairo::LinearGradient::new(a.0, a.1, b.0, b.1);
                let f = 0.83 + 0.13 * (z as f64 * 0.055).cos();
                for (k, t) in [
                    (0., 0.25),
                    (0.07, 0.8),
                    (0.15, 0.44),
                    (0.5, 0.93),
                    (0.85, 0.5),
                    (0.95, 0.87),
                    (1., 0.3),
                ] {
                    grad.add_color_stop_rgb(k, t * f, t * f * 0.86, t * f * 0.73);
                }
                c.set_source(&grad).unwrap();
                c.move_to(a.0, a.1);
                c.line_to(b.0, b.1);

                c.line_to(v.0, v.1 + 1.);
                c.line_to(u.0, u.1 + 1.);
                c.close_path();
                c.fill().unwrap();
            }
            prev = Some((a, b));
        }
    }
    fn trim(&self, c: &Context) {
        // Rolled copper edges and fixing posts follow the collision fences.
        let line = |points: &[(f32, f32)], h: f32, w: f64| {
            c.save().unwrap();
            c.set_line_cap(cairo::LineCap::Round);
            c.set_line_join(cairo::LineJoin::Round);
            for (dy, k, col) in [
                (4., 1.2, 0x1d0b04),
                (2., 1., 0x803212),
                (0., 0.92, 0xcc6d28),
                (-1., 0.56, 0x67230b),
                (-2., 0.22, 0xffdb8c),
            ] {
                c.set_line_width(w * k);
                ink(c, col);
                for &(x, z) in points {
                    let (a, b) = self.project(vector![x, h, z]);
                    c.line_to(a, b + dy);
                }
                c.stroke().unwrap();
            }
            c.restore().unwrap();
        };
        let stud = |x, h, z| {
            let (a, b) = self.project(vector![x, h, z]);
            self.crop(c, [353., 303., 23., 41.], [a - 7., b - 5., 14., 25.]);
        };
        let scale = if self.eye.x > 500. { 0.5 } else { 1. };
        self.plane(c, 200., 0., 669.);
        c.arc(0., 0., 26., std::f64::consts::PI, TAU);
        c.line_to(26., 48.);
        c.line_to(-26., 48.);
        c.close_path();
        c.clip();
        Self::detail(
            c,
            &self.mechanical,
            [376., 1133., 86., 76.],
            [-26., -26., 52., 74.],
        );
        c.restore().unwrap();
        // Rock fascia on the physical lip of the raised Mesa.
        self.plane(c, 154., 24., 158.);
        self.crop(c, [180., 299., 120., 30.], [-78., -13., 157., 31.]);
        c.restore().unwrap();
        // Raised trim runs along the two banks of the shooter bend.
        line(&ORBIT, 49., 6. * scale);
        for (x, z) in ORBIT.into_iter().skip(2).step_by(2) {
            stud(x, 49., z);
        }
        for (x, z) in [(0., -130.), (236., -130.), (347., -130.)] {
            stud(x, 68., z);
        }
        line(
            &[
                (0., -140.),
                (348., -140.),
                (381., -134.),
                (412., -117.),
                (434., -88.),
                (444., -48.),
            ],
            40.,
            6. * scale,
        );
        line(&MESA_SPLIT, MESA + 29., 6. * scale);
        line(
            &[
                (344., 252.),
                (351., 240.),
                (354., 183.),
                (346., 151.),
                (319., 131.),
            ],
            34.,
            6. * scale,
        );
        for (x, z) in [(344., 252.), (354., 183.), (346., 151.)] {
            stud(x, 34., z);
        }
        for edge in [0, 1] {
            for (w, color) in [(6., 0x5b260b), (3., 0xe28637), (1., 0xffedbf)] {
                c.set_line_width(w * scale);
                ink(c, color);
                for &(z, l, r) in &CHUTE {
                    let (a, b) = self.project(vector![
                        if edge == 0 { l } else { r },
                        (320. - z).clamp(0., 162.) * MESA / 162. + 17.,
                        z
                    ]);
                    c.line_to(a, b);
                }
                c.stroke().unwrap();
            }
        }
        line(&[(0., 0.), (0., 690.)], 28., 11. * scale);
        line(&[(444., 98.), (444., 690.)], 28., 11. * scale);
        line(&[(400., 91.), (400., 690.)], 28., 8. * scale);
        for (x, z) in [
            (0., 150.),
            (0., 242.),
            (0., 340.),
            (0., 438.),
            (400., 270.),
            (400., 463.),
            (400., 573.),
        ] {
            stud(x, 27., z);
        }
        for side in [1., -1.] {
            let mx = |x: f32| 200. + side * (x - 200.);
            let path = [
                (41., 468.),
                (41., 535.),
                (45., 559.),
                (62., 589.),
                (86., 601.),
            ]
            .map(|(x, z)| (mx(x), z));
            line(&path, 27., 8. * scale);
            stud(mx(41.), 29., 468.);
            line(
                &[(mx(0.), 554.), (mx(9.), 596.), (mx(77.), 673.)],
                30.,
                7. * scale,
            );
        }
        for (x, z) in [(142., -59.), (142., -30.), (74., 14.), (102., -31.)] {
            stud(x, MESA + 22., z);
        }
        line(&MINE_RIDGE, 28., 5. * scale);
        line(&MESA_TURN, MESA + 33., 7. * scale);
        for (x, z) in [(16., 76.), (32., -40.), (215., 158.), (236., 118.)] {
            stud(x, MESA + 31., z);
        }
        // A short outlet links the bottom of the lift to the upper bat feed. Keep it beneath moving hardware.
        c.save().unwrap();
        for (w, col) in [
            (20., 0x3a1b09),
            (18., 0xecac5e),
            (16., 0x55361e),
            (13., 0xa78367),
            (9., 0x342a26),
        ] {
            ink(c, col);
            c.set_line_width(w);
            for i in 0..=32 {
                let (gx, gz) = oil_guide(i as f32 / 32.);
                let (a, b) = self.project(vector![gx, 0., gz]);
                c.line_to(a, b);
            }
            c.stroke().unwrap();
        }
        c.restore().unwrap();
        for (x, z) in ROLLS {
            self.plane(c, x, 0., z);
            self.insert(c, false);
            c.restore().unwrap();
        }
    }
    fn stations(&self, c: &Context, g: &Rig) {
        let r = &g.rules;
        let detail = |src, dest| Self::detail(c, &self.mechanical, src, dest);
        // Mount the themed fascia at the same centers as the mechanisms.
        let mount = |x, z, w: f32, src: [f64; 4], points: &[(f64, f64)]| {
            let (u, v) = self.project(vector![x, 0., z]);
            let width = (self.project(vector![x + w, 0., z]).0 - u).abs();
            c.save().unwrap();
            c.translate(u, v);
            c.scale(width / src[2], width / src[2]);
            for &(a, b) in points {
                c.line_to(a, b);
            }
            c.close_path();
            c.clip();
            detail(src, [-src[2] / 2., -src[3], src[2], src[3]]);
            c.restore().unwrap();
        };
        mount(
            277.,
            439.,
            110.,
            [496., 508., 300., 209.],
            &[
                (-150., -2.),
                (-136., -152.),
                (-92., -175.),
                (25., -180.),
                (69., -203.),
                (150., -183.),
                (148., -40.),
                (128., 0.),
                (-93., -2.),
            ],
        );
        mount(
            SATELLITE.0 - 20.,
            SATELLITE.1 + 10.,
            55.,
            [185., 370., 177., 180.],
            &[
                (-88., -42.),
                (-59., -77.),
                (-21., -92.),
                (14., -178.),
                (87., -142.),
                (40., -96.),
                (88., -15.),
                (34., 0.),
            ],
        );
        mount(
            REACTOR.0,
            REACTOR.1 + 8.,
            115.,
            [389., 30., 195., 165.],
            &[
                (-97., 0.),
                (-83., -129.),
                (-56., -161.),
                (61., -161.),
                (93., -119.),
                (94., 0.),
            ],
        );
        let (u, v) = self.project(vector![REACTOR.0, 12., REACTOR.1]);
        // Brass collars surround the two rear rollover lenses.
        for (x, z) in [(116., -29.), (174., -29.)] {
            let (a, b) = self.project(vector![x, MESA, z]);
            glow(c, a, b, 12., 0xff9714);
        }
        for (idx, x) in [116., 174.].into_iter().enumerate() {
            let (a, b) = self.project(vector![x, MESA, -29.]);
            disc(c, a, b, 5., 0xc78b35);
            disc(
                c,
                a,
                b,
                3.,
                if r.pads & (1 << idx) != 0 {
                    ICE
                } else {
                    0xec370a
                },
            );
        }
        for (j, lit) in [r.pads == 3, r.oil > 0, r.satellite]
            .into_iter()
            .enumerate()
        {
            let x = u - 13. + 13. * j as f64;
            disc(c, x, v + 5., 4., 0xe59236);
            disc(c, x, v + 5., 2.8, if lit { ICE } else { 0x4a1510 });
        }
        self.plane(c, TURBINE.0, 0., TURBINE.1);
        c.rotate(r.turbine as f64 * 0.17);
        c.arc(0., 0., 29., 0., TAU);
        c.clip();
        detail([592., 198., 125., 70.], [-30., -30., 60., 60.]);
        c.restore().unwrap();
        if r.turbine > 0 {
            let (a, b) = self.project(vector![TURBINE.0, 0., TURBINE.1]);
            glow(c, a, b, 26., GOLD);
        }
        for ball in &g.balls {
            if let Hold::Satellite(n) = ball.state {
                for j in 0..8 {
                    let k = j as f32 / 7.;
                    let (x, y) = self.project(vector![
                        SATELLITE.0 + (DISH_EXIT.0 - SATELLITE.0) * k,
                        if k > 0.45 { MESA } else { 0. },
                        SATELLITE.1 + (DISH_EXIT.1 - SATELLITE.1) * k
                    ]);
                    if n.abs_diff(20 * j) < 24 {
                        glow(c, x, y, 12., ICE);
                        disc(c, x, y, 3., ICE);
                    }
                }
            }
        }
        if r.armed() || r.reactor {
            disc(c, u, v - 12., 16., 0xffb456);
            disc(c, u, v - 12., 14., 0x03121e);
            glow(c, u, v - 12., 30., ICE);
        }
        for (x, z, on) in [
            (80., MESA_GATE, r.stars == 7),
            (274., 440., r.contacts == 7),
        ] {
            if on {
                let (a, b) = self.project(vector![x, 0., z]);
                glow(c, a, b, 24. + 5. * (g.ticks as f64 * 0.04).sin(), ICE);
            }
        }
        for (i, (x, z)) in STARS
            .map(|x| (x, MESA_GATE))
            .into_iter()
            .chain(CONTACTS)
            .enumerate()
        {
            let up = g.shapes[g.targets[i]].is_enabled();
            let (u, v) = self.project(vector![x, 0., z]);
            let w = (self.project(vector![x + 29., 0., z]).0 - u).abs();
            if up {
                detail(
                    [196., 623., 35., 51.],
                    [u - w / 2., v - w * 0.91, w, w * 1.02],
                );
            }
            disc(c, u, v + 6., 3., if up { 0xdd541b } else { ICE });
        }
    }
    fn devices(&self, c: &Context, g: &Rig) {
        let r = &g.rules;
        let xy = |x, y, z| self.project(vector![x, y, z]);
        self.stations(c, g);
        for (i, (x, z)) in ROLLS.into_iter().enumerate() {
            self.plane(c, x, 0., z);
            let on = r.rolls & (1 << i) != 0;
            glow(
                c,
                0.,
                0.,
                if on { 19. } else { 9. },
                if on { ICE } else { GOLD },
            );
            disc(c, 0., 0., 4., if on { 0xccffff } else { 0xffc459 });
            c.restore().unwrap();
        }
        for i in -2i32..=2 {
            self.plane(c, 195. + i as f32 * 25., 0., 454. + (i * i) as f32 * 4.);
            self.insert(
                c,
                i + 2 < (r.pads.count_ones() + r.stars.count_ones()) as i32,
            );
            c.restore().unwrap();
        }
        for ((sx, sz), last) in SPINNERS.into_iter().zip(r.spinner) {
            self.plane(c, sx, 18., sz);
            let dt = g.ticks - last;
            let spin = if last > 0 && dt < 144 {
                (dt as f64 * 0.22).cos().abs()
            } else {
                1.
            };
            c.scale(1., 0.2 + spin);
            self.crop(c, [656., 277., 77., 43.], [-18., -10., 36., 20.]);
            c.restore().unwrap();
        }
        for (i, (x, z)) in SIGNALS.into_iter().enumerate() {
            self.plane(c, x, 0., z);
            self.insert(c, r.signals & (1 << i) != 0);
            c.restore().unwrap();
        }
        self.plane(c, BULL.0, 0., BULL.1);
        self.crop(c, [560., 627., 75., 60.], [-18., -15., 36., 30.]);
        if r.signals == 7 || r.bull_flash > 0 {
            glow(c, 0., 0., 23. + 6. * (g.ticks as f64 * 0.07).sin(), GOLD);
        }
        c.restore().unwrap();
        // Ramp approach lights track the actual two Mesa rollover switches.
        for (i, (x, z)) in [(64., 411.), (97., 411.)].into_iter().enumerate() {
            self.plane(c, x, 0., z);
            self.insert(c, r.pads & (1 << i) != 0);
            c.restore().unwrap();
        }
        for (i, (x, z)) in RETURNS.into_iter().enumerate() {
            self.plane(c, x, 0., z);
            self.insert(c, r.returns & (1 << i) != 0);
            c.restore().unwrap();
        }
        for j in 0..5 {
            let z = 294. - j as f32 * 28.;
            for x in [19., 54.] {
                self.plane(c, x, (320. - z) * MESA / 162. + 1., z);
                let hot = r.drive > 0 || (g.ticks / 21) % 5 == j;
                disc(c, 0., 0., 4., 0x5c310f);
                disc(c, 0., 0., 2.8, if hot { ICE } else { GOLD });
                if hot {
                    glow(c, 0., 0., 9., ICE);
                }
                c.restore().unwrap();
            }
        }
        self.plane(c, 37., 2., DRIVE_Z);
        let roller = cairo::LinearGradient::new(0., -6., 0., 6.);
        for (k, b) in [(0., 0.2), (0.35, 1.), (0.8, 0.25), (1., 0.6)] {
            roller.add_color_stop_rgb(k, b * 0.86, b * 0.8, b * 0.74);
        }
        c.rectangle(-31., -6., 62., 12.);
        c.set_source(&roller).unwrap();
        c.fill().unwrap();
        for i in -3..=3 {
            ink(c, 0x381909);
            c.rectangle(8. * i as f64, -6., 3., 12.);
            c.fill().unwrap();
        }
        for x in [-32., 32.] {
            disc(c, x, 0., 6., 0x8d4819);
            disc(c, x, 0., 4., if r.drive > 0 { ICE } else { GOLD });
        }
        if r.drive > 0 {
            glow(c, 0., 0., 31., ICE);
        }
        c.restore().unwrap();
        let (u, v) = xy(UPPER.0, 22., UPPER.1);
        c.save().unwrap();
        c.arc(u, v, 11., 0., TAU);
        c.clip();
        self.crop(c, [724., 468., 45., 44.], [u - 11., v - 11., 22., 22.]);
        c.restore().unwrap();
        // Derrick framing and glass. The ball itself is painted from the rigid body.
        let (x, y) = xy(LIFT.0, 0., LIFT.1);
        let (_, ty) = xy(LIFT.0, 168., LIFT.1);
        c.save().unwrap();
        c.translate(x, y);
        c.scale((y - ty) / 510., (y - ty) / 420.);
        c.move_to(-145., 0.);
        c.line_to(-42., -376.);
        c.line_to(-26., -438.);
        c.line_to(27., -438.);
        c.line_to(43., -376.);
        c.line_to(145., 0.);
        c.close_path();
        c.clip();
        self.crop(c, [361., 0., 293., 445.], [-146., -445., 293., 445.]);
        c.restore().unwrap();
        let active = g.balls.iter().any(|b| matches!(b.state, Hold::Mine(_)));
        glow(c, x, ty, if active { 30. } else { 12. }, 0xff1905);
        let (u, v) = xy(LIFT.0, 92., LIFT.1);
        let v = v.min(y - (y - ty) * 0.64);
        let glass = cairo::LinearGradient::new(x - 13., y, x + 13., y);
        for (k, l) in [
            (0., 0.19),
            (0.13, 1.),
            (0.25, 0.55),
            (0.8, 0.36),
            (1., 0.95),
        ] {
            glass.add_color_stop_rgb(k, l, l * if active { 0.76 } else { 0.51 }, 0.08);
        }
        c.rectangle(u - 13., v, 26., y - v - 6.);
        c.set_source(&glass).unwrap();
        c.fill().unwrap();
        for yy in [v, y - 8.] {
            for (dy, col) in [(0., 0x5f3012), (2., GOLD), (3., 0xa55317)] {
                ink(c, col);
                c.rectangle(u - 16., yy + dy, 32., 2.);
                c.fill().unwrap();
            }
        }
        if !active {
            Self::detail(
                c,
                &self.mechanical,
                [725., 97., 77., 191.],
                [x - 16., v, 32., y - v - 6.],
            );
        }
        if active {
            for j in 0..10 {
                let d = ((g.ticks * 2 + j * 41) % 140) as f64 / 140.;
                disc(
                    c,
                    x + 8. * (j as f64 * 4.).sin(),
                    y - 6. - d * (y - v - 6.),
                    1.6,
                    0x491907,
                );
            }
        }
        // Low brass muzzle with the same bearing and length as the shot.
        let (x, y) = xy(TURRET.0, 41., TURRET.1);
        self.crop(c, [176., 263., 138., 33.], [x - 34., y - 14., 68., 17.]);
        self.plane(c, TURRET.0, RADIUS, TURRET.1);
        let dir = aim(g.ticks);
        c.scale(0.86, 0.86);
        c.rotate(-(dir.x as f64).atan2(dir.z as f64));
        for (rad, k) in [
            (23., 0x431c10),
            (21., GOLD),
            (19., 0x8c4321),
            (16., 0xe9973c),
        ] {
            disc(c, 0., 0., rad, k);
        }
        for j in 0..16 {
            let a = j as f64 * TAU / 16.;
            disc(c, 19. * a.cos(), 19. * a.sin(), 1.4, 0x52210a);
        }
        let barrel = cairo::LinearGradient::new(-15., 0., 15., 0.);
        for (k, l) in [
            (0., 0.16),
            (0.13, 0.8),
            (0.26, 1.),
            (0.4, 0.6),
            (0.74, 0.2),
            (1., 0.85),
        ] {
            barrel.add_color_stop_rgb(k, l, l * l * 0.82, 0.33 * l);
        }
        let end = BARREL as f64 / 0.86;
        c.rectangle(-15., -5., 30., end + 5.);
        c.set_source(&barrel).unwrap();
        c.fill().unwrap();
        for d in [0., 8., end - 6.] {
            c.rectangle(-17., d, 34., 4.);
            c.set_source(&barrel).unwrap();
            c.fill().unwrap();
            c.rectangle(-17., d, 34., 1.);
            ink(c, GOLD);
            c.fill().unwrap();
        }
        for side in [-1., 1.] {
            disc(c, side * 15., 4., 4., 0x702a0c);
            disc(c, side * 15., 3., 3., GOLD);
        }
        c.translate(0., end);
        c.scale(1., 0.55);
        disc(c, 0., 0., 16., GOLD);
        disc(c, 0., 0., 13., 0x140a08);
        if g.aiming() {
            glow(c, 0., 0., 16., ICE);
        }
        c.restore().unwrap();
    }
    pub fn draw(&self, c: &Context, rig: &Rig, paused: bool, audio: bool) {
        let r = &rig.rules;
        let img = surface(&self.frame(rig));
        c.set_source_surface(&img, 0., 0.).unwrap();
        c.paint().unwrap();
        let xy = |x, y, z| self.project(vector![x, y, z]);
        for (i, (x, y, z)) in JETS.into_iter().enumerate() {
            let (u, v) = xy(x, y + JET_HEIGHT, z);
            let lit = r.flash[i] > 0;
            glow(
                c,
                u,
                v,
                if lit { 38. } else { 12. },
                if lit {
                    0xffeb85
                } else if i < 3 {
                    ICE
                } else {
                    0xff7c03
                },
            );
            disc(c, u, v, if lit { 7. } else { 3. }, 0xfffbd7);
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
        self.devices(c, rig);
        // Mark the contact zone on the live blade, including while raised.
        let tip = rig.bodies[rig.bats[1]].position() * point![-BAT * 0.5 + 4., 8., 0.];
        let (a, b) = self.project(tip.coords);
        disc(c, a, b, 4.5, 0x71351a);
        disc(c, a, b, 3., ICE);
        for side in [0., 1.] {
            for j in 0..5 {
                let (a, b) = xy(20. + 360. * side, 0., 477. + j as f32 * 21.);
                disc(c, a, b, 7., 0x3e0b05);
                disc(c, a, b, 5., 0xa23115);
                glow(c, a, b, 14., 0xff1000);
                disc(c, a, b, 3., 0xff5032);
            }
            let (sx, sy) = xy(41. + 318. * side, 29., 468.);
            self.crop(c, [93., 770., 26., 64.], [sx - 7., sy - 5., 14., 32.]);
            let (a, b) = xy(86. + 228. * side, 22., 610.);
            c.save().unwrap();
            c.arc(a, b, 13., 0., TAU);
            c.clip();
            self.crop(c, [123., 1166., 54., 57.], [a - 14., b - 14., 28., 29.]);
            c.restore().unwrap();
        }
        let pull = rig.pull.unwrap_or_default();
        let (a, b) = xy(SHOOTER, 12., 580. + pull * 37.);
        let (end_x, end) = xy(SHOOTER, 12., 682.);
        c.save().unwrap();
        c.translate(a, b);
        c.rotate((a - end_x).atan2(end - b));
        let width = (xy(SHOOTER + 24., 12., 580.).0 - a).abs();
        self.crop(
            c,
            [789., 1046., 43., 330.],
            [-width / 2., 0., width, (end - b).hypot(end_x - a)],
        );
        c.restore().unwrap();
        if r.shield > 0 {
            let (x, y) = xy(200., 32., 665.);
            glow(c, x, y, 21., 0xff5113);
            star(c, x, y, 8., 0xffed98);
        }
        if r.reactor && r.overdrive > 0 || rig.countdown().is_some() {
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
        for b in &rig.balls {
            let pos = *rig.bodies[b.id].translation();
            if pos.y < 0. || matches!(b.state, Hold::Turret(_)) {
                continue;
            }
            let (x, y) = self.project(pos);
            let radius = (self.project(pos + self.right * RADIUS).0 - x).abs();
            // Soft contact shadow and reflected light follow camera scale.
            c.save().unwrap();
            c.translate(x + 0.22 * radius, y + 0.83 * radius);
            c.scale(radius * 1.42, radius * 0.65);
            let shadow = cairo::RadialGradient::new(0., 0., 0., 0., 0., 1.);
            shadow.add_color_stop_rgba(0., 0., 0., 0., 0.84);
            shadow.add_color_stop_rgba(1., 0., 0., 0., 0.);
            c.set_source(&shadow).unwrap();
            c.arc(0., 0., 1., 0., TAU);
            c.fill().unwrap();
            c.restore().unwrap();
            c.save().unwrap();
            c.arc(x, y, radius, 0., TAU);
            c.clip();
            c.set_source_surface(&img, 0., 0.).unwrap();
            c.paint().unwrap();
            c.restore().unwrap();
        }
        ink(c, 0x120d0a);
        c.rectangle(0., 0., W as f64, 35.);
        c.fill().unwrap();
        ink(c, 0xad632d);
        c.rectangle(0., 34., W as f64, 1.);
        c.fill().unwrap();
        let status = if paused {
            "PAUSED".into()
        } else if rig.over() {
            "R · NEW GAME".into()
        } else if rig.ready() {
            if rig.pull.is_some() {
                format!("POWER {:3}%", (pull * 100.) as u32)
            } else {
                "HOLD SPACE".into()
            }
        } else if rig.aiming() {
            "LEFT TO FIRE".into()
        } else if let Some(n) = rig.countdown() {
            format!("LAUNCH IN {n}")
        } else if r.reactor && r.overdrive > 0 {
            format!("MINE  {}s", r.overdrive.div_ceil(240))
        } else if r.armed() {
            "REACTOR LIT".into()
        } else if r.notice > 0 {
            r.message.into()
        } else if r.pads != 3 {
            if r.stars == 7 {
                format!("MESA PADS {}/2", r.pads.count_ones())
            } else {
                format!("MESA {}/3", r.stars.count_ones())
            }
        } else if r.oil == 0 {
            if r.contacts == 7 {
                "SHOOT MINE".into()
            } else {
                format!("MINE {}/3", r.contacts.count_ones())
            }
        } else if !r.satellite {
            "SATELLITE".into()
        } else {
            "ACCELERATOR".into()
        };
        label(c, 78., 25., 22., &format!("{:08}", r.score), GOLD);
        label(c, 190., 23., 14., &format!("BALL {}/3", rig.turn), 0xffecd0);
        label(c, 260., 23., 15., &format!("×{}", r.multiplier()), GOLD);
        for (i, on) in [r.pads == 3, r.oil > 0, r.satellite]
            .into_iter()
            .enumerate()
        {
            disc(
                c,
                296. + 14. * i as f64,
                17.,
                5.,
                if on { ICE } else { 0x734930 },
            );
        }
        label(
            c,
            424.,
            23.,
            if status.len() > 16 { 12. } else { 14. },
            &status,
            ICE,
        );
        if !audio {
            disc(c, 510., 17., 3., 0xff6033);
        }
    }
}
#[test]
fn render_table() {
    let mut g = Rig::default();
    if std::env::var_os("OUTPOST_LIFT_FRAME").is_some() {
        g.rules.contacts = 7;
        g.balls[0].state = Hold::Free;
        let b = &mut g.bodies[g.balls[0].id];
        b.set_translation(vector![MINE.0, RADIUS, MINE.1], true);
        b.set_enabled(true);
        for _ in 0..TRANSFER + LIFT_TICKS / 2 + 2 {
            g.step();
        }
    }
    let view = View::new(&g, std::env::var_os("OUTPOST_SIDE_FRAME").is_some());
    let img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
    view.draw(&Context::new(&img).unwrap(), &g, false, true);
    if let Ok(path) = std::env::var("OUTPOST_FRAME") {
        img.write_to_png(&mut std::fs::File::create(path).unwrap())
            .unwrap();
    }
}

#[test]
fn header_and_depth_follow_the_live_game() {
    let mut rig = Rig::default();
    let view = View::new(&rig, false);
    let diameter = |z| {
        view.project(vector![222. + RADIUS, RADIUS, z]).0
            - view.project(vector![222. - RADIUS, RADIUS, z]).0
    };
    assert!(diameter(600.) > 1.2 * diameter(-80.));
    for pos in [
        vector![SHOOTER, RADIUS, 565.],
        vector![348., RADIUS, -120.],
        vector![200., RADIUS, 670.],
    ] {
        let (x, y) = view.project(pos);
        assert!((12.0..W as f64 - 12.).contains(&x) && (47.0..H as f64 - 12.).contains(&y));
    }
    let draw = |g: &Rig| {
        let mut img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        view.draw(&Context::new(&img).unwrap(), g, false, true);
        img.data().unwrap().to_vec()
    };
    let first = draw(&rig);
    rig.rules.score = 123456;
    let scored = draw(&rig);
    let edge = 35 * W * 4;
    assert_ne!(first[..edge], scored[..edge]);
    assert_eq!(first[edge..], scored[edge..]);
    rig.pressed[1] = true;
    for _ in 0..15 {
        rig.step();
    }
    let raised = draw(&rig);
    let raw = view.frame(&rig);
    // At full stroke the blade crosses the guide. Its lit top must
    // survive the final compositing pass.
    let (x, y) = view.project((rig.bodies[rig.bats[2]].position() * point![0., 8., 0.]).coords);
    let i = y as usize * W + x as usize;
    assert_ne!(first[4 * i..4 * i + 3], raised[4 * i..4 * i + 3]);
    assert_eq!(raised[4 * i..4 * i + 3], raw[i].to_ne_bytes()[..3]);
}
