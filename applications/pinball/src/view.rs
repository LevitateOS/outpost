//! One depth buffer for all playfield hardware. Camera rays intersect Rapier's
//! live colliders, including ramp bevels, moving blades and airborne balls.
use super::*;
pub const W: usize = 520;
pub const H: usize = 712;
const CENTER_Y: f32 = 363.;
pub struct View {
    art: cairo::ImageSurface,
    mechanical: ImageSurface,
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
            if n.y < 0.56 {
                return brass(local.y);
            }
            if n.y < 0.66 {
                return 0xffbf66;
            }
            return color(
                0xffdfa2,
                0.85 + 0.16 * n.y + grain * 0.022,
                26. * n.y.powi(8),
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
            offset: (0., 0.),
            eye,
            forward,
            right,
            up: right.cross(&forward),
            lens: if side { 640. } else { 1890. },
            depth: vec![],
            base: vec![],
        };
        // The registered finish already includes filtered static detail.
        // Keep the same physical depth pass for both camera positions.
        let mut sums = vec![[0u16; 3]; W * H];
        for offset in [
            (-0.37, -0.12),
            (0.12, -0.37),
            (0.37, 0.12),
            (-0.12, 0.37),
            (0., 0.),
        ] {
            if !side && offset != (0., 0.) {
                continue;
            }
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
            if !side {
                v.depth = depth;
                v.base = v.cabinet();
                break;
            }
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
        // Soft shadows under the three live bats follow both ends of the
        // actual capsule through each stroke, including a held catch.
        for (i, id) in rig.bats.iter().enumerate() {
            let end = |sign: f32| {
                let p = rig.bodies[*id].position() * point![sign * length(i) * 0.5, 0., 0.];
                let (x, y) = self.project(vector![p.x, 0., p.z]);
                vector![x as f32, y as f32]
            };
            let a = end(-1.);
            let b = end(1.);
            let axis = b - a;
            let radius = (axis.norm() / length(i)) * 13.;
            for y in (a.y.min(b.y) - radius) as usize..((a.y.max(b.y) + radius) as usize).min(H) {
                for x in (a.x.min(b.x) - radius) as usize..((a.x.max(b.x) + radius) as usize).min(W)
                {
                    let p = vector![x as f32, y as f32] - a;
                    let t = (p.dot(&axis) / axis.norm_squared()).clamp(0., 1.);
                    let fade = ((p - axis * t).norm() / radius).min(1.);
                    let pixel = &mut pixels[y * W + x];
                    *pixel = color(*pixel, 0.28 + 0.72 * fade * fade, 0.);
                }
            }
        }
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
    // Register the cabinet finish to the player camera. Each scanline has
    // independent landmarks for the silver chute, the two banks and the
    // shooter. Only the material coordinates change. Rays, contacts and
    // ball velocities remain in the same perspective space.
    fn cabinet(&self) -> Vec<u32> {
        let atlas = ImageSurface::create(Format::Rgb24, 875, 1270).unwrap();
        {
            let c = Context::new(&atlas).unwrap();
            c.set_source_surface(&self.mechanical, 0., 0.).unwrap();
            c.paint().unwrap();
            // Clear moving parts and independently mounted devices from
            // the enamel before fitting the surface to the physical rig.
            let patch = |x: f64, y: f64, w: f64, h: f64, u: f64, v: f64| {
                c.save().unwrap();
                c.translate(x, y);
                c.scale(w, h);
                c.arc(0., 0., 1., 0., TAU);
                c.clip();
                Self::detail(&c, &self.mechanical, [u, v, 116., 85.], [-1., -1., 2., 2.]);
                c.restore().unwrap();
            };
            for (x, y) in [(208., 163.), (252., 177.), (298., 163.)] {
                patch(x, y, 21., 21., 354., 451.);
            }
            // The cannon sits at the deck exit. Continue the floor
            // across its old pedestal without covering the front valance.
            patch(266., 214., 44., 19., 354., 451.);
            Self::detail(
                &c,
                &self.mechanical,
                [194., 237., 120., 27.],
                [204., 224., 103., 29.],
            );
            Self::detail(
                &c,
                &self.mechanical,
                [65., 462., 43., 32.],
                [132., 588., 52., 33.],
            );
            // The tower and rotor exchange places on the physical machine.
            c.save().unwrap();
            c.translate(1388., 0.);
            c.scale(-1., 1.);
            Self::detail(
                &c,
                &self.mechanical,
                [558., 24., 272., 298.],
                [558., 24., 272., 298.],
            );
            c.restore().unwrap();
            for (x, y) in [(437., 373.), (494., 330.), (554., 373.)] {
                patch(x, y, 43., 44., 354., 451.);
            }
            Self::detail(
                &c,
                &self.mechanical,
                [406., 36., 31., 56.],
                [582., 31., 36., 61.],
            );
            patch(273., 464., 99., 101., 354., 451.);
            Self::detail(
                &c,
                &self.mechanical,
                [354., 451., 42., 127.],
                [783., 469., 42., 127.],
            );
            patch(505., 605., 50., 80., 354., 451.);
            patch(444., 679., 36., 39., 354., 451.);
            patch(302., 730., 72., 30., 354., 451.);

            patch(212., 697., 69., 17., 354., 451.);
            for (x, y) in [(211., 661.), (644., 738.)] {
                ink(&c, 0x241410);
                c.rectangle(x - 59., y - 34., 121., 56.);
                c.fill().unwrap();
            }
            patch(430., 760., 116., 47., 354., 451.);
            patch(258., 720., 45., 20., 354., 451.);
            patch(504., 555., 32., 20., 354., 451.);
            patch(676., 395., 24., 16., 354., 451.);
            patch(790., 540., 34., 63., 354., 451.);
            c.set_line_cap(cairo::LineCap::Round);
            for (x, u) in [(151., 347.), (688., 493.)] {
                c.move_to(x, 1065.);
                c.line_to(u, 1149.);
                c.set_line_width(60.);
                c.set_source_surface(&self.mechanical, 0., 82.).unwrap();
                c.stroke().unwrap();
            }
            ink(&c, 0x160d09);
            c.rectangle(809., 903., 60., 299.);
            c.fill().unwrap();
        }
        // Interpolate continuously across guide stations. Blend the UVs,
        // never the artwork, to keep small printed stars and rivets sharp.
        let mut uv = vec![(0f32, 0f32); W * H];
        for pair in CABINET.windows(2) {
            let [(top, v0, a), (bottom, v1, b)] = [pair[0], pair[1]];
            for row in top..bottom {
                let t = (row - top) as f32 / (bottom - top) as f32;
                let lerp = |x: f32, y: f32| x + (y - x) * t;
                let mut left = 0f32;
                for i in 1..a.len() {
                    let right = lerp(a[i].0, b[i].0);
                    let u = lerp(a[i - 1].1, b[i - 1].1);
                    let step = (lerp(a[i].1, b[i].1) - u) / (right - left);
                    for x in left.ceil() as usize..right.ceil() as usize {
                        uv[row * W + x] = (u + step * (x as f32 - left), lerp(v0, v1));
                    }
                    left = right;
                }
            }
        }
        let mut pixels = vec![0; W * H];
        atlas
            .with_data(|data| {
                for (i, pixel) in pixels.iter_mut().enumerate().skip(35 * W) {
                    let mut u = 0.;
                    let mut v = 0.;
                    for k in 0..=24 {
                        let j = (i + k * W)
                            .saturating_sub(12 * W)
                            .clamp(35 * W + i % W, (H - 1) * W + i % W);
                        u += uv[j].0;
                        v += uv[j].1;
                    }
                    let (u, v) = (u / 25., v / 25.);
                    let j = v as usize * atlas.stride() as usize + u as usize * 4;
                    let tx = u.fract();
                    let ty = v.fract();
                    let mut rgb = [0; 4];
                    for (k, channel) in rgb[..3].iter_mut().enumerate() {
                        let sample = |offset: usize| {
                            data[offset] as f32 * (1. - tx) + data[offset + 4] as f32 * tx
                        };
                        *channel = (sample(j + k) * (1. - ty)
                            + sample(j + k + atlas.stride() as usize) * ty)
                            as u8;
                    }
                    *pixel = u32::from_ne_bytes(rgb);
                }
            })
            .unwrap();
        let mut img = surface(&pixels);
        let c = Context::new(&img).unwrap();
        // Cut the actual launch lane and rails into the fitted cabinet.
        for right in [false, true] {
            c.save().unwrap();
            let side = if right { 400. } else { 0. };
            let (x0, y0) = self.project(vector![side, 0., -140.]);
            let (x1, y1) = self.project(vector![side, 0., 705.]);
            c.translate(x0, y0);
            c.rotate((x0 - x1).atan2(y1 - y0));
            if !right {
                c.scale(-1., 1.);
            }
            let h = y1 - y0;
            let inset = if right { 41. } else { 0. };
            let start = 1.;
            if right {
                let shade = cairo::LinearGradient::new(0., 0., 41., 0.);
                for (p, v) in [
                    (0., 0.65),
                    (0.035, 0.83),
                    (0.07, 0.09),
                    (0.11, 0.035),
                    (0.5, 0.16),
                    (0.9, 0.035),
                    (1., 0.66),
                ] {
                    shade.add_color_stop_rgb(p, v, v * 0.61, v * 0.33);
                }
                c.set_source(&shade).unwrap();
                c.rectangle(0., start, 41., h - start);
                c.fill().unwrap();
            }
            let w = 92.;
            // Vertical brass molding with recessed lamps.
            let edge = cairo::LinearGradient::new(inset, 0., inset + w, 0.);
            for (p, v) in [
                (0., 0.07),
                (0.03, 0.76),
                (0.045, 1.),
                (0.055, 0.29),
                (0.09, 0.05),
                (0.15, 0.36),
                (0.19, 0.14),
                (0.24, 0.61),
                (0.26, 0.14),
                (0.36, 0.22),
                (0.61, 0.06),
                (0.67, 0.43),
                (0.7, 0.15),
                (1., 0.06),
            ] {
                edge.add_color_stop_rgb(p, v, v * 0.56, v * 0.23);
            }
            c.set_source(&edge).unwrap();
            c.rectangle(inset, -55., w, h + 55.);
            c.fill().unwrap();
            c.save().unwrap();
            c.translate(inset + w, 0.);
            c.scale(-1., 1.);
            Self::detail(
                &c,
                &self.mechanical,
                [0., 0., 39., 454.],
                [0., -55., w - 25., h + 55.],
            );
            c.restore().unwrap();
            for index in 0..8 {
                let y = index as f64 * 74.;
                let x = inset + 15.;
                glow(&c, x, y, 16., 0xf9770a);
                c.save().unwrap();
                c.arc(x, y, 5., 0., TAU);
                c.clip();
                Self::detail(
                    &c,
                    &self.mechanical,
                    [126., 39., 18., 24.],
                    [x - 5., y - 7., 10., 14.],
                );
                c.restore().unwrap();
            }
            c.restore().unwrap();
        }
        Self::detail(
            &c,
            &self.mechanical,
            [0., 1215., 873., 54.],
            [0., 675., 520., 37.],
        );
        self.mount(&c);
        // Machine the exposed thresholds. The moving bank covers them
        // while armed, then drops to reveal the road and track below.
        for (x, z) in [(80., MESA_GATE), (274., CONTACTS[0].1)] {
            let (u, v) = self.project(vector![x, 0., z]);
            let hw = self.project(vector![x + 45., 0., z]).0 - u;
            let src = if z == MESA_GATE {
                [67., 463., 28., 36.]
            } else {
                [662., 670., 68., 40.]
            };
            Self::detail(&c, &self.mechanical, src, [u - hw, v - 18., 2. * hw, 23.]);
            ink(&c, 0x321606);
            c.rectangle(u - hw, v - 2., hw * 2., 4.);
            c.fill().unwrap();
            ink(&c, 0xb36c32);
            c.rectangle(u - hw, v + 2., hw * 2., 1.);
            c.fill().unwrap();
        }
        drop(c);
        img.data()
            .unwrap()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u32::from_ne_bytes(*p))
            .collect()
    }
    fn mount(&self, c: &Context) {
        let xy = |x, y, z| self.project(vector![x, y, z]);
        // Follow the inside wall of the launch orbit, including its
        // turn into the return behind the reactor.
        c.save().unwrap();
        c.set_line_join(cairo::LineJoin::Round);
        c.set_line_cap(cairo::LineCap::Round);
        // Recessed metal between the two lips of the shooter bend.
        let outer = &CABINET_WALL[2..7];
        let start = xy(ORBIT[0].0, RADIUS, 40.);
        c.move_to(start.0, start.1);
        for &(x, z) in ORBIT[1..].iter().chain(outer) {
            let (a, b) = xy(x, RADIUS, z);
            c.line_to(a, b);
        }
        let end = xy(CABINET_WALL[7].0, RADIUS, 40.);
        c.line_to(end.0, end.1);
        c.close_path();
        let steel = cairo::LinearGradient::new(307., 70., 433., 145.);
        for (k, v) in [
            (0., 0.17),
            (0.25, 0.35),
            (0.53, 0.07),
            (0.77, 0.27),
            (1., 0.11),
        ] {
            steel.add_color_stop_rgb(k, v, v * 0.63, v * 0.42);
        }
        c.set_source(&steel).unwrap();
        c.fill().unwrap();
        for (x, z) in [
            (421., -61.),
            (404., -92.),
            (371., -113.),
            (334., -119.),
            (300., -113.),
        ] {
            let (a, b) = xy(x, 12., z);
            glow(c, a, b, 8., 0xf87413);
            disc(c, a, b, 1.6, GOLD);
        }
        for (width, metal) in [(5., 0x381506), (3., 0xd78939), (1., 0xffdf91)] {
            ink(c, metal);
            c.set_line_width(width);
            c.move_to(start.0, start.1);
            for &(x, z) in &ORBIT[1..] {
                let (a, b) = xy(x, 12., z);
                c.line_to(a, b);
            }
            c.stroke().unwrap();
            for &(x, z) in outer {
                let (a, b) = xy(x, 12., z);
                c.line_to(a, b);
            }
            c.line_to(end.0, end.1);
            c.stroke().unwrap();
        }
        c.restore().unwrap();
        let (a, b) = xy(LIFT.0, 0., LIFT.1);
        c.save().unwrap();
        c.translate(a, b);
        for (x, y) in [
            (-24., 0.),
            (-11., -89.),
            (-6., -120.),
            (6., -120.),
            (12., -91.),
            (22., 0.),
        ] {
            c.line_to(x, y);
        }
        c.close_path();
        c.clip();
        Self::detail(
            c,
            &self.mechanical,
            [733., 35., 106., 276.],
            [-24., -121., 47., 125.],
        );
        c.restore().unwrap();
        for (i, (x, y, z)) in JETS.into_iter().enumerate() {
            let (a, b) = xy(x, y + JET_HEIGHT, z);
            let w = (xy(x + jet_radius(i), y + JET_HEIGHT, z).0 - a) * 1.19;
            let h = xy(x, y, z).1 - b;
            c.save().unwrap();
            c.translate(a, b);
            c.scale(w, (h + w * 1.35) / 2.);
            c.set_source_rgba(0., 0., 0., 0.5);
            c.arc(0., 0.71, 1.07, 0., TAU);
            c.fill().unwrap();
            c.arc(0., 0.42, 1.04, 0., TAU);
            c.clip();
            let src = if i < 3 {
                [189., 141., 38., 39.]
            } else {
                [402., 336., 70., 71.]
            };
            Self::detail(c, &self.mechanical, src, [-1.05, -0.62, 2.1, 2.09]);
            c.restore().unwrap();
        }
        let (a, b) = xy(TURRET.0, 31., TURRET.1);
        c.save().unwrap();
        c.translate(a, b);
        c.scale(1., 0.54);
        for (radius, metal) in [
            (21., 0x220f06),
            (19., 0xffbc5c),
            (18., 0x76350c),
            (15., 0xcd8538),
            (14., 0x3a1d10),
        ] {
            disc(c, 0., 0., radius, metal);
        }
        c.restore().unwrap();
        let (u, v) = xy(40., 6., 322.);
        c.save().unwrap();
        c.translate(u, v);
        c.rotate(-0.13);
        Self::detail(
            c,
            &self.mechanical,
            [125., 586., 64., 38.],
            [-19., -10., 38., 20.],
        );
        c.restore().unwrap();
        let (a, b) = xy(SATELLITE.0, 0., SATELLITE.1);
        c.save().unwrap();
        c.translate(a - 11., b + 7.);
        c.scale(0.73, 0.73);
        for (u, v) in [
            (-53., -12.),
            (-47., -40.),
            (-24., -52.),
            (-8., -87.),
            (29., -76.),
            (31., -60.),
            (19., -51.),
            (32., -35.),
            (41., 0.),
            (15., 7.),
        ] {
            c.line_to(u, v);
        }
        c.clip();
        Self::detail(
            c,
            &self.mechanical,
            [181., 370., 183., 185.],
            [-54., -87., 96., 96.],
        );
        c.restore().unwrap();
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
        for sign in [-1f32, 1.] {
            let path = |x: f32, z| xy(200. + sign * (x - 200.), 26., z);
            for (w, k) in [(6., 0x431b0b), (3., 0xe08c38), (1., 0xffdf9e)] {
                ink(c, k);
                c.set_line_width(w);
                for (x, z) in [
                    (41., 468.),
                    (41., 535.),
                    (45., 559.),
                    (62., 589.),
                    (86., 601.),
                ] {
                    let (a, b) = path(x, z);
                    c.line_to(a, b);
                }
                c.stroke().unwrap();
            }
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
    fn stations(&self, c: &Context, g: &Rig) {
        let r = &g.rules;
        let detail = |src, dest| Self::detail(c, &self.mechanical, src, dest);
        let (u, v) = self.project(vector![REACTOR.0, 12., REACTOR.1]);
        self.plane(c, TURBINE.0, 0., TURBINE.1);
        c.scale(1.04, 1.04);
        c.rotate(r.turbine as f64 * 0.17);
        c.arc(0., 0., 28., 0., TAU);
        c.clip();
        detail([613., 177., 103., 103.], [-29., -29., 58., 58.]);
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
            self.plane(c, 214. + i as f32 * 20., 0., 458. + (i * i) as f32 * 2.);
            self.insert(
                c,
                i + 2 < (r.pads.count_ones() + r.stars.count_ones()) as i32,
            );
            c.restore().unwrap();
        }
        for ((sx, sz), last) in SPINNERS.into_iter().zip(r.spinner) {
            self.plane(c, sx, 18., sz);
            c.scale(0.55, 0.55);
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
        for (i, (x, z)) in RETURNS.into_iter().enumerate() {
            self.plane(c, x, 0., z);
            self.insert(c, r.returns & (1 << i) != 0);
            c.restore().unwrap();
        }
        if r.drive > 0 {
            let (a, b) = xy(37., 2., DRIVE_Z);
            glow(c, a, b, 23., ICE);
        }
        let (u, v) = xy(UPPER.0, 19., UPPER.1);
        c.save().unwrap();
        c.arc(u, v, 11., 0., TAU);
        c.clip();
        self.crop(c, [724., 468., 45., 44.], [u - 11., v - 11., 22., 22.]);
        c.restore().unwrap();
        if g.balls.iter().any(|b| matches!(b.state, Hold::Mine(_))) {
            let (a, b) = xy(LIFT.0, 150., LIFT.1);
            glow(c, a, b, 26., 0xff4312);
        }
        self.plane(c, TURRET.0, RADIUS, TURRET.1);
        let dir = aim(g.ticks);
        c.scale(0.83, 0.83);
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
        let end = BARREL as f64 / 0.83;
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
            if r.flash[i] == 0 {
                continue;
            }
            glow(c, u, v, 38., 0xffeb85);
            disc(c, u, v, 7., 0xfffbd7);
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
        for x in PIVOTS {
            let (a, b) = xy(x, 19., HINGE);
            c.save().unwrap();
            c.arc(a, b, 10., 0., TAU);
            c.clip();
            Self::detail(
                c,
                &self.mechanical,
                [127., 1030., 44., 42.],
                [a - 11., b - 10., 22., 21.],
            );
            c.restore().unwrap();
        }
        let pull = rig.pull.unwrap_or_default();
        let (a, b) = xy(SHOOTER, 12., 580. + pull * 37.);
        let (end_x, end) = xy(SHOOTER, 12., 705.);
        c.save().unwrap();
        c.translate(a, b);
        c.rotate((a - end_x).atan2(end - b));
        let width = (xy(SHOOTER + 35., 12., 580.).0 - a).abs();
        Self::detail(
            c,
            &self.mechanical,
            [808., 953., 61., 267.],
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

#[test]
fn registered_finish_keeps_mechanisms_live() {
    assert_eq!(CABINET.first().unwrap().0, 35);
    assert_eq!(CABINET.last().unwrap().0, H);
    for pair in CABINET.windows(2) {
        assert!(pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1);
    }
    for (_, _, row) in CABINET {
        assert_eq!(row[0].0, 0.);
        assert_eq!(row.last().unwrap().0, W as f32);
        assert!(row.windows(2).all(|p| p[0].0 < p[1].0 && p[0].1 < p[1].1));
    }
    let mut g = Rig::default();
    let view = View::new(&g, false);
    let draw = |g: &Rig| {
        let mut img = ImageSurface::create(Format::Rgb24, W as i32, H as i32).unwrap();
        view.draw(&Context::new(&img).unwrap(), g, false, true);
        img.data().unwrap().to_vec()
    };
    let idle = draw(&g);
    g.rules.stars = 7;
    g.rules.contacts = 7;
    g.actuate();
    g.rules.flash.fill(10);
    g.pull = Some(1.);
    let active = draw(&g);
    let changed = |x, h, z| {
        let (a, b) = view.project(vector![x, h, z]);
        let (x, y) = (a as usize, b as usize);
        (y - 6..y + 6)
            .flat_map(|j| (x - 6..x + 6).map(move |i| 4 * (j * W + i)))
            .filter(|&i| idle[i..i + 3] != active[i..i + 3])
            .count()
    };
    for (x, z) in STARS.map(|x| (x, MESA_GATE)).into_iter().chain(CONTACTS) {
        assert!(changed(x, 12., z) > 60, "drop {x} {z}");
    }
    for (x, y, z) in JETS {
        assert!(changed(x, y + JET_HEIGHT, z) > 60, "jet {x} {z}");
    }
    assert!(changed(SHOOTER, 12., 595.) > 60);
    assert_eq!(changed(200., 0., 570.), 0);
}
