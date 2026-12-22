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
}
const DT: f64 = 1.0 / 120.0;
const DUST: usize = 3200;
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
        Self {
            tick: 0,
            bodies,
            dust,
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
            c.set_source_rgba(color.0, color.1, color.2, fade * (0.45 + noise(i) * 0.5));
            c.arc(
                x,
                y,
                (0.45 + noise(i + 2) * 0.65) * scale * (h / 800.0),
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
                normal: V::new(x, -y, z),
                alpha: ((1.0 - rr.sqrt()) * size as f64 * 0.6).min(1.0),
            })
        })
        .collect()
}
// Kilometres and astronomical units from NASA's Planetary Fact Sheet.
// Circular orbits and fixed phases are illustrative; this is not a dated ephemeris.
const AU_KM: f64 = 149_597_870.7;
#[derive(Clone, Copy)]
struct Planet {
    name: &'static str,
    map: usize,
    radius: f64,
    orbit: f64,
    period: f64,
    phase: f64,
    tilt: f64,
}
const PLANETS: [Planet; 8] = [
    Planet {
        name: "Mercury",
        map: 6,
        radius: 2439.5 / AU_KM,
        orbit: 0.387,
        period: 88.0,
        phase: 0.3,
        tilt: 0.0006,
    },
    Planet {
        name: "Venus",
        map: 7,
        radius: 6052.0 / AU_KM,
        orbit: 0.723,
        period: 224.7,
        phase: 1.5,
        tilt: 3.096,
    },
    Planet {
        name: "Earth",
        map: 0,
        radius: 6378.0 / AU_KM,
        orbit: 1.0,
        period: 365.2,
        phase: 2.3,
        tilt: 0.409,
    },
    Planet {
        name: "Mars",
        map: 1,
        radius: 3396.0 / AU_KM,
        orbit: 1.524,
        period: 687.0,
        phase: 3.0,
        tilt: 0.440,
    },
    Planet {
        name: "Jupiter",
        map: 2,
        radius: 71492.0 / AU_KM,
        orbit: 5.204,
        period: 4331.0,
        phase: 4.2,
        tilt: 0.054,
    },
    Planet {
        name: "Saturn",
        map: 3,
        radius: 60268.0 / AU_KM,
        orbit: 9.572,
        period: 10747.0,
        phase: 5.2,
        tilt: 0.466,
    },
    Planet {
        name: "Uranus",
        map: 4,
        radius: 25559.0 / AU_KM,
        orbit: 19.165,
        period: 30589.0,
        phase: 0.9,
        tilt: 1.707,
    },
    Planet {
        name: "Neptune",
        map: 5,
        radius: 24764.0 / AU_KM,
        orbit: 30.181,
        period: 59800.0,
        phase: 2.8,
        tilt: 0.494,
    },
];
fn planet_position(index: usize, time: f64) -> V {
    let p = PLANETS[index];
    let angle = p.phase + time * 2.0 / p.period * TAU;
    V::new(p.orbit * angle.cos(), p.orbit * angle.sin(), 0.0)
}
impl V {
    fn length(self) -> f64 {
        self.dot(self).sqrt()
    }
    fn unit(self) -> Self {
        self.mul(1.0 / self.length().max(1e-15))
    }
    fn cross(self, b: Self) -> Self {
        Self::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    fn lerp(self, b: Self, t: f64) -> Self {
        self.mul(1.0 - t).add(b.mul(t))
    }
}
#[derive(Clone, Copy)]
struct Camera {
    eye: V,
    target: V,
    right: V,
    up: V,
    forward: V,
}
impl Camera {
    fn new(eye: V, target: V) -> Self {
        let forward = target.sub(eye).unit();
        let right = forward.cross(V::new(0.0, 0.0, 1.0)).unit();
        let up = right.cross(forward).unit();
        Self {
            eye,
            target,
            right,
            up,
            forward,
        }
    }
    fn view(self, p: V, w: f64, h: f64) -> Option<(f64, f64, f64)> {
        let d = p.sub(self.eye);
        let depth = d.dot(self.forward);
        if depth <= 1e-10 {
            return None;
        }
        let f = h * 0.95;
        Some((
            w * 0.5 + f * d.dot(self.right) / depth,
            h * 0.5 - f * d.dot(self.up) / depth,
            depth,
        ))
    }
    fn direction(self, x: f64, y: f64) -> V {
        self.forward
            .add(self.right.mul(x))
            .add(self.up.mul(y))
            .unit()
    }
}
fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}
fn close_direction(index: usize, time: f64) -> V {
    let sun = planet_position(index, time).mul(-1.0).unit();
    let tangent = V::new(-sun.y, sun.x, 0.0);
    let angle = 0.55 + (time * 0.025).sin() * 0.20;
    sun.mul(angle.cos())
        .add(tangent.mul(angle.sin()))
        .add(V::new(0.0, 0.0, 0.32))
        .unit()
}
fn solar_camera(time: f64) -> Camera {
    // 24 seconds of close inspection, eight seconds retreat, six transfer,
    // eight approach. Log distance gives fast travel and slow close motion.
    let clock = time + 92.0; // Begin at Earth, then travel in orbital order.
    let index = ((clock / 46.0).floor() as usize) % 8;
    let next = (index + 1) % 8;
    let phase = clock.rem_euclid(46.0);
    let here = planet_position(index, time);
    let there = planet_position(next, time);
    let close = PLANETS[index].radius * if index == 5 { 5.4 } else { 3.4 };
    let next_close = PLANETS[next].radius * if next == 5 { 5.4 } else { 3.4 };
    let overview = index == 3 || index == 7;
    let wide = if overview {
        62.0
    } else {
        (PLANETS[index].orbit * 0.55).max(0.5)
    };
    let next_wide = if overview {
        62.0
    } else {
        (PLANETS[next].orbit * 0.55).max(0.5)
    };
    let overview_dir = V::new(0.25, -0.75, 0.62).unit();
    let dir = close_direction(index, time);
    let next_dir = close_direction(next, time);
    let (target, eye) = if phase < 24.0 {
        (
            here,
            here.add(dir.mul(close * (1.0 + 0.06 * (phase * PI / 24.0).sin()))),
        )
    } else if phase < 32.0 {
        let u = smooth((phase - 24.0) / 8.0);
        let distance = (close.ln() * (1.0 - u) + wide.ln() * u).exp();
        let target = if overview {
            here.lerp(V::default(), u)
        } else {
            here
        };
        let direction = dir
            .lerp(if overview { overview_dir } else { dir }, u)
            .unit();
        (target, target.add(direction.mul(distance)))
    } else if phase < 38.0 {
        let u = smooth((phase - 32.0) / 6.0);
        let start = if overview { V::default() } else { here };
        let target = start.lerp(there, u);
        let direction = (if overview { overview_dir } else { dir })
            .lerp(next_dir, u)
            .unit();
        let distance = wide * (1.0 - u) + next_wide * u;
        (target, target.add(direction.mul(distance)))
    } else {
        let u = smooth((phase - 38.0) / 8.0);
        let distance = (next_wide.ln() * (1.0 - u) + next_close.ln() * u).exp();
        (there, there.add(next_dir.mul(distance)))
    };
    Camera::new(eye, target)
}
const SKY_BYTES: &[u8] = include_bytes!("../../../design/solar/stars_milky_way.png");
const CLOUD_BYTES: &[u8] = include_bytes!("../../../design/solar/earth_clouds.png");
const NIGHT_BYTES: &[u8] = include_bytes!("../../../design/solar/earth_nightmap.png");
const SUN_BYTES: &[u8] = include_bytes!("../../../design/solar/sun.png");
struct SolarAssets {
    maps: Vec<Texture>,
    sky: Texture,
    cloud: Texture,
    night: Texture,
    sun: Texture,
}
impl SolarAssets {
    fn load() -> Result<Self, Error> {
        Ok(Self {
            maps: MAPS
                .iter()
                .map(|b| Texture::load(b))
                .collect::<Result<_, _>>()?,
            sky: Texture::load(SKY_BYTES)?,
            cloud: Texture::load(CLOUD_BYTES)?,
            night: Texture::load(NIGHT_BYTES)?,
            sun: Texture::load(SUN_BYTES)?,
        })
    }
}
fn sky_view(c: &Context, w: f64, h: f64, camera: Camera, sky: &Texture) -> Result<(), Error> {
    let sw = 384;
    let sh = (384.0 * h / w).round() as usize;
    let mut surface = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = surface.stride() as usize;
    {
        let mut data = surface.data().map_err(|_| Error::ReadError)?;
        for y in 0..sh {
            for x in 0..sw {
                let ray = camera.direction(
                    (x as f64 / sw as f64 - 0.5) * w / (h * 0.95),
                    (0.5 - y as f64 / sh as f64) / 0.95,
                );
                // Rotate the galactic backdrop relative to the ecliptic.
                let gy = ray.y * 0.5 - ray.z * 0.866;
                let gz = ray.y * 0.866 + ray.z * 0.5;
                let rgb = sky.sample(
                    gy.atan2(ray.x) / TAU + 0.5,
                    gz.clamp(-1.0, 1.0).asin() / PI + 0.5,
                );
                let offset = y * stride + x * 4;
                data[offset..offset + 4].copy_from_slice(&(0xff000000 | rgb).to_ne_bytes());
            }
        }
    }
    surface.mark_dirty();
    c.save()?;
    c.scale(w / sw as f64, h / sh as f64);
    c.set_source_surface(&surface, 0.0, 0.0)?;
    c.source().set_filter(cairo::Filter::Bilinear);
    c.paint()?;
    c.restore()?;
    // Fixed world-space stellar directions: camera turns, stars do not drift independently.
    for i in 0..1600 {
        let z = noise(i * 3) * 2.0 - 1.0;
        let a = noise(i * 3 + 1) * TAU;
        let rr = (1.0 - z * z).sqrt();
        let direction = V::new(rr * a.cos(), rr * a.sin(), z);
        let Some((x, y, _)) = camera.view(camera.eye.add(direction.mul(100000.0)), w, h) else {
            continue;
        };
        if x < 0.0 || x > w || y < 0.0 || y > h {
            continue;
        }
        let bright = 0.20 + noise(i + 7).powi(3) * 0.75;
        c.set_source_rgba(0.85 + noise(i + 3) * 0.15, 0.88, 1.0, bright);
        c.arc(x, y, 0.4 + noise(i + 5).powi(4) * 0.9, 0.0, TAU);
        c.fill()?;
    }
    Ok(())
}
struct SolarBody {
    p: V,
    radius: f64,
    map: usize,
    tilt: f64,
    spin: f64,
    name: &'static str,
}
fn solar_bodies(time: f64) -> Vec<SolarBody> {
    let mut bodies = PLANETS
        .iter()
        .enumerate()
        .map(|(i, p)| SolarBody {
            p: planet_position(i, time),
            radius: p.radius,
            map: p.map,
            tilt: p.tilt,
            spin: time * if p.map == 2 { 0.006 } else { 0.002 },
            name: p.name,
        })
        .collect::<Vec<_>>();
    // Earth's Moon retains its actual orbital radius and size, not an oversized companion.
    let a = time * 2.0 / 27.3 * TAU + 0.8;
    bodies.push(SolarBody {
        p: planet_position(2, time)
            .add(V::new(a.cos(), a.sin(), 0.089 * a.sin()).mul(384400.0 / AU_KM)),
        radius: 1737.5 / AU_KM,
        map: 8,
        tilt: 0.116,
        spin: time * 2.0 / 27.3,
        name: "Moon",
    });
    bodies.push(SolarBody {
        p: V::default(),
        radius: 695700.0 / AU_KM,
        map: 9,
        tilt: 0.126,
        spin: time * 0.002,
        name: "Sun",
    });
    bodies
}
fn photo_sphere(
    assets: &SolarAssets,
    geometry: &[Option<SpherePixel>],
    size: usize,
    body: &SolarBody,
    camera: Camera,
) -> Result<ImageSurface, Error> {
    let mut image = ImageSurface::create(Format::ARgb32, size as i32, size as i32)?;
    let stride = image.stride() as usize;
    let sunlight = body.p.mul(-1.0).unit();
    let (st, ct) = body.tilt.sin_cos();
    let texture = if body.map == 9 {
        &assets.sun
    } else {
        &assets.maps[body.map]
    };
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        for (i, p) in geometry.iter().enumerate() {
            let Some(p) = p else { continue };
            let n = camera
                .right
                .mul(p.normal.x)
                .add(camera.up.mul(p.normal.y))
                .sub(camera.forward.mul(p.normal.z));
            let ny = n.y * ct + n.z * st;
            let nz = -n.y * st + n.z * ct;
            let u = ny.atan2(n.x) / TAU + 0.5 + body.spin;
            let v = 0.5 - nz.clamp(-1.0, 1.0).asin() / PI;
            let rgb = texture.sample(u, v);
            let diffuse = if body.map == 9 {
                1.0
            } else {
                n.dot(sunlight).max(0.0)
            };
            let shade = 0.012 + 0.988 * diffuse.sqrt();
            let mut color = [
                ((rgb >> 16) & 255) as f64,
                ((rgb >> 8) & 255) as f64,
                (rgb & 255) as f64,
            ];
            if body.map == 0 {
                let cloud = assets.cloud.sample(u + body.spin * 0.07, v);
                let cover = ((cloud & 255) as f64 / 255.0).powf(1.3) * 0.88;
                for channel in &mut color {
                    *channel = *channel * (1.0 - cover) + 242.0 * cover;
                }
                let night = assets.night.sample(u, v);
                let dark = (1.0 - diffuse * 8.0).clamp(0.0, 1.0) * (1.0 - cover);
                for (channel, shift) in color.iter_mut().zip([16, 8, 0]) {
                    *channel = *channel * shade + ((night >> shift) & 255) as f64 * dark * 0.65;
                }
            } else {
                for channel in &mut color {
                    *channel *= shade;
                }
            }
            if body.map == 0 || body.map == 5 {
                let rim = (1.0 - p.normal.z).powi(4) * diffuse.sqrt();
                color[0] += rim * 18.0;
                color[1] += rim * 65.0;
                color[2] += rim * 120.0;
            }
            let pixel = ((p.alpha * 255.0) as u32) << 24
                | ((color[0].min(255.0) * p.alpha) as u32) << 16
                | ((color[1].min(255.0) * p.alpha) as u32) << 8
                | (color[2].min(255.0) * p.alpha) as u32;
            let offset = (i / size) * stride + (i % size) * 4;
            data[offset..offset + 4].copy_from_slice(&pixel.to_ne_bytes());
        }
    }
    image.mark_dirty();
    Ok(image)
}
fn saturn_rings(
    c: &Context,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
    front: bool,
) -> Result<(), Error> {
    let axis = V::new(0.0, body.tilt.sin(), body.tilt.cos());
    let u = V::new(1.0, 0.0, 0.0);
    let v = axis.cross(u);
    let mut start = (-u.dot(cam.forward)).atan2(v.dot(cam.forward));
    let midpoint_depth = u
        .mul((start + PI * 0.5).cos())
        .add(v.mul((start + PI * 0.5).sin()))
        .dot(cam.forward);
    if (midpoint_depth < 0.0) != front {
        start += PI;
    }
    // Filled annular strips share exact depth-plane endpoints. No broken
    // polylines or constant screen-space widths at perspective boundaries.
    for band in 0..128 {
        let ratio = 1.24 + band as f64 * 0.0085;
        if (1.94..2.02).contains(&ratio) {
            continue;
        }
        let brightness = if ratio < 1.52 { 0.24 } else { 0.60 } + noise(band) * 0.15;
        c.set_source_rgba(brightness, brightness * 0.88, brightness * 0.72, 0.88);
        for edge in 0..2 {
            let radius = body.radius * (ratio + if edge == 0 { 0.009 } else { 0.0 });
            for segment in 0..=96 {
                let fraction = if edge == 0 { segment } else { 96 - segment } as f64 / 96.0;
                let angle = start + fraction * PI;
                let p = body
                    .p
                    .add(u.mul(angle.cos() * radius))
                    .add(v.mul(angle.sin() * radius));
                if let Some((x, y, _)) = cam.view(p, w, h) {
                    if edge == 0 && segment == 0 {
                        c.move_to(x, y);
                    } else {
                        c.line_to(x, y);
                    }
                }
            }
        }
        c.close_path();
        c.fill()?;
    }
    Ok(())
}
fn overview_guides(c: &Context, w: f64, h: f64, cam: Camera) -> Result<(), Error> {
    let altitude = cam.eye.sub(cam.target).length();
    let alpha = ((altitude - 0.1) / 3.0).clamp(0.0, 1.0) * 0.16;
    if alpha <= 0.0 {
        return Ok(());
    }
    c.set_source_rgba(0.55, 0.65, 0.72, alpha);
    c.set_line_width(0.6);
    for planet in PLANETS {
        let mut pen = false;
        for segment in 0..=256 {
            let a = segment as f64 / 256.0 * TAU;
            if let Some((x, y, _)) = cam.view(
                V::new(planet.orbit * a.cos(), planet.orbit * a.sin(), 0.0),
                w,
                h,
            ) {
                if x.abs() > w * 8.0 || y.abs() > h * 8.0 {
                    pen = false;
                    continue;
                }
                if pen {
                    c.line_to(x, y);
                } else {
                    c.move_to(x, y);
                    pen = true;
                }
            } else {
                pen = false;
            }
        }
        c.stroke()?;
    }
    Ok(())
}
pub fn draw_solar(c: &Context, w: f64, h: f64, time: f64) -> Result<(), Error> {
    thread_local! {
        static ASSETS:Result<SolarAssets,Error>=SolarAssets::load();
        static BIG:Vec<Option<SpherePixel>>=sphere_geometry(512);
        static MEDIUM:Vec<Option<SpherePixel>>=sphere_geometry(256);
        static SMALL:Vec<Option<SpherePixel>>=sphere_geometry(96);
    }
    ASSETS.with(|assets| {
        BIG.with(|big| {
            MEDIUM.with(|medium| {
                SMALL.with(|small| {
                    let assets = assets.as_ref().map_err(|e| *e)?;
                    let cam = solar_camera(time);
                    sky_view(c, w, h, cam, &assets.sky)?;
                    overview_guides(c, w, h, cam)?;
                    let mut bodies = solar_bodies(time);
                    bodies.sort_by(|a, b| {
                        b.p.sub(cam.eye)
                            .length()
                            .total_cmp(&a.p.sub(cam.eye).length())
                    });
                    for body in bodies {
                        let Some((x, y, depth)) = cam.view(body.p, w, h) else {
                            continue;
                        };
                        let r = h * 0.95 * body.radius / depth;
                        if x + r * 2.4 < 0.0
                            || x - r * 2.4 > w
                            || y + r * 2.4 < 0.0
                            || y - r * 2.4 > h
                        {
                            continue;
                        }
                        if r < 0.8 {
                            // Unresolved bodies remain points; their physical radii are never inflated.
                            c.set_source_rgba(0.9, 0.85, 0.7, 0.8);
                            c.arc(x, y, 0.7, 0.0, TAU);
                            c.fill()?;
                            if cam.eye.sub(cam.target).length() > 0.3
                                && body.map != 8
                                && (body.p.length() > 2.0
                                    || cam.eye.length() < 10.0
                                    || body.map == 9)
                            {
                                c.set_font_size(11.0);
                                c.move_to(x + 5.0, y - 5.0);
                                c.show_text(body.name)?;
                            }
                            continue;
                        }
                        let (geo, size) = if r > 110.0 {
                            (big, 512)
                        } else if r > 40.0 {
                            (medium, 256)
                        } else {
                            (small, 96)
                        };
                        let image = photo_sphere(assets, geo, size, &body, cam)?;
                        if body.map == 3 {
                            saturn_rings(c, &body, cam, w, h, false)?;
                        }
                        if body.map == 9 {
                            glow(c, x, y, (r * 5.0).max(12.0), (1.0, 0.80, 0.45), 0.6)?;
                        }
                        c.save()?;
                        c.translate(x, y);
                        c.scale(2.0 * r / size as f64, 2.0 * r / size as f64);
                        c.set_source_surface(&image, -(size as f64) * 0.5, -(size as f64) * 0.5)?;
                        c.source().set_filter(cairo::Filter::Bilinear);
                        c.paint()?;
                        c.restore()?;
                        if body.map == 3 {
                            saturn_rings(c, &body, cam, w, h, true)?;
                        }
                    }
                    Ok(())
                })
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
    fn solar_scale_and_camera_remain_consistent() {
        assert!((PLANETS[4].radius / PLANETS[2].radius - 11.209).abs() < 0.01);
        assert_eq!(PLANETS[2].orbit, 1.0);
        for second in 0..3680 {
            let t = second as f64 / 10.0;
            let camera = solar_camera(t);
            assert!(camera.eye.length().is_finite());
            assert!((camera.forward.length() - 1.0).abs() < 1e-9);
            for body in solar_bodies(t) {
                assert!(camera.eye.sub(body.p).length() > body.radius);
            }
        }
        for boundary in [24.0, 32.0, 38.0, 46.0, 70.0, 78.0, 84.0, 92.0] {
            let before = solar_camera(boundary - 0.000001);
            let after = solar_camera(boundary + 0.000001);
            assert!(before.eye.sub(after.eye).length() < 0.0001);
            assert!(before.forward.sub(after.forward).length() < 0.0001);
        }
        assert!(solar_camera(78.0).eye.length() > 60.0);
    }
    #[test]
    fn planets_are_opaque_inside_and_transparent_outside() {
        let assets = SolarAssets::load().unwrap();
        let geo = sphere_geometry(96);
        let bodies = solar_bodies(0.0);
        let body = &bodies[2];
        let mut image = photo_sphere(&assets, &geo, 96, body, solar_camera(0.0)).unwrap();
        let stride = image.stride() as usize;
        let data = image.data().unwrap();
        assert_eq!(data[3], 0);
        assert_eq!(data[48 * stride + 48 * 4 + 3], 255);
        assert!(MAPS.iter().all(|bytes| Texture::load(bytes).is_ok()));
    }
}
