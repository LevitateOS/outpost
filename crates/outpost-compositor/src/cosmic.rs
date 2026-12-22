//! CPU-only solar travel and softened Newtonian gravity, shared by previews and output.
use cairo::{Context, Error, Format, ImageSurface};
use std::{
    cell::RefCell,
    f64::consts::{PI, TAU},
};

#[derive(Clone, Copy, Debug, Default)]
struct V {
    x: f64,
    y: f64,
    z: f64,
}
impl V {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
    fn mul(self, k: f64) -> Self {
        Self::new(self.x * k, self.y * k, self.z * k)
    }
    fn dot(self, b: Self) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
}
fn noise(i: usize) -> f64 {
    ((i as f64 * 127.1 + 19.7).sin() * 43758.5453).fract().abs()
}
fn stars(c: &Context, w: f64, h: f64, t: f64) -> Result<(), Error> {
    c.set_source_rgb(0.003, 0.006, 0.012);
    c.paint()?;
    for i in 0..700 {
        let x = (noise(i * 3) * w - t * (0.15 + noise(i + 3) * 0.3)).rem_euclid(w);
        let y = (noise(i * 3 + 1) * h + (t * 0.015).sin() * 8.0).rem_euclid(h);
        let bright = 0.14 + noise(i * 3 + 2).powi(4) * 0.72;
        c.set_source_rgba(0.78 + noise(i + 11) * 0.22, 0.85, 1.0, bright);
        c.arc(x, y, 0.35 + noise(i + 21).powi(5) * 1.1, 0.0, TAU);
        c.fill()?;
    }
    Ok(())
}
fn glow(
    c: &Context,
    x: f64,
    y: f64,
    r: f64,
    color: (f64, f64, f64),
    alpha: f64,
) -> Result<(), Error> {
    let g = cairo::RadialGradient::new(x, y, 0.0, x, y, r);
    g.add_color_stop_rgba(0.0, color.0, color.1, color.2, alpha);
    g.add_color_stop_rgba(0.12, color.0, color.1, color.2, alpha * 0.65);
    g.add_color_stop_rgba(0.45, color.0, color.1, color.2, alpha * 0.12);
    g.add_color_stop_rgba(1.0, color.0, color.1, color.2, 0.0);
    c.set_source(&g)?;
    c.arc(x, y, r, 0.0, TAU);
    c.fill()
}

#[derive(Clone, Copy)]
struct Body {
    p: V,
    v: V,
    mass: f64,
}
struct Gravity {
    tick: usize,
    bodies: [Body; 3],
    dust: Vec<Body>,
    history: Vec<Vec<V>>,
}
const DT: f64 = 1.0 / 120.0;
const DUST: usize = 640;
fn acceleration(p: V, bodies: &[Body], exclude: Option<usize>) -> V {
    let mut a = V::default();
    for (i, b) in bodies.iter().enumerate() {
        if exclude == Some(i) {
            continue;
        }
        let d = b.p.sub(p);
        let r2 = d.dot(d) + 0.025;
        a = a.add(d.mul(b.mass / (r2 * r2.sqrt())));
    }
    a
}
impl Gravity {
    fn new() -> Self {
        let mut bodies = [
            Body {
                p: V::new(-0.95, 0.0, 0.0),
                v: V::new(0.0, -0.51, 0.0),
                mass: 1.0,
            },
            Body {
                p: V::new(0.95, 0.0, 0.0),
                v: V::new(0.0, 0.51, 0.0),
                mass: 1.0,
            },
            Body {
                p: V::new(0.0, 3.4, 0.2),
                v: V::new(-0.68, 0.0, 0.025),
                mass: 0.12,
            },
        ];
        let mass = bodies.iter().map(|b| b.mass).sum::<f64>();
        let momentum = bodies
            .iter()
            .fold(V::default(), |v, b| v.add(b.v.mul(b.mass)))
            .mul(1.0 / mass);
        for b in &mut bodies {
            b.v = b.v.sub(momentum);
        }
        let dust = (0..DUST)
            .map(|i| {
                let host = bodies[i % 2];
                let r = 0.22 + noise(i + 4) * 0.72;
                let angle = noise(i + 9) * TAU;
                let speed = (host.mass / r).sqrt() * 0.82;
                Body {
                    p: host.p.add(V::new(
                        r * angle.cos(),
                        r * angle.sin(),
                        (noise(i + 12) - 0.5) * 0.12,
                    )),
                    v: host
                        .v
                        .add(V::new(-angle.sin() * speed, angle.cos() * speed, 0.0)),
                    mass: 0.0,
                }
            })
            .collect::<Vec<_>>();
        let history = vec![dust.iter().map(|b| b.p).collect(); 16];
        Self {
            tick: 0,
            bodies,
            dust,
            history,
        }
    }
    fn step(&mut self) {
        // Kick-drift-kick (leapfrog): symmetric mutual forces, fixed timestep.
        let old = self.bodies;
        for (i, b) in self.bodies.iter_mut().enumerate() {
            b.v = b.v.add(acceleration(b.p, &old, Some(i)).mul(DT * 0.5));
            b.p = b.p.add(b.v.mul(DT));
        }
        for b in &mut self.dust {
            b.v = b.v.add(acceleration(b.p, &old, None).mul(DT * 0.5));
            b.p = b.p.add(b.v.mul(DT));
            b.v = b.v.add(acceleration(b.p, &self.bodies, None).mul(DT * 0.5));
        }
        let next = self.bodies;
        for (i, b) in self.bodies.iter_mut().enumerate() {
            b.v = b.v.add(acceleration(b.p, &next, Some(i)).mul(DT * 0.5));
        }
        self.tick += 1;
        if self.tick.is_multiple_of(6) {
            self.history.rotate_left(1);
            for (p, b) in self.history.last_mut().unwrap().iter_mut().zip(&self.dust) {
                *p = b.p;
            }
        }
    }
    fn seek(&mut self, t: f64) {
        let target = (t / DT).floor() as usize;
        if target < self.tick {
            *self = Self::new();
        }
        while self.tick < target {
            self.step();
        }
    }
}
fn project(p: V, w: f64, h: f64, t: f64) -> (f64, f64, f64) {
    let angle = t * 0.035;
    let tilt = 0.65 + (t * 0.025).sin() * 0.16;
    let x = p.x * angle.cos() - p.y * angle.sin();
    let y = p.x * angle.sin() + p.y * angle.cos();
    let z = y * tilt.sin() + p.z * tilt.cos();
    let y = y * tilt.cos() - p.z * tilt.sin();
    let scale = 5.0 / (5.0 + z * 0.18).max(1.0);
    (
        w * 0.5 + x * h * 0.16 * scale,
        h * 0.5 + y * h * 0.16 * scale,
        scale,
    )
}
pub fn draw_gravity(c: &Context, w: f64, h: f64, time: f64) -> Result<(), Error> {
    thread_local! {static STATE:RefCell<Gravity>=RefCell::new(Gravity::new());}
    let t = time.rem_euclid(180.0);
    stars(c, w, h, time)?;
    // A short fade hides the intentionally bounded simulation reseed.
    let fade = if time < 1.0 {
        1.0
    } else {
        (t / 1.5).min((180.0 - t) / 1.5).clamp(0.0, 1.0)
    };
    STATE.with(|state| {
        let mut g = state.borrow_mut();
        g.seek(t);
        let fraction = t / DT - g.tick as f64;
        for (i, b) in g.dust.iter().enumerate() {
            let color = if i % 2 == 0 {
                (1.0, 0.48, 0.13)
            } else {
                (1.0, 0.76, 0.35)
            };
            let p = b.p.add(b.v.mul(fraction * DT));
            let (x, y, scale) = project(p, w, h, t);
            if x < -100.0 || x > w + 100.0 || y < -100.0 || y > h + 100.0 {
                continue;
            }
            c.new_path();
            for (j, snapshot) in g.history.iter().enumerate() {
                let (tx, ty, _) = project(snapshot[i], w, h, t);
                if j == 0 {
                    c.move_to(tx, ty);
                } else {
                    c.line_to(tx, ty);
                }
            }
            c.line_to(x, y);
            c.set_source_rgba(color.0, color.1, color.2, fade * 0.12);
            c.set_line_width((h / 800.0) * 0.8 * scale);
            c.stroke()?;
            c.set_source_rgba(color.0, color.1, color.2, fade * (0.45 + noise(i) * 0.5));
            c.arc(
                x,
                y,
                (0.6 + noise(i + 2) * 0.65) * scale * (h / 800.0),
                0.0,
                TAU,
            );
            c.fill()?;
        }
        for (i, b) in g.bodies.iter().enumerate() {
            let p = b.p.add(b.v.mul(fraction * DT));
            let (x, y, scale) = project(p, w, h, t);
            let color = if i == 2 {
                (0.45, 0.78, 1.0)
            } else {
                (1.0, 0.60, 0.20)
            };
            let r = h * 0.065 * b.mass.sqrt() * scale;
            glow(c, x, y, r, color, fade * 0.95)?;
            c.set_source_rgba(1.0, 0.91, 0.67, fade);
            c.arc(x, y, (r * 0.08).max(1.0), 0.0, TAU);
            c.fill()?;
        }
        Ok(())
    })
}

struct Texture {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
}
impl Texture {
    fn load(bytes: &[u8]) -> Result<Self, Error> {
        let image = ImageSurface::create_from_png(&mut std::io::Cursor::new(bytes))
            .map_err(|_| Error::ReadError)?;
        let width = image.width() as usize;
        let height = image.height() as usize;
        let stride = image.stride() as usize;
        let mut pixels = vec![0; width * height];
        image
            .with_data(|data| {
                for y in 0..height {
                    for x in 0..width {
                        let offset = y * stride + x * 4;
                        pixels[y * width + x] =
                            u32::from_ne_bytes(data[offset..offset + 4].try_into().unwrap());
                    }
                }
            })
            .map_err(|_| Error::ReadError)?;
        Ok(Self {
            pixels,
            width,
            height,
        })
    }
    fn sample(&self, u: f64, v: f64) -> u32 {
        let fx = u.rem_euclid(1.0) * self.width as f64;
        let fy = v.clamp(0.0, 0.999999) * (self.height - 1) as f64;
        let x = fx as usize % self.width;
        let y = fy as usize;
        let dx = fx.fract();
        let dy = fy.fract();
        let pixels = [
            self.pixels[y * self.width + x],
            self.pixels[y * self.width + (x + 1) % self.width],
            self.pixels[(y + 1).min(self.height - 1) * self.width + x],
            self.pixels[(y + 1).min(self.height - 1) * self.width + (x + 1) % self.width],
        ];
        let weights = [
            (1.0 - dx) * (1.0 - dy),
            dx * (1.0 - dy),
            (1.0 - dx) * dy,
            dx * dy,
        ];
        let mut rgb = 0;
        for shift in [0, 8, 16] {
            let channel = pixels
                .iter()
                .zip(weights)
                .map(|(p, w)| ((p >> shift) & 255) as f64 * w)
                .sum::<f64>();
            rgb |= (channel as u32) << shift;
        }
        rgb
    }
}
const MAPS: [&[u8]; 9] = [
    include_bytes!("../../../design/solar/earth.png"),
    include_bytes!("../../../design/solar/mars.png"),
    include_bytes!("../../../design/solar/jupiter.png"),
    include_bytes!("../../../design/solar/saturn.png"),
    include_bytes!("../../../design/solar/uranus.png"),
    include_bytes!("../../../design/solar/neptune.png"),
    include_bytes!("../../../design/solar/mercury.png"),
    include_bytes!("../../../design/solar/venus_atmosphere.png"),
    include_bytes!("../../../design/solar/moon.png"),
];
// Cached sphere geometry avoids trigonometry for every pixel on every frame.
#[derive(Clone, Copy)]
struct SpherePixel {
    u: f64,
    v: f64,
    normal: V,
    alpha: f64,
}
fn sphere_geometry(size: usize) -> Vec<Option<SpherePixel>> {
    (0..size * size)
        .map(|i| {
            let x = (i % size) as f64 * 2.0 / (size - 1) as f64 - 1.0;
            let y = (i / size) as f64 * 2.0 / (size - 1) as f64 - 1.0;
            let rr = x * x + y * y;
            if rr >= 1.0 {
                return None;
            }
            let z = (1.0 - rr).sqrt();
            Some(SpherePixel {
                u: x.atan2(z) / TAU + 0.5,
                v: y.asin() / PI + 0.5,
                normal: V::new(x, -y, z),
                alpha: ((1.0 - rr.sqrt()) * size as f64 * 0.6).min(1.0),
            })
        })
        .collect()
}
fn planet_surface(
    texture: &Texture,
    geometry: &[Option<SpherePixel>],
    size: usize,
    rotation: f64,
    light: V,
    atmosphere: bool,
) -> Result<ImageSurface, Error> {
    let mut image = ImageSurface::create(Format::ARgb32, size as i32, size as i32)?;
    let stride = image.stride() as usize;
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        for (i, sample) in geometry.iter().enumerate() {
            let Some(p) = sample else { continue };
            let rgb = texture.sample(p.u + rotation, p.v);
            let diffuse = p.normal.dot(light).max(0.0);
            let shade = 0.025 + 0.975 * diffuse;
            let rim = if atmosphere {
                (1.0 - p.normal.z).powi(4) * diffuse * 0.45
            } else {
                0.0
            };
            let r = (((rgb >> 16) & 255) as f64 * shade + rim * 28.0) * p.alpha;
            let g = (((rgb >> 8) & 255) as f64 * shade + rim * 100.0) * p.alpha;
            let b = ((rgb & 255) as f64 * shade + rim * 170.0) * p.alpha;
            let pixel = ((p.alpha * 255.0) as u32) << 24
                | (r.min(255.0) as u32) << 16
                | (g.min(255.0) as u32) << 8
                | b.min(255.0) as u32;
            let offset = (i / size) * stride + (i % size) * 4;
            data[offset..offset + 4].copy_from_slice(&pixel.to_ne_bytes());
        }
    }
    image.mark_dirty();
    Ok(image)
}
fn rings(c: &Context, r: f64, front: bool, t: f64) -> Result<(), Error> {
    c.save()?;
    c.rotate(-0.30 + (t * 0.025).sin() * 0.08);
    c.scale(1.0, 0.34);
    for i in 0..72 {
        let radius = r * (1.30 + i as f64 * 0.013);
        if (26..32).contains(&i) {
            continue;
        }
        let alpha = 0.20 + noise(i + 3) * 0.34;
        c.set_source_rgba(0.78, 0.68, 0.49, alpha);
        c.set_line_width(r * 0.014);
        if front {
            c.arc(0.0, 0.0, radius, 0.0, PI);
        } else {
            c.arc(0.0, 0.0, radius, PI, TAU);
        }
        c.stroke()?;
    }
    c.restore()
}
pub fn draw_solar(c: &Context, w: f64, h: f64, time: f64) -> Result<(), Error> {
    thread_local! {
        static TEXTURES:Result<Vec<Texture>,Error>=MAPS.iter().map(|b|Texture::load(b)).collect();
        static GEOMETRY:Vec<Option<SpherePixel>>=sphere_geometry(384);
        static MOON_GEOMETRY:Vec<Option<SpherePixel>>=sphere_geometry(96);
    }
    stars(c, w, h, time)?;
    TEXTURES.with(|textures| {
        GEOMETRY.with(|geometry| {
            MOON_GEOMETRY.with(|moon_geometry| {
                let textures = textures.as_ref().map_err(|e| *e)?;
                let travel = time + 16.0;
                let visit = (travel / 36.0).floor() as usize;
                // Overlapping flybys keep the journey continuous without slide cuts.
                for offset in [-1_i32, 0, 1] {
                    let sequence = visit as i64 + i64::from(offset);
                    let index = sequence.rem_euclid(8) as usize;
                    let u = (travel - sequence as f64 * 36.0) / 36.0;
                    if !(-0.18..=1.18).contains(&u) {
                        continue;
                    }
                    let fade = ((u + 0.18) / 0.18).min((1.18 - u) / 0.18).clamp(0.0, 1.0);
                    let distance = 1.0 + ((u - 0.5) * 4.5).powi(2);
                    let r = h * (if index == 3 { 0.28 } else { 0.37 }) / distance;
                    let side = if index.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let x = w * (0.50 + side * (u - 0.5) * 0.70);
                    let y = h * (0.49 + (u * PI).sin() * 0.06 * side);
                    let light = V::new(-0.65, 0.30, 0.70);
                    let image = planet_surface(
                        &textures[index],
                        geometry,
                        384,
                        time * (if index == 2 { 0.012 } else { 0.004 }) + index as f64 * 0.17,
                        light,
                        index == 0 || index == 5,
                    )?;
                    // Render far moons before the opaque planet, near moons after it.
                    // This gives continuous limb occlusion rather than hiding a whole moon.
                    let angle = time * 0.055 + index as f64;
                    let moon = if index == 0 || index == 2 || index == 3 {
                        Some(planet_surface(
                            &textures[8],
                            moon_geometry,
                            96,
                            time * 0.002,
                            light,
                            false,
                        )?)
                    } else {
                        None
                    };
                    let draw_moon = || -> Result<(), Error> {
                        if let Some(moon) = &moon {
                            let mr = r * if index == 0 { 0.20 } else { 0.075 };
                            c.save()?;
                            c.translate(x + angle.cos() * r * 1.65, y + angle.sin() * r * 0.56);
                            c.scale(mr / 48.0, mr / 48.0);
                            c.set_source_surface(moon, -48.0, -48.0)?;
                            c.source().set_filter(cairo::Filter::Bilinear);
                            c.paint_with_alpha(fade)?;
                            c.restore()?;
                        }
                        Ok(())
                    };
                    if angle.sin() <= 0.0 {
                        draw_moon()?;
                    }
                    c.save()?;
                    c.translate(x, y);
                    c.push_group();
                    if index == 3 {
                        rings(c, r, false, time)?;
                    }
                    if index == 0 || index == 5 {
                        glow(c, 0.0, 0.0, r * 1.065, (0.12, 0.36, 0.65), 0.12)?;
                    }
                    c.save()?;
                    c.scale(2.0 * r / 384.0, 2.0 * r / 384.0);
                    c.set_source_surface(&image, -192.0, -192.0)?;
                    c.source().set_filter(cairo::Filter::Bilinear);
                    c.paint()?;
                    c.restore()?;
                    if index == 3 {
                        rings(c, r, true, time)?;
                    }
                    c.pop_group_to_source()?;
                    c.paint_with_alpha(fade)?;
                    c.restore()?;
                    if angle.sin() > 0.0 {
                        draw_moon()?;
                    }
                }
                Ok(())
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gravity_is_mutual_stable_and_reproducible() {
        let mut a = Gravity::new();
        let initial = a.bodies;
        a.seek(60.0);
        let mut b = Gravity::new();
        b.seek(60.0);
        for (x, y) in a.bodies.iter().zip(&b.bodies) {
            assert_eq!(x.p.x, y.p.x);
            assert!(x.p.dot(x.p) < 100.0);
        }
        let momentum = a
            .bodies
            .iter()
            .fold(V::default(), |v, b| v.add(b.v.mul(b.mass)));
        assert!(momentum.dot(momentum) < 1e-20);
        assert!((a.bodies[0].p.x - initial[0].p.x).abs() > 0.1);
        assert!(a.dust.iter().all(|b| b.p.dot(b.p).is_finite()));
        for time in [90.0, 120.0, 179.0] {
            a.seek(time);
            assert!(a.bodies.iter().all(|b| b.p.dot(b.p) < 100.0));
            assert!(a.dust.iter().filter(|b| b.p.dot(b.p) < 36.0).count() > 150);
        }
        a.seek(8.0);
        b = Gravity::new();
        b.seek(8.0);
        assert_eq!(a.dust[10].p.x, b.dust[10].p.x);
    }
    #[test]
    fn gravity_force_is_attractive_and_softened() {
        let b = Body {
            p: V::default(),
            v: V::default(),
            mass: 1.0,
        };
        assert!(acceleration(V::new(1.0, 0.0, 0.0), &[b], None).x < 0.0);
        assert_eq!(
            acceleration(b.p, &[b], None).dot(V::new(1.0, 1.0, 1.0)),
            0.0
        );
    }
    #[test]
    fn planets_are_opaque_inside_and_transparent_outside() {
        let tex = Texture::load(MAPS[0]).unwrap();
        let geo = sphere_geometry(96);
        let mut image = planet_surface(&tex, &geo, 96, 0.0, V::new(-0.65, 0.3, 0.7), true).unwrap();
        let stride = image.stride() as usize;
        let data = image.data().unwrap();
        assert_eq!(data[3], 0);
        assert_eq!(data[48 * stride + 48 * 4 + 3], 255);
        assert!(MAPS.iter().all(|bytes| Texture::load(bytes).is_ok()));
    }
}
