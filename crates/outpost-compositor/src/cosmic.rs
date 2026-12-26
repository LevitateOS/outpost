//! Solar travel and softened Newtonian gravity, shared by previews and output.
use cairo::{Context, Error, Format, ImageSurface};
#[path = "solar_ephemeris.rs"]
mod ephemeris;
#[path = "solar_gpu.rs"]
mod gpu;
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
// Bounded angular approximation for CPU texture projection. Maximum error
// is tested against libm; below a fifth of a texel in our 4096-wide maps.
fn texture_atan2(y: f64, x: f64) -> f64 {
    let ax = x.abs();
    let ay = y.abs();
    let a = ax.min(ay) / ax.max(ay).max(1e-30);
    let square = a * a;
    let mut angle = ((-0.0464964749 * square + 0.15931422) * square - 0.327622764) * square * a + a;
    if ay > ax {
        angle = PI * 0.5 - angle;
    }
    if x < 0.0 {
        angle = PI - angle;
    }
    if y < 0.0 { -angle } else { angle }
}
fn texture_asin(value: f64) -> f64 {
    let value = value.clamp(-1.0, 1.0);
    texture_atan2(value, (1.0 - value * value).sqrt())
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
            rgb |= (channel.round() as u32) << shift;
        }
        rgb
    }
}
// Area-filtered texture levels suppress undersampling shimmer on small spheres.
struct SurfaceTexture {
    levels: Vec<Texture>,
}
impl SurfaceTexture {
    fn new(source: Texture) -> Self {
        let mut levels = vec![source];
        while levels.last().unwrap().width > 32 && levels.last().unwrap().height > 2 {
            let source = levels.last().unwrap();
            let width = source.width / 2;
            let height = source.height / 2;
            let mut pixels = Vec::with_capacity(width * height);
            for y in 0..height {
                for x in 0..width {
                    let samples = [
                        source.pixels[2 * y * source.width + 2 * x],
                        source.pixels[2 * y * source.width + 2 * x + 1],
                        source.pixels[(2 * y + 1) * source.width + 2 * x],
                        source.pixels[(2 * y + 1) * source.width + 2 * x + 1],
                    ];
                    let mut rgb = 0;
                    for shift in [0, 8, 16] {
                        rgb |=
                            (samples.iter().map(|p| (p >> shift) & 255).sum::<u32>() / 4) << shift;
                    }
                    pixels.push(rgb);
                }
            }
            levels.push(Texture {
                pixels,
                width,
                height,
            });
        }
        Self { levels }
    }
    fn lod(&self, diameter: usize) -> f64 {
        (self.levels[0].width as f64 / (PI * diameter as f64))
            .log2()
            .clamp(0.0, (self.levels.len() - 1) as f64)
    }
    fn sample(&self, u: f64, v: f64, lod: f64) -> u32 {
        let low = lod.floor() as usize;
        let high = (low + 1).min(self.levels.len() - 1);
        let a = self.levels[low].sample(u, v);
        if lod.fract() == 0.0 {
            return a;
        }
        let b = self.levels[high].sample(u, v);
        let mut rgb = 0;
        for shift in [0, 8, 16] {
            let value = ((a >> shift) & 255) as f64 * (1.0 - lod.fract())
                + ((b >> shift) & 255) as f64 * lod.fract();
            rgb |= (value.round() as u32) << shift;
        }
        rgb
    }
}
// Prefilter the dense radial bands once, avoiding moire and shimmer as the
// ring plane changes angle. Preserve premultiplied alpha, including clear gaps.
fn ring_profile(bytes: &[u8]) -> Result<Texture, Error> {
    let source = Texture::load(bytes)?;
    let width = 256;
    let mut pixels = Vec::with_capacity(width);
    for x in 0..width {
        let start = x * source.width / width;
        let end = ((x + 1) * source.width / width).max(start + 1);
        let mut pixel = 0;
        for shift in [0, 8, 16, 24] {
            let sum = (start..end)
                .map(|column| {
                    (source.pixels[source.height / 2 * source.width + column] >> shift) & 255
                })
                .sum::<u32>();
            pixel |= (sum / (end - start) as u32) << shift;
        }
        pixels.push(pixel);
    }
    Ok(Texture {
        pixels,
        width,
        height: 1,
    })
}
const MAPS: [&[u8]; 28] = [
    include_bytes!("../../../design/solar/earth.png"),
    include_bytes!("../../../design/solar/mars.png"),
    include_bytes!("../../../design/solar/jupiter.png"),
    include_bytes!("../../../design/solar/saturn.png"),
    include_bytes!("../../../design/solar/uranus.png"),
    include_bytes!("../../../design/solar/neptune.png"),
    include_bytes!("../../../design/solar/mercury.png"),
    include_bytes!("../../../design/solar/venus_atmosphere.png"),
    include_bytes!("../../../design/solar/moon.png"),
    include_bytes!("../../../design/solar/europa.png"),
    include_bytes!("../../../design/solar/enceladus.png"),
    include_bytes!("../../../design/solar/ganymede.png"),
    include_bytes!("../../../design/solar/io.png"),
    include_bytes!("../../../design/solar/callisto.png"),
    include_bytes!("../../../design/solar/mimas.png"),
    include_bytes!("../../../design/solar/tethys.png"),
    include_bytes!("../../../design/solar/dione.png"),
    include_bytes!("../../../design/solar/rhea.png"),
    include_bytes!("../../../design/solar/iapetus.png"),
    include_bytes!("../../../design/solar/miranda.png"),
    include_bytes!("../../../design/solar/ariel.png"),
    include_bytes!("../../../design/solar/umbriel.png"),
    include_bytes!("../../../design/solar/titania.png"),
    include_bytes!("../../../design/solar/oberon.png"),
    include_bytes!("../../../design/solar/triton.png"),
    include_bytes!("../../../design/solar/phobos.png"),
    include_bytes!("../../../design/solar/deimos.png"),
    include_bytes!("../../../design/solar/titan.png"),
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
            let x = ((i % size) as f64 + 0.5) * 2.0 / size as f64 - 1.0;
            let y = ((i / size) as f64 + 0.5) * 2.0 / size as f64 - 1.0;
            let radius = x.hypot(y);
            let alpha = if (radius - 1.0).abs() < 2.0 / size as f64 {
                let mut covered = 0;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let dx = x + ((sx as f64 + 0.5) / 4.0 - 0.5) * 2.0 / size as f64;
                        let dy = y + ((sy as f64 + 0.5) / 4.0 - 0.5) * 2.0 / size as f64;
                        covered += usize::from(dx * dx + dy * dy < 1.0);
                    }
                }
                covered as f64 / 16.0
            } else {
                f64::from(radius < 1.0)
            };
            if alpha == 0.0 {
                return None;
            }
            // Boundary samples outside the disc shade at its tangent; alpha
            // represents covered subpixels, never an enlarged opaque silhouette.
            let scale = radius.max(1.0);
            let x = x / scale;
            let y = y / scale;
            Some(SpherePixel {
                normal: V::new(x, -y, (1.0 - x * x - y * y).max(0.0).sqrt()),
                alpha,
            })
        })
        .collect()
}
// Kilometres and astronomical units from NASA's Planetary Fact Sheet.
// Real body sizes and orbital distances; moon phases remain illustrative.
const AU_KM: f64 = 149_597_870.7;
// No cinematic enlargement or orbital compression.
const BODY_SCALE: f64 = 1.0;
const MOON_SYSTEM_SCALE: f64 = BODY_SCALE;
#[derive(Clone, Copy)]
struct Planet {
    map: usize,
    radius: f64,
    tilt: f64,
}
const PLANETS: [Planet; 8] = [
    Planet {
        map: 6,
        radius: 2439.5 / AU_KM * BODY_SCALE,
        tilt: 0.0006,
    },
    Planet {
        map: 7,
        radius: 6052.0 / AU_KM * BODY_SCALE,
        tilt: 3.096,
    },
    Planet {
        map: 0,
        radius: 6378.0 / AU_KM * BODY_SCALE,
        tilt: -23.43928 * PI / 180.0,
    },
    Planet {
        map: 1,
        radius: 3396.0 / AU_KM * BODY_SCALE,
        tilt: 0.440,
    },
    Planet {
        map: 2,
        radius: 71492.0 / AU_KM * BODY_SCALE,
        tilt: 0.054,
    },
    Planet {
        map: 3,
        radius: 60268.0 / AU_KM * BODY_SCALE,
        tilt: 0.466,
    },
    Planet {
        map: 4,
        radius: 25559.0 / AU_KM * BODY_SCALE,
        tilt: 1.707,
    },
    Planet {
        map: 5,
        radius: 24764.0 / AU_KM * BODY_SCALE,
        tilt: 0.494,
    },
];
// Dated planet centers use their uncompressed astronomical-unit positions.
fn planet_position(index: usize, day: f64) -> V {
    let p = ephemeris::position(index, day);
    V::new(p[0], p[1], p[2])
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
    fn spherical_lerp(self, b: Self, t: f64) -> Self {
        let angle = self.dot(b).clamp(-1.0, 1.0).acos();
        if angle < 0.001 {
            return self.lerp(b, t).unit();
        }
        let tangent = b.sub(self.mul(angle.cos())).unit();
        self.mul((angle * t).cos())
            .add(tangent.mul((angle * t).sin()))
            .unit()
    }
}
#[derive(Clone, Copy)]
struct Camera {
    eye: V,
    right: V,
    up: V,
    forward: V,
    zoom: f64,
}
impl Camera {
    #[cfg(test)]
    fn new(eye: V, target: V) -> Self {
        let forward = target.sub(eye).unit();
        let pole = if forward.z.abs() > 0.999 {
            V::new(0.0, 1.0, 0.0)
        } else {
            V::new(0.0, 0.0, 1.0)
        };
        Self::with_pole(eye, target, pole)
    }
    fn with_pole(eye: V, target: V, pole: V) -> Self {
        let forward = target.sub(eye).unit();
        let right = forward.cross(pole).unit();
        let up = right.cross(forward).unit();
        Self {
            eye,
            right,
            up,
            forward,
            zoom: 1.0,
        }
    }
    fn view(self, p: V, w: f64, h: f64) -> Option<(f64, f64, f64)> {
        let d = p.sub(self.eye);
        let depth = d.dot(self.forward);
        if depth <= 1e-10 {
            return None;
        }
        let f = h * 0.95 * self.zoom;
        Some((
            w * 0.5 + f * d.dot(self.right) / depth,
            h * 0.5 - f * d.dot(self.up) / depth,
            depth,
        ))
    }
    fn sphere_visible(self, center: V, radius: f64, w: f64, h: f64) -> bool {
        let delta = center.sub(self.eye);
        let depth = delta.dot(self.forward);
        let tx = w / (h * 1.9 * self.zoom);
        let ty = 1.0 / (1.9 * self.zoom);
        depth + radius > 0.0
            && delta.dot(self.right).abs() <= depth * tx + radius * (1.0 + tx * tx).sqrt()
            && delta.dot(self.up).abs() <= depth * ty + radius * (1.0 + ty * ty).sqrt()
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
const SUN_MAP: usize = usize::MAX;
// One cached flight plan serves rendering, labels and the speed readout.
const MOON_VISUAL_SCALE: f64 = 1.0;
const SUN_RADIUS: f64 = 695700.0 / AU_KM * BODY_SCALE;
#[path = "solar_flight.rs"]
mod flight;
pub(super) const JOURNEY_SECONDS: f64 = flight::DURATION;
// Logarithmic framing keeps true physical sizes while varying viewing distance.
fn framing_fraction(radius: f64) -> f64 {
    if radius < 1.0 / AU_KM {
        return 0.12;
    }
    let smallest = 252.1 / AU_KM;
    (0.12 + 0.78 * (radius / smallest).ln() / (SUN_RADIUS / smallest).ln()).clamp(0.12, 0.9)
}
fn framing_radius(radius: f64) -> f64 {
    // Saturn's complete ring system is part of the object being framed.
    if (radius - PLANETS[5].radius).abs() < 1e-12 {
        radius * 2.33
    } else {
        radius
    }
}
fn viewing_distance(radius: f64) -> f64 {
    let extent = framing_radius(radius);
    extent * (1.0 + (1.9 / framing_fraction(radius)).powi(2)).sqrt()
}

#[cfg(test)]
fn context_companions(index: usize) -> &'static [usize] {
    match index {
        2 => &[8],
        3 => &[26, 27],
        4 => &[13, 10, 12, 14],
        5 => &[15, 11, 16, 17, 18, 28, 19],
        6 => &[20, 21, 22, 23, 24],
        7 => &[25],
        8 => &[2],
        10 | 12 | 13 | 14 => &[4],
        11 | 15..=19 | 28 => &[5],
        20..=24 => &[6],
        25 => &[7],
        26 | 27 => &[3],
        _ => &[],
    }
}
fn solar_camera_at(time: f64, day: f64) -> Camera {
    flight::camera(time, day)
}
// Cache the UTC epoch through each tour; preview resets and a new loop capture
// a fresh date. Tests inject their epoch rather than depending on wall time.
fn frozen_epoch(state: &mut Option<(f64, u64, f64)>, time: f64, unix: f64) -> f64 {
    let cycle = (time.max(0.0) / JOURNEY_SECONDS).floor() as u64;
    if state
        .as_ref()
        .is_none_or(|(last, old, _)| time < *last || cycle != *old)
    {
        *state = Some((time, cycle, ephemeris::day_from_unix(unix)));
    }
    let value = state.as_mut().unwrap();
    value.0 = time;
    value.2
}
fn solar_epoch(time: f64) -> f64 {
    thread_local! { static EPOCH: RefCell<Option<(f64,u64,f64)>> = const { RefCell::new(None) }; }
    // Pixel comparisons need one injected epoch, including across tour resets.
    // Production still captures the real clock once per loop.
    #[cfg(test)]
    let unix = (2461396.5 - 2440587.5) * 86400.0;
    #[cfg(not(test))]
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    EPOCH.with(|state| frozen_epoch(&mut state.borrow_mut(), time, unix))
}
#[cfg(test)]
fn solar_camera(time: f64) -> Camera {
    solar_camera_at(time, 2461396.5)
}
#[cfg(test)]
fn solar_bodies(time: f64) -> Vec<SolarBody> {
    solar_bodies_at(time, 2461396.5)
}
// Raise the faint dust lanes without lifting empty space or enlarging stars.
// A fixed exposure avoids visible adaptation as the camera passes the Sun.
const SKY_EXPOSURE: f64 = 7.5;
fn galactic_channel(value: f64, exposure: f64) -> u32 {
    let value = value * exposure;
    (value / (1.0 + value / 255.0)) as u32
}
const SKY_BYTES: &[u8] = include_bytes!("../../../design/solar/stars_milky_way.png");
const CLOUD_BYTES: &[u8] = include_bytes!("../../../design/solar/earth_clouds.png");
const NIGHT_BYTES: &[u8] = include_bytes!("../../../design/solar/earth_nightmap.png");
const SUN_BYTES: &[u8] = include_bytes!("../../../design/solar/sun_sdo.png");
fn diffuse_sky(source: Texture) -> Texture {
    let width = source.width / 4;
    let height = source.height / 4;
    let mut pixels = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let mut block = [0u32; 16];
            for (i, p) in block.iter_mut().enumerate() {
                *p = source.pixels[(y * 4 + i / 4) * source.width + x * 4 + i % 4];
            }
            block.sort_unstable_by_key(|p| (p & 255) + ((p >> 8) & 255) + ((p >> 16) & 255));
            let mut rgb = 0xff000000;
            for shift in [0, 8, 16] {
                // Expose before quantizing: faint dust lanes otherwise become
                // broad colored steps when amplified in the per-frame renderer.
                let mean =
                    block[..10].iter().map(|p| (p >> shift) & 255).sum::<u32>() as f64 / 10.0;
                rgb |= galactic_channel(mean, 10.0) << shift;
            }
            pixels.push(rgb);
        }
    }
    Texture {
        pixels,
        width,
        height,
    }
}
struct SolarAssets {
    maps: Vec<SurfaceTexture>,
    sky: Texture,
    stars: Vec<(V, f64, f64)>,
    night: SurfaceTexture,
    sun: SurfaceTexture,
    rings: Texture,
}
impl SolarAssets {
    fn load() -> Result<Self, Error> {
        let mut maps = MAPS
            .iter()
            .map(|b| Texture::load(b))
            .collect::<Result<Vec<_>, _>>()?;
        let cloud = Texture::load(CLOUD_BYTES)?;
        let mut night = Texture::load(NIGHT_BYTES)?;
        // Composite the photographic cloud layer once in texture space. This
        // buys finer sphere detail without three bilinear lookups per pixel.
        let earth = &mut maps[0];
        let width = earth.width;
        let height = earth.height;
        let chunk_size = earth.pixels.len().div_ceil(4);
        std::thread::scope(|scope| {
            for (chunk, pixels) in earth.pixels.chunks_mut(chunk_size).enumerate() {
                let cloud = &cloud;
                scope.spawn(move || {
                    for (offset, pixel) in pixels.iter_mut().enumerate() {
                        let i = chunk * chunk_size + offset;
                        let cover = ((cloud.sample(
                            (i % width) as f64 / width as f64,
                            (i / width) as f64 / (height - 1) as f64,
                        ) & 255) as f64
                            / 255.0
                            * 1.35)
                            .min(1.0);
                        let rgb = *pixel;
                        let ocean = (((rgb & 255) as f64 - ((rgb >> 16) & 255) as f64) / 35.0)
                            .clamp(0.0, 1.0);
                        *pixel = 0xff000000;
                        for (shift, water) in [(16, 7.0), (8, 24.0), (0, 46.0)] {
                            let land = ((rgb >> shift) & 255) as f64;
                            let surface = land * (1.0 - ocean * 0.20) + water * ocean * 0.20;
                            *pixel |= ((surface * (1.0 - cover) + 248.0 * cover) as u32) << shift;
                        }
                    }
                });
            }
        });
        let width = night.width;
        let height = night.height;
        let chunk_size = night.pixels.len().div_ceil(4);
        std::thread::scope(|scope| {
            for (chunk, pixels) in night.pixels.chunks_mut(chunk_size).enumerate() {
                let cloud = &cloud;
                scope.spawn(move || {
                    for (offset, pixel) in pixels.iter_mut().enumerate() {
                        let i = chunk * chunk_size + offset;
                        let cover = (cloud.sample(
                            (i % width) as f64 / width as f64,
                            (i / width) as f64 / (height - 1) as f64,
                        ) & 255) as f64
                            / 255.0;
                        let rgb = *pixel;
                        *pixel = 0xff000000;
                        for shift in [16, 8, 0] {
                            *pixel |=
                                ((((rgb >> shift) & 255) as f64 * (1.0 - cover)) as u32) << shift;
                        }
                    }
                });
            }
        });
        let stars = (0..20000)
            .map(|i| {
                let z = noise(i * 3) * 2.0 - 1.0;
                let a = noise(i * 3 + 1) * TAU;
                let rr = (1.0 - z * z).sqrt();
                (
                    V::new(rr * a.cos(), rr * a.sin(), z),
                    0.35 + noise(i + 7).powi(4) * 0.65,
                    0.45 + noise(i + 5).powi(10) * 0.45,
                )
            })
            .collect();
        Ok(Self {
            maps: maps.into_iter().map(SurfaceTexture::new).collect(),
            sky: diffuse_sky(Texture::load(SKY_BYTES)?),
            stars,
            night: SurfaceTexture::new(night),
            sun: SurfaceTexture::new(Texture::load(SUN_BYTES)?),
            rings: ring_profile(include_bytes!("../../../design/solar/saturn_ring.png"))?,
        })
    }
}
// Cinematic warp-inspired lensing, not a relativistic ray-tracing prediction.
// One invertible radial mapping keeps diffuse sky and point stars registered.
fn sky_bend_strength(speed_c: f64) -> f64 {
    let speed = speed_c.max(1.0).ln();
    0.12 * (speed / (speed + 3.0)).powi(2)
}
fn sky_source_position(x: f64, y: f64, bend: f64) -> (f64, f64) {
    let scale = 1.0 + bend * (x * x + y * y);
    (x * scale, y * scale)
}
fn sky_display_position(x: f64, y: f64, bend: f64) -> (f64, f64) {
    if bend == 0.0 {
        return (x, y);
    }
    let source = x.hypot(y);
    if source < 1e-12 {
        return (x, y);
    }
    // Newton inversion of source = radius + bend * radius^3.
    let mut radius = source.min((source / bend).cbrt());
    for _ in 0..6 {
        radius -= (radius + bend * radius.powi(3) - source) / (1.0 + 3.0 * bend * radius * radius);
    }
    (x * radius / source, y * radius / source)
}
// A restrained peripheral motion cue, drawn behind the same opaque bodies.
// Integrate velocity rather than multiplying absolute time by changing speed.
#[derive(Default)]
struct PeripheralFlow {
    last: Option<f64>,
    phase: f64,
    rate: f64,
}
fn peripheral_strength(speed_c: f64) -> f64 {
    let log = speed_c.max(1.0).ln();
    log / (log + 3.0)
}
impl PeripheralFlow {
    fn advance(&mut self, time: f64, speed_c: f64) -> f64 {
        let rate = 0.065 * peripheral_strength(speed_c);
        match self.last {
            Some(last) if (0.0..=0.5).contains(&(time - last)) => {
                self.phase =
                    (self.phase + (time - last) * (self.rate + rate) * 0.5).rem_euclid(1.0);
            }
            _ => self.phase = 0.0, // Preview seek/reset, never a normal frame.
        }
        self.last = Some(time);
        self.rate = rate;
        self.phase
    }
}
fn peripheral_star(index: usize, phase: f64) -> (f64, f64, f64) {
    let angle = noise(index * 5 + 103) * TAU;
    let dx = angle.cos();
    let dy = angle.sin();
    let edge = dx.abs().max(dy.abs());
    let u = (noise(index * 7 + 211) + phase).rem_euclid(1.0);
    // Outer 18% of each side only, with invisible birth and wrap at the edge.
    let distance = 0.64 + 0.39 * u;
    let alpha = smooth(u / 0.2) * (1.0 - smooth((u - 0.8) / 0.2));
    (dx / edge * distance, dy / edge * distance, alpha)
}
fn draw_peripheral_flow(c: &Context, w: f64, h: f64, time: f64, speed: f64) -> Result<(), Error> {
    thread_local! { static FLOW: RefCell<PeripheralFlow> = RefCell::new(PeripheralFlow::default()); }
    let phase = FLOW.with(|flow| flow.borrow_mut().advance(time, speed));
    let strength = peripheral_strength(speed);
    if strength == 0.0 {
        return Ok(());
    }
    c.save()?;
    c.rectangle(0.0, 0.0, w, h);
    c.clip();
    for i in 0..144 {
        let (x, y, alpha) = peripheral_star(i, phase);
        let brightness = (0.3 + 0.5 * noise(i + 901).powi(2)) * alpha * strength;
        c.set_source_rgba(0.88, 0.93, 1.0, brightness);
        c.arc(
            w * (1.0 + x) * 0.5,
            h * (1.0 - y) * 0.5,
            0.55 + 0.4 * noise(i + 73),
            0.0,
            TAU,
        );
        c.fill()?;
    }
    c.restore()
}
fn sky_view(
    c: &Context,
    w: f64,
    h: f64,
    camera: Camera,
    assets: &SolarAssets,
    bend: f64,
) -> Result<(), Error> {
    if let Some(image) = gpu::sky(assets, camera, w as usize, h as usize, bend) {
        c.set_source_surface(&image, 0.0, 0.0)?;
        return c.paint();
    }
    sky_view_cpu(c, w, h, camera, assets, bend)
}
fn sky_view_cpu(
    c: &Context,
    w: f64,
    h: f64,
    camera: Camera,
    assets: &SolarAssets,
    bend: f64,
) -> Result<(), Error> {
    let exposure = SKY_EXPOSURE;
    let sw = 384;
    let sh = (384.0 * h / w).round() as usize;
    let mut surface = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = surface.stride() as usize;
    {
        let mut data = surface.data().map_err(|_| Error::ReadError)?;
        for y in 0..sh {
            for x in 0..sw {
                let (sx, sy) = sky_source_position(
                    x as f64 / sw as f64 * 2.0 - 1.0,
                    1.0 - y as f64 / sh as f64 * 2.0,
                    bend,
                );
                let ray =
                    camera.direction(sx * w / (h * 1.9 * camera.zoom), sy / (1.9 * camera.zoom));
                // Rotate the galactic backdrop relative to the ecliptic.
                let gy = ray.y * 0.5 - ray.z * 0.866;
                let gz = ray.y * 0.866 + ray.z * 0.5;
                let rgb = assets.sky.sample(
                    texture_atan2(gy, ray.x) / TAU + 0.5,
                    texture_asin(gz) / PI + 0.5,
                );
                let offset = y * stride + x * 4;
                let mut exposed = 0;
                for shift in [0, 8, 16] {
                    exposed |=
                        ((((rgb >> shift) & 255) as f64 * exposure * 0.55 / 10.0) as u32) << shift;
                }
                let rgb = exposed;
                data[offset..offset + 4].copy_from_slice(&(0xff000000 | rgb).to_ne_bytes());
            }
        }
    }
    surface.mark_dirty();
    c.save()?;
    c.scale(w / sw as f64, h / sh as f64);
    c.set_source_surface(&surface, 0.0, 0.0)?;
    c.source().set_filter(cairo::Filter::Bilinear);
    c.source().set_extend(cairo::Extend::Pad);
    c.paint()?;
    c.restore()?;
    // Fixed world-space stellar directions: camera turns, stars do not drift independently.
    // Stars remain subpixel points, distinct from resolved planetary discs.
    // Brightness stays steady; apparent motion includes the approved edge lensing.
    for &(direction, bright, radius) in &assets.stars {
        let depth = direction.dot(camera.forward);
        if depth <= 0.0 {
            continue;
        }
        let (x, y) = sky_display_position(
            h / w * 1.9 * camera.zoom * direction.dot(camera.right) / depth,
            1.9 * camera.zoom * direction.dot(camera.up) / depth,
            bend,
        );
        let x = w * 0.5 * (1.0 + x);
        let y = h * 0.5 * (1.0 - y);
        if x < 0.0 || x > w || y < 0.0 || y > h {
            continue;
        }
        c.set_source_rgba(0.91, 0.94, 1.0, bright * (0.55 + exposure * 0.045));
        c.arc(x, y, radius, 0.0, TAU);
        c.fill()?;
    }
    Ok(())
}
// Mean sizes, orbital radii and periods: JPL satellite tables (see credits).
// Phases are illustrative except Earth's independently dated lunar calculation.
struct MoonSpec {
    parent: usize,
    radius: f64,
    orbit: f64,
    period: f64,
    phase: f64,
    map: usize,
}
const MOONS: [MoonSpec; 19] = [
    MoonSpec {
        parent: 4,
        radius: 1560.8,
        orbit: 671100.0,
        period: 3.551,
        phase: 3.2,
        map: 9,
    },
    MoonSpec {
        parent: 5,
        radius: 252.1,
        orbit: 238000.0,
        period: 1.37,
        phase: 5.0,
        map: 10,
    },
    MoonSpec {
        parent: 4,
        radius: 2634.1,
        orbit: 1070400.0,
        period: 7.155,
        phase: 1.1,
        map: 11,
    },
    MoonSpec {
        parent: 4,
        radius: 1821.6,
        orbit: 421800.0,
        period: 1.769,
        phase: 0.3,
        map: 12,
    },
    MoonSpec {
        parent: 4,
        radius: 2410.3,
        orbit: 1882700.0,
        period: 16.689,
        phase: 2.1,
        map: 13,
    },
    MoonSpec {
        parent: 5,
        radius: 198.2,
        orbit: 185539.0,
        period: 0.942,
        phase: 0.7,
        map: 14,
    },
    MoonSpec {
        parent: 5,
        radius: 531.1,
        orbit: 294619.0,
        period: 1.888,
        phase: 1.2,
        map: 15,
    },
    MoonSpec {
        parent: 5,
        radius: 561.4,
        orbit: 377396.0,
        period: 2.737,
        phase: 2.3,
        map: 16,
    },
    MoonSpec {
        parent: 5,
        radius: 763.5,
        orbit: 527108.0,
        period: 4.518,
        phase: 2.9,
        map: 17,
    },
    MoonSpec {
        parent: 5,
        radius: 734.5,
        orbit: 3560820.0,
        period: 79.321,
        phase: 4.4,
        map: 18,
    },
    MoonSpec {
        parent: 6,
        radius: 235.8,
        orbit: 129900.0,
        period: 1.413,
        phase: 0.6,
        map: 19,
    },
    MoonSpec {
        parent: 6,
        radius: 578.9,
        orbit: 190900.0,
        period: 2.52,
        phase: 1.4,
        map: 20,
    },
    MoonSpec {
        parent: 6,
        radius: 584.7,
        orbit: 266000.0,
        period: 4.144,
        phase: 2.3,
        map: 21,
    },
    MoonSpec {
        parent: 6,
        radius: 788.9,
        orbit: 436300.0,
        period: 8.706,
        phase: 3.1,
        map: 22,
    },
    MoonSpec {
        parent: 6,
        radius: 761.4,
        orbit: 583500.0,
        period: 13.463,
        phase: 4.2,
        map: 23,
    },
    MoonSpec {
        parent: 7,
        radius: 1353.4,
        orbit: 354759.0,
        period: -5.877,
        phase: 2.4,
        map: 24,
    },
    MoonSpec {
        parent: 3,
        radius: 11.1,
        orbit: 9376.0,
        period: 0.319,
        phase: 1.0,
        map: 25,
    },
    MoonSpec {
        parent: 3,
        radius: 6.2,
        orbit: 23463.0,
        period: 1.263,
        phase: 3.0,
        map: 26,
    },
    MoonSpec {
        parent: 5,
        radius: 2574.7,
        orbit: 1221870.0,
        period: 15.945,
        phase: 1.8,
        map: 27,
    },
];
fn moon_parent(index: usize) -> Option<usize> {
    if index == 8 {
        Some(2)
    } else {
        index
            .checked_sub(10)
            .and_then(|i| MOONS.get(i))
            .map(|m| m.parent)
    }
}
struct SolarBody {
    p: V,
    radius: f64,
    map: usize,
    tilt: f64,
    spin: f64,
}
fn solar_bodies_at(time: f64, day: f64) -> Vec<SolarBody> {
    let time = time.rem_euclid(JOURNEY_SECONDS);
    let mut bodies = PLANETS
        .iter()
        .enumerate()
        .map(|(i, p)| SolarBody {
            p: planet_position(i, day),
            radius: p.radius,
            map: p.map,
            tilt: p.tilt,
            spin: if p.map == 0 {
                -ephemeris::greenwich_sidereal_angle(day + time / 86400.0) / TAU
            } else {
                time * if p.map == 2 { 0.0008 } else { 0.0003 }
            },
        })
        .collect::<Vec<_>>();
    // Earth's Moon uses the same frozen UTC epoch as the planets, with
    // elliptical motion and principal perturbations in J2000 coordinates.
    let lunar = ephemeris::moon_position(day);
    bodies.push(SolarBody {
        p: planet_position(2, day).add(V::new(lunar[0], lunar[1], lunar[2])),
        radius: 1737.5 / AU_KM * BODY_SCALE * MOON_VISUAL_SCALE,
        map: 8,
        tilt: 0.116,
        spin: time * 0.02 / 27.3,
    });
    bodies.push(SolarBody {
        p: V::default(),
        radius: SUN_RADIUS,
        map: SUN_MAP,
        tilt: 0.126,
        // Subtle surface rotation; the viewing motion comes from the camera.
        spin: time / 2500.0,
    });
    for spec in &MOONS {
        let angle = (day - 2451545.0) / spec.period * TAU + spec.phase;
        let tilt = if spec.parent == 7 {
            0.50
        } else {
            PLANETS[spec.parent].tilt
        };
        bodies.push(SolarBody {
            p: planet_position(spec.parent, day).add(
                V::new(
                    angle.cos(),
                    angle.sin() * tilt.cos(),
                    angle.sin() * tilt.sin(),
                )
                .mul(spec.orbit / AU_KM * MOON_SYSTEM_SCALE),
            ),
            radius: spec.radius / AU_KM * BODY_SCALE,
            map: spec.map,
            tilt,
            spin: angle / TAU,
        });
    }
    bodies
}
// Blend three world-fixed photographic projections. A single disc projection
// collapses to a line when viewed edge-on, stretching spots into a mirrored band.
// Weight only face-on projections; central crops never sample the photo's limb.
fn sun_surface_sample(texture: &SurfaceTexture, n: V, lod: f64) -> u32 {
    let weights = [n.x.powi(8), n.y.powi(8), n.z.powi(8)];
    let total = weights.iter().sum::<f64>();
    let samples = [
        texture.sample(0.5 + 0.32 * n.y, 0.5 - 0.32 * n.z, lod),
        texture.sample(
            0.5 + 0.32 * (0.8 * n.x + 0.6 * n.z),
            0.5 - 0.32 * (-0.6 * n.x + 0.8 * n.z),
            lod,
        ),
        texture.sample(
            0.5 + 0.32 * (0.6 * n.x - 0.8 * n.y),
            0.5 - 0.32 * (0.8 * n.x + 0.6 * n.y),
            lod,
        ),
    ];
    let mut rgb = 0;
    for shift in [0, 8, 16] {
        let value = samples
            .iter()
            .zip(weights)
            .map(|(p, weight)| ((p >> shift) & 255) as f64 * weight)
            .sum::<f64>()
            / total;
        rgb |= (value.round() as u32) << shift;
    }
    rgb
}

struct BodyShading<'a> {
    assets: &'a SolarAssets,
    body: &'a SolarBody,
    texture: &'a SurfaceTexture,
    lod: f64,
    night_lod: f64,
    pixel_footprint: f64,
    sunlight: V,
    st: f64,
    ct: f64,
}
impl<'a> BodyShading<'a> {
    fn new(assets: &'a SolarAssets, body: &'a SolarBody, size: usize) -> Self {
        let texture = if body.map == SUN_MAP {
            &assets.sun
        } else {
            &assets.maps[body.map]
        };
        let (st, ct) = body.tilt.sin_cos();
        Self {
            assets,
            body,
            texture,
            lod: if body.map == SUN_MAP {
                (texture.levels[0].width as f64 * 0.64 / size.max(1) as f64)
                    .log2()
                    .clamp(0.0, (texture.levels.len() - 1) as f64)
            } else {
                texture.lod(size)
            },
            night_lod: assets.night.lod(size),
            pixel_footprint: 2.0 / size as f64,
            sunlight: body.p.mul(-1.0).unit(),
            st,
            ct,
        }
    }
    fn sample(&self, ray: V, n: V, limb: f64, alpha: f64) -> u32 {
        let Self {
            assets,
            body,
            texture,
            lod,
            night_lod,
            pixel_footprint,
            sunlight,
            st,
            ct,
        } = *self;
        let ny = n.y * ct + n.z * st;
        let nz = -n.y * st + n.z * ct;
        // Close Earth detail exceeds the precision budget of the 4K angular
        // approximation; retain exact projection for its 16K photographic map.
        let (longitude, latitude) = if body.map == 0 {
            (ny.atan2(n.x), nz.clamp(-1.0, 1.0).asin())
        } else {
            (texture_atan2(ny, n.x), texture_asin(nz))
        };
        let footprint = if body.map == 0 {
            -limb.max(0.05).log2() * 0.5
        } else {
            0.0
        };
        let lod = (lod + footprint).min((texture.levels.len() - 1) as f64);
        let night_lod = (night_lod + footprint).min((assets.night.levels.len() - 1) as f64);
        let u = longitude / TAU + 0.5 + body.spin;
        let v = 0.5 - latitude / PI;
        let rgb = if body.map == SUN_MAP {
            sun_surface_sample(texture, n, lod)
        } else {
            texture.sample(u, v, lod)
        };
        let mut diffuse = if body.map == SUN_MAP {
            1.0
        } else {
            n.dot(sunlight).max(0.0)
        };
        if body.map == 3 {
            // Rings also shadow the cloud tops. Trace toward the same Sun
            // that illuminates the ring plane, using its actual opacity.
            let axis = V::new(0.0, -st, ct);
            let denominator = sunlight.dot(axis);
            if denominator.abs() > 1e-8 {
                let distance = -n.dot(axis) / denominator;
                let radius = n.add(sunlight.mul(distance)).length();
                if distance > 0.0 {
                    let footprint = pixel_footprint / denominator.abs().max(0.03) / limb.max(0.1);
                    let mut opacity = 0.0;
                    for tap in 0..8 {
                        let r = radius + ((tap as f64 + 0.5) / 8.0 - 0.5) * footprint;
                        if (1.11..2.33).contains(&r) {
                            let f = (r - 1.11) / 1.22 * (assets.rings.width - 1) as f64;
                            let a = assets.rings.pixels[f as usize] >> 24;
                            let b = assets.rings.pixels
                                [(f as usize + 1).min(assets.rings.width - 1)]
                                >> 24;
                            opacity += (a as f64 * (1.0 - f.fract()) + b as f64 * f.fract())
                                / (255.0 * 8.0);
                        }
                    }
                    diffuse *= 1.0 - 0.92 * opacity;
                }
            }
        }
        let shade = 0.012 + 0.988 * diffuse.sqrt();
        let mut color = [
            ((rgb >> 16) & 255) as f64,
            ((rgb >> 8) & 255) as f64,
            (rgb & 255) as f64,
        ];
        if body.map == 0 {
            let ocean = (((rgb & 255) as f64 - ((rgb >> 16) & 255) as f64) / 35.0).clamp(0.0, 1.0);
            let half = sunlight.sub(ray).unit();
            let specular = n.dot(half).max(0.0).powi(80) * ocean * 38.0;
            for channel in &mut color {
                *channel += specular;
            }
            let dark = (1.0 - diffuse * 8.0).clamp(0.0, 1.0);
            let night = if dark > 0.0 {
                assets.night.sample(u, v, night_lod)
            } else {
                0
            };
            for (channel, shift) in color.iter_mut().zip([16, 8, 0]) {
                *channel = *channel * shade + ((night >> shift) & 255) as f64 * dark * 0.65;
            }
        } else {
            for channel in &mut color {
                *channel *= shade;
            }
        }
        if body.map == 0 || body.map == 5 {
            let rim = (1.0 - limb).powi(4) * diffuse.sqrt();
            color[0] += rim * 12.0;
            color[1] += rim * 38.0;
            color[2] += rim * 72.0;
        }
        if body.map == SUN_MAP {
            let limb = 0.55 + 0.45 * limb.sqrt();
            for channel in &mut color {
                *channel *= limb;
            }
        }
        ((alpha * 255.0) as u32) << 24
            | ((color[0].min(255.0) * alpha) as u32) << 16
            | ((color[1].min(255.0) * alpha) as u32) << 8
            | (color[2].min(255.0) * alpha) as u32
    }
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
    let shading = BodyShading::new(assets, body, size);
    let toward = body.p.sub(camera.eye).unit();
    let right = toward.cross(camera.up).unit();
    let up = right.cross(toward).unit();
    let distance = body.p.sub(camera.eye).length() / body.radius;
    let tangent_radius = 1.0 / (distance * distance - 1.0).sqrt();
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        for (i, p) in geometry.iter().enumerate() {
            let Some(p) = p else { continue };
            let ray = toward
                .add(right.mul(p.normal.x * tangent_radius))
                .add(up.mul(p.normal.y * tangent_radius))
                .unit();
            let along = distance * ray.dot(toward);
            let hit = along - (along * along - distance * distance + 1.0).max(0.0).sqrt();
            let n = ray.mul(hit).sub(toward.mul(distance));
            let pixel = shading.sample(ray, n, p.normal.z, p.alpha);
            let offset = (i / size) * stride + (i % size) * 4;
            data[offset..offset + 4].copy_from_slice(&pixel.to_ne_bytes());
        }
    }
    image.mark_dirty();
    Ok(image)
}
fn viewport_rays(sw: usize, sh: usize, aspect: f64, zoom: f64) -> Option<std::rc::Rc<Vec<V>>> {
    type Rays = Option<((usize, usize, u64, u64), std::rc::Rc<Vec<V>>)>;
    thread_local! {static RAYS:RefCell<Rays>=const {RefCell::new(None)};}
    RAYS.with(|cache| {
        let key = (sw, sh, aspect.to_bits(), zoom.to_bits());
        let mut cache = cache.borrow_mut();
        if let Some((old, rays)) = cache.as_ref()
            && *old == key
        {
            return Some(rays.clone());
        }
        *cache = None;
        let count = sw.checked_mul(sh)?;
        let mut storage = Vec::new();
        storage.try_reserve_exact(count).ok()?;
        for y in 0..sh {
            for x in 0..sw {
                storage.push(viewport_ray(x, y, sw, sh, aspect, zoom));
            }
        }
        let rays = std::rc::Rc::new(storage);
        *cache = Some((key, std::rc::Rc::clone(&rays)));
        Some(rays)
    })
}
fn viewport_ray(x: usize, y: usize, sw: usize, sh: usize, aspect: f64, zoom: f64) -> V {
    V::new(
        ((x as f64 + 0.5) / sw as f64 - 0.5) * aspect / (0.95 * zoom),
        (0.5 - (y as f64 + 0.5) / sh as f64) / (0.95 * zoom),
        1.0,
    )
    .unit()
}
fn uses_viewport_projection(body: &SolarBody, cam: Camera) -> bool {
    let delta = body.p.sub(cam.eye);
    // Keep every resolved close body on true perspective rays while turning.
    // Circular sprites use forward depth for their radius and can balloon as
    // a large disc moves off-axis, before the old near-plane handoff triggers.
    delta.length() < body.radius * 64.0 || delta.dot(cam.forward) <= body.radius * 1.1
}
// Conservative perspective bounds of the sphere, including limb antialiasing.
// A sphere crossing the camera plane deliberately falls back to the full view.
fn sphere_pixel_bounds(center: V, w: usize, h: usize, zoom: f64) -> (usize, usize, usize, usize) {
    if center.z <= 1.0 {
        return (0, w, 0, h);
    }
    let extent = |v: f64| {
        let root = (v * v + center.z * center.z - 1.0).sqrt();
        let divisor = center.z * center.z - 1.0;
        (
            (v * center.z - root) / divisor,
            (v * center.z + root) / divisor,
        )
    };
    let (left, right) = extent(center.x);
    let (bottom, top) = extent(center.y);
    let f = h as f64 * 0.95 * zoom;
    let x0 = (w as f64 * 0.5 + f * left - 2.0)
        .floor()
        .clamp(0.0, w as f64) as usize;
    let x1 = (w as f64 * 0.5 + f * right + 2.0)
        .ceil()
        .clamp(0.0, w as f64) as usize;
    let y0 = (h as f64 * 0.5 - f * top - 2.0)
        .floor()
        .clamp(0.0, h as f64) as usize;
    let y1 = (h as f64 * 0.5 - f * bottom + 2.0)
        .ceil()
        .clamp(0.0, h as f64) as usize;
    (x0, x1, y0, y1)
}
fn solar_row_workers(pixels: usize) -> usize {
    if pixels < 160_000 {
        return 1;
    }
    std::thread::available_parallelism().map_or(1, |n| n.get().min(8))
}
// The same surface shader on viewport rays handles near/off-axis horizons.
// A projected circular sprite cannot represent a limb crossing the camera plane.
fn draw_close_body(
    c: &Context,
    assets: &SolarAssets,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
) -> Result<(), Error> {
    if let Some((image, x, y)) = gpu::shade(assets, body, cam, w as usize, h as usize) {
        c.set_source_surface(&image, x as f64, y as f64)?;
        return c.paint();
    }
    draw_close_body_cpu(c, assets, body, cam, w, h)
}
fn draw_close_body_cpu(
    c: &Context,
    assets: &SolarAssets,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
) -> Result<(), Error> {
    let sw = w.ceil() as usize;
    let sh = (sw as f64 * h / w).ceil() as usize;
    let mut image = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = image.stride() as usize;
    let eye = cam.eye.sub(body.p).mul(1.0 / body.radius);
    let ray_storage = viewport_rays(sw, sh, w / h, cam.zoom);
    let rays = ray_storage.as_deref();
    let apparent =
        (sh as f64 * 1.9 * cam.zoom / (eye.dot(eye) - 1.0).max(1e-12).sqrt()).ceil() as usize;
    let mut shading = BodyShading::new(assets, body, apparent.max(1));
    if body.map == SUN_MAP {
        shading.lod = 0.0;
    }
    let center = V::new(-eye.dot(cam.right), -eye.dot(cam.up), -eye.dot(cam.forward));
    let (x0, x1, y0, y1) = sphere_pixel_bounds(center, sw, sh, cam.zoom);
    if x0 >= x1 || y0 >= y1 {
        return Ok(());
    }
    let eye_squared = eye.dot(eye);
    let edge_band = 3.0 * eye_squared.sqrt() / (sh as f64 * 0.95 * cam.zoom);
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        let render_rows = |data: &mut [u8], first_row: usize| {
            for (row, bytes) in data.chunks_mut(stride).enumerate() {
                let y = first_row + row;
                for x in x0..x1 {
                    let local = rays.map_or_else(
                        || viewport_ray(x, y, sw, sh, w / h, cam.zoom),
                        |r| r[y * sw + x],
                    );
                    let ray = cam
                        .right
                        .mul(local.x)
                        .add(cam.up.mul(local.y))
                        .add(cam.forward.mul(local.z));
                    let along = -eye.dot(ray);
                    let disc = along * along - eye_squared + 1.0;
                    if along <= 0.0 || disc < -edge_band {
                        continue;
                    }
                    let sample = |ray: V| {
                        let along = -eye.dot(ray);
                        let disc = along * along - eye_squared + 1.0;
                        if along <= 0.0 || disc < 0.0 {
                            return 0;
                        }
                        let n = eye.add(ray.mul(along - disc.sqrt()));
                        shading.sample(ray, n, n.dot(ray.mul(-1.0)).max(0.0), 1.0)
                    };
                    let pixel = if disc.abs() <= edge_band {
                        // Supersample only the silhouette, leaving interior
                        // surface detail sharp and the starfield untouched.
                        let mut channels = [0u32; 4];
                        for sy in 0..4 {
                            for sx in 0..4 {
                                let local = V::new(
                                    ((x as f64 + (sx as f64 + 0.5) / 4.0) / sw as f64 - 0.5)
                                        * (w / h)
                                        / (0.95 * cam.zoom),
                                    (0.5 - (y as f64 + (sy as f64 + 0.5) / 4.0) / sh as f64)
                                        / (0.95 * cam.zoom),
                                    1.0,
                                )
                                .unit();
                                let ray = cam
                                    .right
                                    .mul(local.x)
                                    .add(cam.up.mul(local.y))
                                    .add(cam.forward.mul(local.z));
                                let p = sample(ray);
                                for (channel, shift) in channels.iter_mut().zip([0, 8, 16, 24]) {
                                    *channel += (p >> shift) & 255;
                                }
                            }
                        }
                        channels
                            .iter()
                            .zip([0, 8, 16, 24])
                            .fold(0, |p, (v, shift)| p | ((v / 16) << shift))
                    } else {
                        sample(ray)
                    };
                    bytes[x * 4..x * 4 + 4].copy_from_slice(&pixel.to_ne_bytes());
                }
            }
        };
        // Bounded independent row stripes share the same shader and immutable
        // texture data. Cairo access stays on the renderer child’s main thread.
        let workers = solar_row_workers((x1 - x0) * (y1 - y0));
        let data = &mut data[y0 * stride..y1 * stride];
        if workers > 1 {
            let rows = (y1 - y0).div_ceil(workers);
            std::thread::scope(|scope| {
                for (i, stripe) in data.chunks_mut(rows * stride).enumerate() {
                    let render_rows = &render_rows;
                    scope.spawn(move || render_rows(stripe, y0 + i * rows));
                }
            });
        } else {
            render_rows(data, y0);
        }
    }

    image.mark_dirty();
    c.save()?;
    c.scale(w / sw as f64, h / sh as f64);
    c.set_source_surface(&image, 0.0, 0.0)?;
    c.source().set_filter(cairo::Filter::Bilinear);
    c.paint()?;
    c.restore()
}
fn ring_intersection(eye: V, axis: V, ray: V) -> Option<f64> {
    let denominator = ray.dot(axis);
    if denominator.abs() < 1e-9 {
        return None;
    }
    let distance = -eye.dot(axis) / denominator;
    if distance <= 0.0 {
        return None;
    }
    let radius = eye.add(ray.mul(distance)).length();
    (1.11..2.33).contains(&radius).then_some(distance)
}
fn shadow_coverage(signed_distance: f64, footprint: f64) -> f64 {
    1.0 - smooth((0.5 + signed_distance / footprint).clamp(0.0, 1.0))
}
fn saturn_ring_view(body: &SolarBody, cam: Camera, w: f64, h: f64) -> Option<gpu::RingView> {
    let axis = V::new(0.0, -body.tilt.sin(), body.tilt.cos());
    let u = V::new(1.0, 0.0, 0.0);
    let v = axis.cross(u);
    let mut left = w;
    let mut top = h;
    let mut right = 0.0f64;
    let mut bottom = 0.0f64;
    for step in 0..64 {
        let angle = step as f64 / 64.0 * TAU;
        let p = body
            .p
            .add(u.mul(angle.cos() * body.radius * 2.33))
            .add(v.mul(angle.sin() * body.radius * 2.33));
        if let Some((x, y, _)) = cam.view(p, w, h) {
            left = left.min(x);
            right = right.max(x);
            top = top.min(y);
            bottom = bottom.max(y);
        }
    }
    left = left.max(0.0);
    top = top.max(0.0);
    right = right.min(w);
    bottom = bottom.min(h);
    let width = right - left;
    let height = bottom - top;
    if width < 1.0 || height < 1.0 {
        return None;
    }
    let factor = (640.0 / width.max(height)).min(1.0);
    let sw = (width * factor).ceil() as usize;
    let sh = (height * factor).ceil() as usize;
    Some(gpu::RingView {
        left,
        top,
        width,
        height,
        sw,
        sh,
        viewport: (w, h),
    })
}
fn saturn_rings(
    c: &Context,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
    texture: &Texture,
) -> Result<(), Error> {
    let Some(view) = saturn_ring_view(body, cam, w, h) else {
        return Ok(());
    };
    let gpu::RingView {
        left,
        top,
        width,
        height,
        sw,
        sh,
        ..
    } = view;
    if let Some((image, x, y)) = gpu::rings(texture, body, cam, view) {
        c.set_source_surface(&image, x as f64, y as f64)?;
        return c.paint();
    }
    let axis = V::new(0.0, -body.tilt.sin(), body.tilt.cos());
    let mut image = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = image.stride() as usize;
    // Work in planet radii to avoid subtracting nearly equal AU coordinates.
    let eye = cam.eye.sub(body.p).mul(1.0 / body.radius);
    let sunlight = body.p.mul(-1.0).unit();
    let lighting = 0.42 + 0.58 * axis.dot(sunlight).abs().sqrt();
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        for y in 0..sh {
            for x in 0..sw {
                let px = left + (x as f64 + 0.5) * width / sw as f64;
                let py = top + (y as f64 + 0.5) * height / sh as f64;
                let ray = cam.direction(
                    (px - w * 0.5) / (h * 0.95 * cam.zoom),
                    (h * 0.5 - py) / (h * 0.95 * cam.zoom),
                );
                let Some(distance) = ring_intersection(eye, axis, ray) else {
                    continue;
                };
                let point = eye.add(ray.mul(distance));
                let radius = point.length();
                // The opaque sphere hides rings on its far side.
                let along = -eye.dot(ray);
                let discriminant = along * along - eye.dot(eye) + 1.0;
                if discriminant > 0.0
                    && along - discriminant.sqrt() > 0.0
                    && along - discriminant.sqrt() < distance
                {
                    continue;
                }
                let f = (radius - 1.11) / 1.22 * (texture.width - 1) as f64;
                let ix = f as usize;
                let frac = f.fract();
                let a = texture.pixels[texture.height / 2 * texture.width + ix];
                let b = texture.pixels
                    [texture.height / 2 * texture.width + (ix + 1).min(texture.width - 1)];
                // Cast the planet's actual shadow onto the ring plane.
                let toward_sun = point.dot(sunlight);
                let perpendicular = point.sub(sunlight.mul(toward_sun)).length();
                let footprint = (distance * width
                    / sw as f64
                    / (h * 0.95 * cam.zoom)
                    / ray.dot(axis).abs().max(0.03))
                .max(1e-6);
                let shadow = if toward_sun < 0.0 {
                    shadow_coverage(perpendicular - 1.0, footprint)
                } else {
                    0.0
                };
                let shade = lighting * (1.0 - 0.94 * shadow);
                let mut pixel = 0;
                for shift in [0, 8, 16, 24] {
                    let channel = ((a >> shift) & 255) as f64 * (1.0 - frac)
                        + ((b >> shift) & 255) as f64 * frac;
                    pixel |= ((channel * if shift == 24 { 1.0 } else { shade }) as u32) << shift;
                }
                let offset = y * stride + x * 4;
                data[offset..offset + 4].copy_from_slice(&pixel.to_ne_bytes());
            }
        }
    }
    image.mark_dirty();
    c.save()?;
    c.translate(left, top);
    c.scale(width / sw as f64, height / sh as f64);
    c.set_source_surface(&image, 0.0, 0.0)?;
    c.source().set_filter(cairo::Filter::Bilinear);
    c.paint()?;
    c.restore()?;
    Ok(())
}
fn destination_body(time: f64) -> Option<usize> {
    flight::destination(time)
}
fn moon_label_allowed(index: usize, time: f64) -> bool {
    moon_parent(index).is_none_or(|parent| flight::system(time) == Some(parent))
}
const LIGHT_KM_PER_SECOND: f64 = 299_792.458;
fn travel_speed_c(time: f64, day: f64) -> f64 {
    let dt = 0.05;
    let a = solar_camera_at(time - dt, day).eye;
    let b = solar_camera_at(time + dt, day).eye;
    b.sub(a).length() * AU_KM / (2.0 * dt * LIGHT_KM_PER_SECOND)
}
fn warp_factor(speed_c: f64) -> f64 {
    // TNG: v/c = W^(10/3) through Warp 9. Above 9, the published
    // scale was drawn, not specified by a single canonical equation.
    let warp9 = 9.0f64.powf(10.0 / 3.0);
    if speed_c <= warp9 {
        return speed_c.max(0.0).powf(0.3);
    }
    let anchors: [(f64, f64); 6] = [
        (9.0, warp9),
        (9.2, 1649.0),
        (9.6, 1909.0),
        (9.9, 3053.0),
        (9.99, 7912.0),
        (9.9999, 199516.0),
    ];
    for pair in anchors.windows(2) {
        let [(a, va), (b, vb)] = [pair[0], pair[1]];
        if speed_c <= vb {
            let t = (speed_c / va).ln() / (vb / va).ln();
            // Interpolate the remaining gap to 10 on a log scale. This is
            // an illustrative monotonic interpolation of the published points.
            return 10.0 - ((10.0 - a).ln() * (1.0 - t) + (10.0 - b).ln() * t).exp();
        }
    }
    (10.0 - 0.0001 * 199516.0 / speed_c).min(10.0 - f64::EPSILON * 8.0)
}
fn speed_text(speed_c: f64) -> String {
    if speed_c <= 1e-10 {
        "Full stop".to_owned()
    } else if speed_c < 0.005 {
        "<0.01 Impulse".to_owned()
    } else if speed_c < 1.0 {
        format!("{speed_c:.2} Impulse")
    } else {
        // One decimal cannot represent the asymptote; never round to Warp 10.
        format!("Warp {:.1}", warp_factor(speed_c).min(9.9))
    }
}
fn sun_halo(c: &Context, x: f64, y: f64, r: f64) -> Result<(), Error> {
    // Optical glare, not an inflated physical disc. Bounded core and broad,
    // faint falloff stay continuous as the solar disc resolves on approach.
    glow(c, x, y, 24.0 + r * 5.0, (1.0, 0.84, 0.58), 0.18)?;
    glow(c, x, y, 8.0 + r * 1.8, (1.0, 0.95, 0.80), 0.35)
}
fn draw_travel_speed(c: &Context, w: f64, h: f64, time: f64, day: f64) -> Result<(), Error> {
    let text = speed_text(travel_speed_c(time, day));
    c.save()?;
    c.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    c.set_font_size((h * 0.015).clamp(10.0, 16.0));
    let extents = c.text_extents(&text)?;
    let x = w - extents.width() - extents.x_bearing() - (w * 0.025).max(16.0);
    let y = h - (h * 0.045).max(20.0);
    c.set_source_rgba(0.0, 0.0, 0.0, 0.6);
    c.move_to(x + 1.0, y + 1.0);
    c.show_text(&text)?;
    c.set_source_rgba(0.75, 0.79, 0.84, 0.75);
    c.move_to(x, y);
    c.show_text(&text)?;
    c.restore()
}
const BODY_NAMES: [&str; 29] = [
    "Mercury",
    "Venus",
    "Earth",
    "Mars",
    "Jupiter",
    "Saturn",
    "Uranus",
    "Neptune",
    "Moon",
    "Sun",
    "Europa",
    "Enceladus",
    "Ganymede",
    "Io",
    "Callisto",
    "Mimas",
    "Tethys",
    "Dione",
    "Rhea",
    "Iapetus",
    "Miranda",
    "Ariel",
    "Umbriel",
    "Titania",
    "Oberon",
    "Triton",
    "Phobos",
    "Deimos",
    "Titan (infrared)",
];
fn body_unobscured(index: usize, bodies: &[SolarBody], camera: Camera) -> bool {
    let ray = bodies[index].p.sub(camera.eye);
    let distance = ray.length();
    let direction = ray.unit();
    bodies.iter().enumerate().all(|(j, other)| {
        if j == index {
            return true;
        }
        let v = other.p.sub(camera.eye);
        let along = v.dot(direction);
        let perpendicular = v.dot(v) - along * along;
        !(along > 0.0 && along < distance && perpendicular < other.radius * other.radius)
    })
}
fn label_font(radius: f64, h: f64) -> f64 {
    let scale = smooth((radius - 1.0) / 35.0);
    (h * 0.0175).clamp(14.0, 20.0) * (1.0 + 0.15 * scale)
}
fn visible_label(
    index: usize,
    bodies: &[SolarBody],
    camera: Camera,
    w: f64,
    h: f64,
) -> Option<(f64, f64, f64)> {
    let point = projected_label(index, bodies, camera, w, h)?;
    if moon_parent(index).is_some() && point.2 < 1.5 {
        return None;
    }
    Some(point)
}
fn projected_label(
    index: usize,
    bodies: &[SolarBody],
    camera: Camera,
    w: f64,
    h: f64,
) -> Option<(f64, f64, f64)> {
    let body = &bodies[index];
    if !body_unobscured(index, bodies, camera) {
        return None;
    }
    let (x, y, depth) = camera.view(body.p, w, h)?;
    if depth <= body.radius {
        return None;
    }
    let r =
        h * 0.95 * camera.zoom * body.radius / (depth * depth - body.radius * body.radius).sqrt();
    if x + r < 0.0 || x - r > w || y + r < 0.0 || y - r > h {
        return None;
    }
    Some((x, y, r))
}
fn label_visibility(
    rect: (f64, f64, f64, f64),
    index: usize,
    bodies: &[SolarBody],
    cam: Camera,
    w: f64,
    h: f64,
) -> f64 {
    const FADE_PIXELS: f64 = 16.0;
    let Some((subject_x, subject_y, depth)) = cam.view(bodies[index].p, w, h) else {
        return 0.0;
    };
    let mut clearance = FADE_PIXELS;
    for (other_index, body) in bodies.iter().enumerate() {
        let extent = body.radius * if body.map == 3 { 2.33 } else { 1.04 };
        if !cam.sphere_visible(body.p, extent, w, h) {
            continue;
        }
        let Some((x, y, z)) = cam.view(body.p, w, h) else {
            continue;
        };
        if z > depth || z <= body.radius {
            continue;
        }
        let r = h * 0.95 * cam.zoom * body.radius / (z * z - body.radius * body.radius).sqrt();
        if r < 0.8 {
            continue;
        }
        if other_index != index {
            // Fade before the object's center itself becomes occulted, even
            // when the text rectangle is still above the foreground limb.
            clearance = clearance.min((subject_x - x).hypot(subject_y - y) - r * 1.04);
        }
        if body.map == 3 {
            // Sample the actual ring plane around the text, including its fade
            // margin. Do not treat the whole ring radius as an opaque sphere.
            let eye = cam.eye.sub(body.p).mul(1.0 / body.radius);
            let axis = V::new(0.0, -body.tilt.sin(), body.tilt.cos());
            let expanded = (
                rect.0 - FADE_PIXELS,
                rect.1 - FADE_PIXELS,
                rect.2 + FADE_PIXELS * 2.0,
                rect.3 + FADE_PIXELS * 2.0,
            );
            for py in (0..=expanded.3.ceil() as usize).step_by(3) {
                for px in (0..=expanded.2.ceil() as usize).step_by(3) {
                    let sx = expanded.0 + px as f64;
                    let sy = expanded.1 + py as f64;
                    let ray = cam.direction(
                        (sx - w * 0.5) / (h * 0.95 * cam.zoom),
                        (h * 0.5 - sy) / (h * 0.95 * cam.zoom),
                    );
                    if ring_intersection(eye, axis, ray)
                        .is_some_and(|d| d * body.radius * ray.dot(cam.forward) < depth)
                    {
                        let gap = (sx - sx.clamp(rect.0, rect.0 + rect.2))
                            .hypot(sy - sy.clamp(rect.1, rect.1 + rect.3));
                        clearance = clearance.min(gap);
                    }
                }
            }
        }
        if other_index != index {
            let dx = x - x.clamp(rect.0, rect.0 + rect.2);
            let dy = y - y.clamp(rect.1, rect.1 + rect.3);
            clearance = clearance.min(dx.hypot(dy) - (r * 1.04 + 6.0));
        }
    }
    smooth(clearance / FADE_PIXELS)
}
fn label_clear_of_bodies(
    rect: (f64, f64, f64, f64),
    index: usize,
    bodies: &[SolarBody],
    cam: Camera,
    w: f64,
    h: f64,
) -> bool {
    label_visibility(rect, index, bodies, cam, w, h) > 0.0
}
fn navigation_candidates(
    time: f64,
    bodies: &[SolarBody],
    cam: Camera,
    w: f64,
    h: f64,
) -> Vec<(usize, f64, f64, f64)> {
    let destination = destination_body(time);
    let mut candidates: Vec<_> = (0..bodies.len())
        .filter_map(|i| {
            if !moon_label_allowed(i, time) {
                return None;
            }
            let (x, y, r) = if destination == Some(i) || i >= 29 {
                projected_label(i, bodies, cam, w, h)?
            } else {
                visible_label(i, bodies, cam, w, h)?
            };
            Some((i, x, y, r))
        })
        .collect();
    candidates.sort_by(|a, b| {
        (destination != Some(a.0))
            .cmp(&(destination != Some(b.0)))
            .then(b.3.total_cmp(&a.3))
            .then(a.0.cmp(&b.0))
    });
    candidates
}
fn label_edge_alpha(position: (f64, f64), size: (f64, f64), viewport: (f64, f64)) -> f64 {
    let (x, baseline) = position;
    let (width, font) = size;
    let (w, h) = viewport;
    let margin = (x - 4.0)
        .min(w - 4.0 - x - width)
        .min(baseline - font - 4.0)
        .min(h - font * 2.0 - baseline);
    smooth(margin / 32.0)
}
fn place_navigation_label(
    rect_size: (f64, f64),
    anchor: (f64, f64, f64),
    index: usize,
    bodies: &[SolarBody],
    cam: Camera,
    viewport: (f64, f64),
) -> Option<(f64, f64)> {
    let (width, font) = rect_size;
    let (x, y, r) = anchor;
    let (w, h) = viewport;
    let tx = x - width * 0.5;
    let ty = y - r * 1.06 - 16.0;
    if label_edge_alpha((tx, ty), (width, font), (w, h)) <= 0.0 {
        return None;
    }
    if label_clear_of_bodies(
        (tx - 2.0, ty - font, width + 4.0, font + 4.0),
        index,
        bodies,
        cam,
        w,
        h,
    ) {
        return Some((tx, ty));
    }
    None
}
fn draw_navigation(
    c: &Context,
    w: f64,
    h: f64,
    time: f64,
    cam: Camera,
    bodies: &[SolarBody],
) -> Result<(), Error> {
    c.save()?;
    c.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
    // Label only actual bodies in front of the camera and not occulted by
    // another sphere. No names are attached to backdrop stars.
    let candidates = navigation_candidates(time, bodies, cam, w, h);
    let mut placed = Vec::new();
    // Names may overlap, without displacing or suppressing each other.
    for (rank, &(i, x, y, r)) in candidates.iter().enumerate() {
        let font = label_font(r, h);
        c.set_font_size(font);
        let ext = c.text_extents(BODY_NAMES[i])?;
        let Some((tx, ty)) =
            place_navigation_label((ext.width(), font), (x, y, r), i, bodies, cam, (w, h))
        else {
            continue;
        };
        placed.push((rank, i, x, y, r, tx, ty));
    }
    placed.sort_by_key(|label| label.0);
    for (_, i, x, y, r, tx, ty) in placed {
        c.set_font_size(label_font(r, h));
        let font = label_font(r, h);
        let width = c.text_extents(BODY_NAMES[i])?.width();
        let alpha = 0.55
            * label_edge_alpha((tx, ty), (width, font), (w, h))
            * label_visibility(
                (tx - 2.0, ty - font, width + 4.0, font + 4.0),
                i,
                bodies,
                cam,
                w,
                h,
            );
        c.set_source_rgba(0.0, 0.0, 0.0, alpha * 0.35);
        c.move_to(tx + 1.0, ty + 1.0);
        c.show_text(BODY_NAMES[i])?;
        c.set_source_rgba(0.90, 0.93, 0.98, alpha);
        c.move_to(tx, ty);
        c.show_text(BODY_NAMES[i])?;
        if r < 1.0 {
            c.arc(x, y, 0.8, 0.0, TAU);
            c.fill()?;
        }
    }
    c.restore()
}
// Keep a trace of night-side airglow, with the stronger rim on the lit side.
fn atmosphere_strength(sunlight: f64) -> f64 {
    0.05 + 0.95 * sunlight.clamp(0.0, 1.0)
}
pub fn draw_solar(c: &Context, w: f64, h: f64, time: f64) -> Result<(), Error> {
    thread_local! {
        static ASSETS:Result<SolarAssets,Error>=SolarAssets::load();
        static BIG:Vec<Option<SpherePixel>>=sphere_geometry(448);
    }
    ASSETS.with(|assets| {
        BIG.with(|big| {
            let assets = assets.as_ref().map_err(|e| *e)?;
            let day = solar_epoch(time);
            let cam = solar_camera_at(time, day);
            let speed = travel_speed_c(time, day);
            sky_view(c, w, h, cam, assets, sky_bend_strength(speed))?;

            draw_peripheral_flow(c, w, h, time, speed)?;

            let scene_bodies = solar_bodies_at(time, day);
            let mut bodies = scene_bodies.iter().collect::<Vec<_>>();
            bodies.sort_by(|a, b| {
                b.p.sub(cam.eye)
                    .length()
                    .total_cmp(&a.p.sub(cam.eye).length())
            });
            for body in bodies {
                if !cam.sphere_visible(body.p, body.radius, w, h) {
                    if body.map == 3 && cam.sphere_visible(body.p, body.radius * 2.33, w, h) {
                        saturn_rings(c, body, cam, w, h, &assets.rings)?;
                    }
                    continue;
                }
                if uses_viewport_projection(body, cam) {
                    draw_close_body(c, assets, body, cam, w, h)?;
                    if body.map == 3 {
                        saturn_rings(c, body, cam, w, h, &assets.rings)?;
                    }
                    continue;
                }
                let Some((x, y, depth)) = cam.view(body.p, w, h) else {
                    continue;
                };
                let r = h * 0.95 * cam.zoom * body.radius
                    / (depth * depth - body.radius * body.radius)
                        .max(1e-24)
                        .sqrt();
                if x + r * 2.4 < 0.0 || x - r * 2.4 > w || y + r * 2.4 < 0.0 || y - r * 2.4 > h {
                    continue;
                }
                if r < 0.8 {
                    // Unresolved bodies remain points; their physical radii are never inflated.
                    if body.map == SUN_MAP {
                        sun_halo(c, x, y, r)?;
                        c.set_source_rgb(1.0, 0.97, 0.90);
                        c.arc(x, y, 1.4 - 0.6 * (r / 0.8), 0.0, TAU);
                    } else {
                        c.set_source_rgba(0.9, 0.85, 0.7, 0.28 * (r / 0.8).powi(2));
                        c.arc(x, y, 0.45, 0.0, TAU);
                    }
                    c.fill()?;
                    continue;
                }
                // Match small bodies to their projected pixel diameter, one pixel
                // at a time. No large discrete detail jumps during approach.
                let size = (2.0 * r).ceil().clamp(32.0, 2048.0) as usize;
                let image = if size == 448 {
                    photo_sphere(assets, big, size, body, cam)?
                } else {
                    photo_sphere(assets, &sphere_geometry(size), size, body, cam)?
                };
                let size = image.width() as usize;
                if body.map == SUN_MAP {
                    sun_halo(c, x, y, r)?;
                } else if body.map == 0 {
                    let atmosphere = cairo::RadialGradient::new(x, y, r * 0.99, x, y, r * 1.035);
                    atmosphere.add_color_stop_rgba(0.0, 0.20, 0.48, 0.95, 0.36);
                    atmosphere.add_color_stop_rgba(0.35, 0.15, 0.40, 0.90, 0.12);
                    atmosphere.add_color_stop_rgba(1.0, 0.08, 0.20, 0.50, 0.0);
                    // The scattering rim follows sunlight, rather than forming
                    // an equally bright blue outline on the night hemisphere.
                    let sunlight = body.p.mul(-1.0).unit();
                    let sx = sunlight.dot(cam.right);
                    let sy = -sunlight.dot(cam.up);
                    let projected = sx.hypot(sy).max(1e-6);
                    let extent = r / projected;
                    let mask = cairo::LinearGradient::new(
                        x - sx / projected * extent,
                        y - sy / projected * extent,
                        x + sx / projected * extent,
                        y + sy / projected * extent,
                    );
                    for (offset, light) in [(0.0, -1.0), (0.5, 0.0), (1.0, 1.0)] {
                        mask.add_color_stop_rgba(offset, 1.0, 1.0, 1.0, atmosphere_strength(light));
                    }
                    c.save()?;
                    c.arc(x, y, r * 1.035, 0.0, TAU);
                    c.clip();
                    c.set_source(&atmosphere)?;
                    c.mask(&mask)?;
                    c.restore()?;
                }
                c.save()?;
                c.translate(x, y);
                c.scale(2.0 * r / size as f64, 2.0 * r / size as f64);
                c.set_source_surface(&image, -(size as f64) * 0.5, -(size as f64) * 0.5)?;
                c.source().set_filter(cairo::Filter::Bilinear);
                c.paint()?;
                c.restore()?;
                if body.map == 3 {
                    saturn_rings(c, body, cam, w, h, &assets.rings)?;
                }
            }
            draw_navigation(c, w, h, time, cam, &scene_bodies)?;
            draw_travel_speed(c, w, h, time, day)?;
            Ok(())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sun_projection_is_continuous_across_all_axes() {
        let texture = SurfaceTexture::new(Texture {
            width: 64,
            height: 64,
            pixels: (0..64 * 64)
                .map(|i| ((i % 64 * 4) << 16) | ((i / 64 * 4) << 8))
                .collect(),
        });
        for i in 0..720 {
            let angle = i as f64 * TAU / 720.0;
            let sample =
                |a: f64| sun_surface_sample(&texture, V::new(a.cos(), a.sin(), 0.2).unit(), 0.0);
            let a = sample(angle - 1e-5);
            let b = sample(angle + 1e-5);
            for shift in [0, 8, 16] {
                assert!((((a >> shift) & 255) as i32 - ((b >> shift) & 255) as i32).abs() <= 1);
            }
        }
    }

    #[test]
    #[ignore = "offscreen photographic Sun evidence; requires OUTPOST_SOLAR_EVIDENCE_DIR and hardware GPU"]
    fn sun_projection_gpu_evidence() {
        let path = std::path::PathBuf::from(std::env::var("OUTPOST_SOLAR_EVIDENCE_DIR").unwrap());
        std::fs::create_dir_all(&path).unwrap();
        let assets = SolarAssets::load().unwrap();
        let body = solar_bodies_at(0.0, 2451545.0)
            .into_iter()
            .find(|b| b.map == SUN_MAP)
            .unwrap();
        for i in 0..8 {
            let angle = i as f64 * TAU / 8.0;
            let camera = Camera::new(
                V::new(angle.cos(), angle.sin(), 0.15)
                    .unit()
                    .mul(body.radius * 2.4),
                V::default(),
            );
            let (image, _, _) =
                gpu::shade(&assets, &body, camera, 960, 960).expect("hardware GPU required");
            image
                .write_to_png(
                    &mut std::fs::File::create(path.join(format!("sun-{i}.png"))).unwrap(),
                )
                .unwrap();
        }
        for (w, h) in [(2880, 1800), (3840, 2160)] {
            let start = std::time::Instant::now();
            for i in 0..90 {
                let angle = i as f64 * 0.001;
                let camera = Camera::new(
                    V::new(angle.cos(), angle.sin(), 0.15)
                        .unit()
                        .mul(body.radius * 2.4),
                    V::default(),
                );
                gpu::shade(&assets, &body, camera, w, h).unwrap();
            }
            println!(
                "Sun {w}x{h}: {} us/frame including readback",
                start.elapsed().as_micros() / 90
            );
        }
    }

    #[test]
    fn perspective_bounds_include_every_visible_sphere_pixel() {
        let w = 320;
        let h = 180;
        for center in [
            V::new(0.0, 0.0, 3.0),
            V::new(3.0, -1.0, 4.0),
            V::new(-4.0, 2.0, 3.0),
            V::new(0.0, 0.0, 0.5),
            V::new(0.0, 0.0, 64.0),
        ] {
            for zoom in [0.5, 1.0, 2.0] {
                let (x0, x1, y0, y1) = sphere_pixel_bounds(center, w, h, zoom);
                for y in 0..h {
                    for x in 0..w {
                        let ray = V::new(
                            (x as f64 + 0.5 - w as f64 * 0.5) / (h as f64 * 0.95 * zoom),
                            (h as f64 * 0.5 - y as f64 - 0.5) / (h as f64 * 0.95 * zoom),
                            1.0,
                        )
                        .unit();
                        let along = center.dot(ray);
                        if along > 0.0 && along * along - center.dot(center) + 1.0 >= 0.0 {
                            assert!(
                                x >= x0 && x < x1 && y >= y0 && y < y1,
                                "lost limb at {x},{y}"
                            );
                        }
                    }
                }
            }
        }
        let (x0, x1, y0, y1) = sphere_pixel_bounds(V::new(0.0, 0.0, 32.0), w, h, 1.0);
        assert!((x1 - x0) * (y1 - y0) < w * h / 100);
    }

    #[test]
    fn epoch_preserves_time_and_refreshes_only_at_loop_or_reset() {
        let mut state = None;
        let first = frozen_epoch(&mut state, 0.0, 43200.0);
        assert_eq!(first, 2440588.0);
        assert_eq!(frozen_epoch(&mut state, 100.0, 43300.0), first);
        let next = frozen_epoch(&mut state, JOURNEY_SECONDS, 43980.0);
        assert!(next > first);
        assert_eq!(
            frozen_epoch(&mut state, JOURNEY_SECONDS + 10.0, 44000.0),
            next
        );
        assert!(frozen_epoch(&mut state, 0.0, 44100.0) > next);
    }
    #[test]
    fn shadow_edges_have_fractional_pixel_coverage() {
        assert_eq!(shadow_coverage(-1.0, 0.1), 1.0);
        assert_eq!(shadow_coverage(1.0, 0.1), 0.0);
        assert!((shadow_coverage(0.0, 0.1) - 0.5).abs() < 1e-12);
        let mut last = 1.0;
        for i in 0..=100 {
            let value = shadow_coverage(-0.05 + i as f64 * 0.001, 0.1);
            assert!(value <= last && last - value < 0.02);
            last = value;
        }
    }

    #[test]
    fn close_earth_stripes_are_deterministic_and_follow_camera_motion() {
        let assets = SolarAssets::load().unwrap();
        let day = 2461396.5;
        let render = |t| {
            let body = &solar_bodies_at(t, day)[2];
            let image = ImageSurface::create(Format::ARgb32, 1280, 800).unwrap();
            let c = Context::new(&image).unwrap();
            let direction = V::new((t * 0.01).cos(), (t * 0.01).sin(), 0.0);
            let cam = Camera::new(body.p.add(direction.mul(body.radius * 1.08)), body.p);
            draw_close_body(&c, &assets, body, cam, 1280.0, 800.0).unwrap();
            let mut pixels = Vec::new();
            image
                .with_data(|bytes| pixels.extend_from_slice(bytes))
                .unwrap();
            pixels
        };
        let a = render(289.0);
        assert_eq!(a, render(289.0));
        assert_ne!(a, render(290.0));
        assert!(a.as_chunks::<4>().0.iter().filter(|p| p[3] != 0).count() > 400_000);
    }
    #[test]
    fn distant_sky_ignores_camera_translation_but_tracks_rotation() {
        let assets = SolarAssets::load().unwrap();
        let camera = Camera::new(V::new(1.0, 2.0, 3.0), V::new(2.0, 2.0, 3.0));
        let render = |camera, bend| {
            let image = ImageSurface::create(Format::ARgb32, 240, 150).unwrap();
            let c = Context::new(&image).unwrap();
            sky_view(&c, 240.0, 150.0, camera, &assets, bend).unwrap();
            let mut pixels = Vec::new();
            image
                .with_data(|data| pixels.extend_from_slice(data))
                .unwrap();
            pixels
        };
        for bend in [0.0, 0.1] {
            let reference = render(camera, bend);
            for offset in [V::new(0.0, 1000.0, 0.0), V::new(500.0, 0.0, 200.0)] {
                let translated = Camera {
                    eye: camera.eye.add(offset),
                    ..camera
                };
                assert_eq!(
                    reference,
                    render(translated, bend),
                    "stellar parallax from translation"
                );
            }
            let rotated = Camera::new(camera.eye, camera.eye.add(V::new(0.0, 1.0, 0.0)));
            assert_ne!(reference, render(rotated, bend));
        }
    }
    #[test]
    fn sun_departure_has_no_single_frame_disc_expansion() {
        let image = ImageSurface::create(Format::ARgb32, 240, 150).unwrap();
        let c = Context::new(&image).unwrap();
        let mut previous: Option<f64> = None;
        let (begin, end) = flight::solar_departure_window();
        for frame in 0..=((end - begin) * 30.0) as usize {
            let t = begin + frame as f64 / 30.0;
            draw_solar(&c, 240.0, 150.0, t).unwrap();
            let mut area = 0.0;
            image
                .with_data(|bytes| {
                    area = bytes
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| {
                            let pixel = u32::from_ne_bytes(**p);
                            let r = (pixel >> 16) & 255;
                            let g = (pixel >> 8) & 255;
                            let b = pixel & 255;
                            r > 140 && g > 95 && r * 10 > b * 14
                        })
                        .count() as f64
                        / (240.0 * 150.0);
                })
                .unwrap();
            if frame == 0 {
                assert!(area > 0.1, "regression must start with the Sun visible");
            }
            if let Some(last) = previous {
                assert!(
                    (area - last).abs() < 0.04,
                    "solar disc jumps at {t}: {last} -> {area}"
                );
            }
            previous = Some(area);
        }
        assert!(previous.unwrap() < 0.01);
    }
    #[test]
    fn sphere_silhouettes_have_subpixel_coverage_without_growing() {
        for size in [32, 129, 700] {
            let pixels = sphere_geometry(size);
            let area: f64 = pixels.iter().flatten().map(|p| p.alpha).sum();
            let ideal = PI * (size as f64 * 0.5).powi(2);
            assert!((area - ideal).abs() < size as f64 * 0.08);
            assert!(
                pixels
                    .iter()
                    .flatten()
                    .filter(|p| p.alpha > 0.0 && p.alpha < 1.0)
                    .count()
                    > size
            );
            assert_eq!(pixels[(size / 2) * size + size / 2].unwrap().alpha, 1.0);
        }
    }
    #[test]
    fn viewport_silhouette_has_partial_pixels_and_opaque_interior() {
        let assets = SolarAssets::load().unwrap();
        let body = &solar_bodies_at(180.0, 2461396.5)[2];
        let cam = Camera::new(body.p.add(V::new(body.radius * 4.0, 0.0, 0.0)), body.p);
        let image = ImageSurface::create(Format::ARgb32, 800, 600).unwrap();
        let c = Context::new(&image).unwrap();
        draw_close_body(&c, &assets, body, cam, 800.0, 600.0).unwrap();
        image
            .with_data(|bytes| {
                let alpha: Vec<u8> = bytes.as_chunks::<4>().0.iter().map(|p| p[3]).collect();
                assert_eq!(alpha[300 * 800 + 400], 255);
                assert_eq!(alpha[0], 0);
                assert!(alpha.iter().filter(|a| **a > 0 && **a < 255).count() > 400);
                let area = alpha.iter().map(|a| *a as f64 / 255.0).sum::<f64>();
                let radius = 600.0 * 0.95 / 15.0f64.sqrt();
                assert!((area - PI * radius * radius).abs() < 100.0);
            })
            .unwrap();
    }
    #[test]
    fn earth_source_retains_real_detail_above_the_old_four_k_map() {
        let map = SurfaceTexture::new(Texture::load(MAPS[0]).unwrap());
        assert_eq!((map.levels[0].width, map.levels[0].height), (16384, 8192));
        let clouds = Texture::load(CLOUD_BYTES).unwrap();
        assert_eq!((clouds.width, clouds.height), (8192, 4096));
        // Sample real land near the Nile: the new source must contain detail
        // that would actually disappear at the previous 4096-wide resolution.
        let mut difference = 0.0;
        for y in 0..96 {
            for x in 0..96 {
                let u = 0.575 + x as f64 / 16384.0;
                let v = 0.35 + y as f64 / 8192.0;
                let fine = map.sample(u, v, 0.0);
                let coarse = map.sample(u, v, 2.0);
                for shift in [0, 8, 16] {
                    difference +=
                        (((fine >> shift) & 255) as f64 - ((coarse >> shift) & 255) as f64).abs();
                }
            }
        }
        assert!(difference / (96.0 * 96.0 * 3.0) > 1.0);
    }

    #[test]
    fn natural_bodies_only_and_close_ray_cache_preserve_scene_geometry() {
        assert!(flight::BODIES.iter().all(|body| *body < 29));
        assert_eq!(solar_bodies(0.0).len(), 29);
        assert!(viewport_rays(usize::MAX, 2, 1.6, 1.0).is_none());
        let rays = viewport_rays(64, 40, 1.6, 1.0).unwrap();
        let cam = Camera::new(V::new(1.0, 2.0, 3.0), V::default());
        for y in 0..40 {
            for x in 0..64 {
                let local = rays[y * 64 + x];
                let cached = cam
                    .right
                    .mul(local.x)
                    .add(cam.up.mul(local.y))
                    .add(cam.forward.mul(local.z));
                let direct = cam.direction(
                    ((x as f64 + 0.5) / 64.0 - 0.5) * 1.6 / 0.95,
                    (0.5 - (y as f64 + 0.5) / 40.0) / 0.95,
                );
                assert!(cached.sub(direct).length() < 1e-12);
            }
        }
    }
    #[test]
    fn earth_night_rim_is_dim_and_mimas_has_a_close_visit() {
        assert_eq!(atmosphere_strength(-1.0), 0.05);
        assert_eq!(atmosphere_strength(0.0), 0.05);
        assert_eq!(atmosphere_strength(1.0), 1.0);
        assert!(atmosphere_strength(-0.5) < atmosphere_strength(0.5) * 0.1);
        assert!(flight::BODIES.contains(&15));
        assert_eq!(moon_parent(15), Some(5));
        assert_eq!(solar_bodies(0.0)[15].map, 14);
    }
    #[test]
    fn major_moon_catalog_has_distinct_maps_and_real_separations() {
        let bodies = solar_bodies(0.0);
        assert_eq!(bodies.len(), BODY_NAMES.len());
        assert_eq!(context_companions(4).len(), 4);
        assert_eq!(context_companions(5).len(), 7);
        assert_eq!(context_companions(6).len(), 5);
        assert!(flight::BODIES.iter().all(|i| moon_parent(*i) != Some(6)));
        assert_eq!(context_companions(3).len(), 2);
        let mut maps = std::collections::HashSet::new();
        for (n, moon) in MOONS.iter().enumerate() {
            assert!(maps.insert(moon.map));
            assert!(moon.map < MAPS.len());
            let gap = bodies[n + 10].p.sub(bodies[moon.parent].p).length() * AU_KM;
            assert!((gap - moon.orbit).abs() < 1e-6);
            assert!((bodies[n + 10].radius * AU_KM - moon.radius).abs() < 1e-8);
        }
        assert!(
            MAPS[20] != MAPS[23],
            "Oberon must not reuse NASA's erroneous Ariel JPEG link"
        );
        assert!(BODY_NAMES[28].contains("infrared"));
    }
    #[test]
    fn earth_shader_pole_has_real_obliquity_without_double_tilt() {
        let earth = &solar_bodies_at(0.0, 2451545.0)[2];
        let (st, ct) = earth.tilt.sin_cos();
        let pole = V::new(0.0, -st, ct);
        assert!((pole.z.acos().to_degrees() - 23.43928).abs() < 1e-10);
        // Apply the same inverse rotation as BodyShading: geographic north
        // lands exactly on the texture's north pole, with no second tilt.
        let equatorial_y = pole.y * ct + pole.z * st;
        let equatorial_z = -pole.y * st + pole.z * ct;
        assert!(equatorial_y.abs() < 1e-12);
        assert!((equatorial_z - 1.0).abs() < 1e-12);
    }
    #[test]
    fn earth_orientation_matches_utc_and_seasons() {
        let j2000 = 2451545.0;
        assert!(
            (ephemeris::greenwich_sidereal_angle(j2000).to_degrees() - 280.46061837).abs() < 1e-8
        );
        let longitude = |day: f64| {
            let earth = &solar_bodies_at(0.0, day)[2];
            let n = earth.p.mul(-1.0).unit();
            let y = n.y * earth.tilt.cos() + n.z * earth.tilt.sin();
            (y.atan2(n.x) + earth.spin * TAU + PI).rem_euclid(TAU) - PI
        };
        assert!(longitude(j2000).abs().to_degrees() < 4.0); // Greenwich near noon.
        assert!((longitude(j2000 - 0.5).abs().to_degrees() - 180.0).abs() < 4.0);
        let first = solar_bodies_at(0.0, j2000)[2].spin;
        let later = solar_bodies_at(60.0, j2000)[2].spin;
        assert!(((first - later) * TAU - TAU * 60.0 / 86164.09).abs() < 1e-7);
        for (day, sign) in [(2460483.5, 1.0), (2460665.5, -1.0)] {
            let earth = &solar_bodies_at(0.0, day)[2];
            let sun = earth.p.mul(-1.0).unit();
            let declination = (-sun.y * earth.tilt.sin() + sun.z * earth.tilt.cos()).asin();
            assert!(declination.to_degrees() * sign > 23.0);
        }
    }

    #[test]
    fn body_sizes_and_orbit_distances_use_real_units() {
        let day = 2461396.5;
        let bodies = solar_bodies_at(0.0, day);
        for (i, body) in bodies.iter().take(8).enumerate() {
            let p = ephemeris::position(i, day);
            assert!(body.p.sub(V::new(p[0], p[1], p[2])).length() < 1e-12);
        }
        assert!((bodies[2].radius * AU_KM / 6378.0 - BODY_SCALE).abs() < 1e-12);
        assert!((bodies[8].radius * AU_KM / 1737.5 - BODY_SCALE * MOON_VISUAL_SCALE).abs() < 1e-12);
        assert!((bodies[9].radius * AU_KM / 695700.0 - BODY_SCALE).abs() < 1e-12);
    }
    #[test]
    fn full_disc_framing_scales_by_size_and_includes_saturn_rings() {
        let bodies = solar_bodies(0.0);
        for body in &bodies {
            let extent = framing_radius(body.radius);
            let distance = viewing_distance(body.radius);
            let fraction = 1.9 * extent / (distance * distance - extent * extent).sqrt();
            assert!((fraction - framing_fraction(body.radius)).abs() < 1e-10);
            assert!((0.119..=0.901).contains(&fraction));
        }
        assert!((framing_fraction(SUN_RADIUS) - 0.9).abs() < 1e-10);
        assert!((framing_fraction(bodies[11].radius) - 0.12).abs() < 1e-10);
        assert!(framing_fraction(bodies[8].radius) < framing_fraction(bodies[2].radius));
        assert!(framing_fraction(bodies[2].radius) < framing_fraction(bodies[4].radius));
    }

    #[test]
    fn surface_minification_removes_checkerboard_aliasing() {
        let source = Texture {
            width: 128,
            height: 64,
            pixels: (0..128 * 64)
                .map(|i| {
                    if (i % 128 + i / 128) % 2 == 0 {
                        0xffffff
                    } else {
                        0
                    }
                })
                .collect(),
        };
        let map = SurfaceTexture::new(source);
        let lod = map.lod(16);
        for i in 0..100 {
            let rgb = map.sample(i as f64 / 99.0, 0.5, lod);
            assert_eq!(rgb, 0x7f7f7f);
        }
        let a = map.sample(0.3, 0.4, 0.9999);
        let b = map.sample(0.3, 0.4, 1.0001);
        assert!(((a & 255) as i32 - (b & 255) as i32).abs() <= 1);
    }
    #[test]
    fn sky_brightness_does_not_adapt_to_sun_direction() {
        let assets = SolarAssets::load().unwrap();
        let render = |eye: V, bend: f64| {
            let image = ImageSurface::create(Format::ARgb32, 320, 200).unwrap();
            let context = Context::new(&image).unwrap();
            sky_view(
                &context,
                320.0,
                200.0,
                Camera::new(eye, eye.add(V::new(1.0, 0.0, 0.0))),
                &assets,
                bend,
            )
            .unwrap();
            let mut pixels = Vec::new();
            image
                .with_data(|bytes| pixels.extend_from_slice(bytes))
                .unwrap();
            pixels
        };
        assert_eq!(
            render(V::new(-1.0, 0.0, 0.0), 0.0),
            render(V::new(1.0, 0.0, 0.0), 0.0)
        );
        let bent = render(V::default(), sky_bend_strength(100.0));
        assert_ne!(render(V::default(), 0.0), bent);
        assert_eq!(render(V::default(), sky_bend_strength(100.0)), bent);
    }
    #[test]
    fn labels_are_readable_and_follow_visibility() {
        assert!(label_font(0.001, 800.0) >= 14.0);
        assert!(label_font(40.0, 800.0) > label_font(0.001, 800.0));
        let time = flight::encounter_time(8);
        let bodies = solar_bodies(time);
        let camera = solar_camera(time);
        assert!(visible_label(8, &bodies, camera, 1280.0, 800.0).is_some());
        assert!(visible_label(10, &bodies, camera, 1280.0, 800.0).is_none());
        assert!(visible_label(12, &bodies, camera, 1280.0, 800.0).is_none());
        let away = Camera::new(camera.eye, camera.eye.add(camera.forward.mul(-1.0)));
        assert!(visible_label(8, &bodies, away, 1280.0, 800.0).is_none());
    }

    #[test]
    fn label_rectangle_hides_before_background_body_is_occulted() {
        let mut bodies = solar_bodies(0.0);
        bodies.truncate(2);
        bodies[0].p = V::new(3.0, 0.0, 0.0);
        bodies[0].radius = 1.0;
        bodies[1].p = V::new(6.0, 2.5, 0.0);
        bodies[1].radius = 0.01;
        let cam = Camera::new(V::default(), V::new(1.0, 0.0, 0.0));
        assert!(body_unobscured(1, &bodies, cam));
        assert!(!label_clear_of_bodies(
            (500.0, 390.0, 150.0, 20.0),
            1,
            &bodies,
            cam,
            1280.0,
            800.0
        ));
        assert!(label_clear_of_bodies(
            (10.0, 10.0, 100.0, 20.0),
            1,
            &bodies,
            cam,
            1280.0,
            800.0
        ));
    }

    #[test]
    fn body_labels_fade_at_every_screen_edge_without_moving() {
        let size = (80.0, 16.0);
        let viewport = (1280.0, 800.0);
        for gap in [0.0, 8.0, 16.0, 24.0, 32.0] {
            let expected = smooth(gap / 32.0);
            for position in [
                (4.0 + gap, 400.0),
                (1196.0 - gap, 400.0),
                (600.0, 20.0 + gap),
                (600.0, 768.0 - gap),
            ] {
                assert!((label_edge_alpha(position, size, viewport) - expected).abs() < 1e-12);
            }
        }
        assert_eq!(label_edge_alpha((600.0, 400.0), size, viewport), 1.0);
        assert_eq!(label_edge_alpha((-10.0, 400.0), size, viewport), 0.0);
    }
    #[test]
    fn label_occlusion_fades_before_the_limb_and_recovers_symmetrically() {
        let mut bodies = solar_bodies(0.0);
        bodies.truncate(2);
        bodies[0].p = V::new(10.0, 0.0, 0.0);
        bodies[0].radius = 1.0;
        bodies[0].map = 0;
        bodies[1].p = V::new(20.0, 8.0, 0.0);
        bodies[1].radius = 0.1;
        let cam = Camera::new(V::default(), V::new(1.0, 0.0, 0.0));
        let (x, y, z) = cam.view(bodies[0].p, 1280.0, 800.0).unwrap();
        let limb = 800.0 * 0.95 / (z * z - 1.0).sqrt() * 1.04 + 6.0;
        let alpha = |gap: f64| {
            label_visibility(
                (x + limb + gap, y - 5.0, 40.0, 10.0),
                1,
                &bodies,
                cam,
                1280.0,
                800.0,
            )
        };
        assert_eq!(alpha(-1.0), 0.0);
        assert!(alpha(0.0) < 1e-12);
        assert!(alpha(4.0) > 0.0 && alpha(4.0) < alpha(8.0));
        assert!((alpha(8.0) - 0.5).abs() < 1e-10);
        assert_eq!(alpha(16.0), 1.0);
        assert!((alpha(4.0) + alpha(12.0) - 1.0).abs() < 1e-10);
    }
    #[test]
    fn visible_planet_labels_persist_during_viewing_and_travel() {
        let bodies = solar_bodies(0.0);
        for tick in 0..JOURNEY_SECONDS as usize {
            let time = tick as f64;
            let cam = solar_camera(time);
            let candidates = navigation_candidates(time, &bodies, cam, 1280.0, 800.0);
            for index in (0..8).chain(std::iter::once(9)) {
                assert_eq!(
                    candidates.iter().any(|c| c.0 == index),
                    projected_label(index, &bodies, cam, 1280.0, 800.0).is_some()
                );
            }
        }
        let cam = solar_camera(flight::FINALE + 45.0);
        // The same camera must label all eight planets even outside overview.
        for time in [30.0, 186.0, 370.0, flight::FINALE + 45.0] {
            let candidates = navigation_candidates(time, &bodies, cam, 1280.0, 800.0);
            assert!((0..8).all(|i| candidates.iter().any(|c| c.0 == i)));
        }
    }

    #[test]
    fn moon_uses_real_size_and_orbital_distance() {
        let bodies = solar_bodies(0.0);
        assert!((bodies[8].radius / bodies[2].radius - 0.2724).abs() < 0.001);
        let gap = bodies[8].p.sub(bodies[2].p).length() * AU_KM;
        assert!((350000.0..410000.0).contains(&gap));
    }
    #[test]
    fn translucent_labels_accept_overlapping_fixed_rectangles() {
        let mut bodies = solar_bodies(0.0);
        bodies.truncate(2);
        bodies[0].p = V::new(10.0, -0.03, 0.0);
        bodies[1].p = V::new(20.0, 0.06, 0.0);
        for b in &mut bodies {
            b.radius = 1e-6;
        }
        let cam = Camera::new(V::default(), V::new(1.0, 0.0, 0.0));
        let candidates = navigation_candidates(flight::FINALE + 45.0, &bodies, cam, 1280.0, 800.0);
        assert_eq!(candidates.len(), 2);
        let rects: Vec<_> = candidates
            .iter()
            .map(|&(i, x, y, r)| {
                let pos = place_navigation_label(
                    (100.0, 14.0),
                    (x, y, r),
                    i,
                    &bodies,
                    cam,
                    (1280.0, 800.0),
                )
                .unwrap();
                assert!((pos.0 + 50.0 - x).abs() < 1e-10 && pos.1 < y - r);
                pos
            })
            .collect();
        assert!((rects[0].0 - rects[1].0).abs() < 100.0);
        assert!((rects[0].1 - rects[1].1).abs() < 14.0);
    }

    #[test]
    fn speed_labels_use_two_decimals_and_preserve_nonzero_motion() {
        for (speed, text) in [
            (0.0, "Full stop"),
            (0.124, "0.12 Impulse"),
            (0.00001, "<0.01 Impulse"),
            (0.00999, "0.01 Impulse"),
            (0.01, "0.01 Impulse"),
            (0.125, "0.12 Impulse"),
            (0.374, "0.37 Impulse"),
            (0.375, "0.38 Impulse"),
            (0.625, "0.62 Impulse"),
            (0.875, "0.88 Impulse"),
            (1.0, "Warp 1.0"),
            (3053.0, "Warp 9.9"),
            (1e9, "Warp 9.9"),
        ] {
            assert_eq!(speed_text(speed), text);
        }
    }

    #[test]
    fn tng_warp_factors_are_nonlinear_and_never_display_ten() {
        for (v, w) in [
            (1.0, 1.0),
            (1024.0, 8.0),
            (1516.381107, 9.0),
            (1909.0, 9.6),
            (3053.0, 9.9),
            (7912.0, 9.99),
        ] {
            assert!((warp_factor(v) - w).abs() < 0.00001);
        }
        assert_eq!(speed_text(36.9), "Warp 3.0");
        assert!(!speed_text(1e30).contains("10."));
        let mut previous = 0.0;
        for i in 0..1000 {
            let factor = warp_factor(10.0f64.powf(i as f64 / 100.0));
            assert!(factor >= previous && factor < 10.0);
            previous = factor;
        }
    }

    #[test]
    fn peripheral_motion_changes_edge_pixels_without_touching_center() {
        let render = |time, speed| {
            let image = ImageSurface::create(Format::ARgb32, 320, 200).unwrap();
            draw_peripheral_flow(&Context::new(&image).unwrap(), 320.0, 200.0, time, speed)
                .unwrap();
            let mut pixels = Vec::new();
            image
                .with_data(|data| pixels.extend_from_slice(data))
                .unwrap();
            pixels
        };
        let a = render(0.0, 100.0);
        for t in [0.25, 0.5, 0.75] {
            render(t, 100.0);
        }
        let b = render(1.0, 100.0);
        assert_ne!(a, b);
        assert_eq!(b, render(1.0, 100.0));
        for y in 40..160 {
            for x in 64..256 {
                assert_eq!(&b[(y * 320 + x) * 4..(y * 320 + x + 1) * 4], &[0; 4]);
            }
        }
        assert!(render(0.0, 0.0).iter().all(|pixel| *pixel == 0));
    }
    #[test]
    fn peripheral_stars_stay_at_edges_and_flow_without_speed_change_jumps() {
        for i in 0..144 {
            for step in 0..100 {
                let (x, y, alpha) = peripheral_star(i, step as f64 / 100.0);
                assert!(x.abs().max(y.abs()) >= 0.64 - 1e-12);
                assert!((0.0..=1.0).contains(&alpha));
            }
        }
        let mut slow = PeripheralFlow::default();
        let mut fast = PeripheralFlow::default();
        slow.advance(0.0, 2.0);
        fast.advance(0.0, 100.0);
        for i in 1..=60 {
            slow.advance(i as f64 / 60.0, 2.0);
            fast.advance(i as f64 / 60.0, 100.0);
        }
        assert!(fast.phase > slow.phase && fast.phase < 0.065);
        let before = slow.phase;
        assert_eq!(slow.advance(1.0, 1000.0), before);
        let after = slow.advance(1.0 + 1.0 / 60.0, 1000.0);
        assert!(after - before < 0.065 / 60.0);
        let mut still = PeripheralFlow::default();
        still.advance(0.0, 0.0);
        assert_eq!(still.advance(0.1, 0.0), 0.0);
        assert_eq!(peripheral_strength(1.0), 0.0);
        assert_eq!(slow.advance(0.0, 0.0), 0.0);
    }
    #[test]
    fn sky_lensing_is_subtle_monotone_and_registered() {
        assert_eq!(sky_bend_strength(0.0), 0.0);
        assert_eq!(sky_bend_strength(1.0), 0.0);
        let mut prior = 0.0;
        for speed in [1.1, 2.0, 10.0, 100.0, 1000.0, 10000.0] {
            let bend = sky_bend_strength(speed);
            assert!(bend > prior && bend < 0.12);
            prior = bend;
            assert_eq!(sky_source_position(0.0, 0.0, bend), (0.0, 0.0));
            for x in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                for y in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let (sx, sy) = sky_source_position(x, y, bend);
                    let (dx, dy) = sky_display_position(sx, sy, bend);
                    assert!((dx - x).abs() < 1e-9 && (dy - y).abs() < 1e-9);
                }
            }
            let center = sky_source_position(0.1, 0.0, bend).0 - 0.1;
            let edge = sky_source_position(1.0, 0.0, bend).0 - 1.0;
            assert!(center < edge * 0.002);
        }
    }

    #[test]
    fn labels_reject_hidden_bodies() {
        let body = |x, r| SolarBody {
            p: V::new(x, 0.0, 0.0),
            radius: r,
            map: 0,
            tilt: 0.0,
            spin: 0.0,
        };
        let bodies = [body(3.0, 1.0), body(6.0, 1.0)];
        let camera = Camera::new(V::default(), V::new(1.0, 0.0, 0.0));
        assert!(body_unobscured(0, &bodies, camera));
        assert!(!body_unobscured(1, &bodies, camera));
    }

    #[test]
    fn galactic_exposure_preserves_black_and_reveals_faint_detail() {
        assert_eq!(galactic_channel(0.0, 10.0), 0);
        assert!(galactic_channel(16.0, 10.0) > galactic_channel(16.0, 5.0));
        assert!(galactic_channel(0.5, 10.0) > 0);
    }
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
    fn texture_projection_error_is_below_a_fifth_of_a_texel() {
        for step in 0..10000 {
            let angle = -PI + TAU * step as f64 / 10000.0;
            assert!((texture_atan2(angle.sin(), angle.cos()) - angle).abs() < 0.0003);
            let v = step as f64 / 5000.0 - 1.0;
            assert!((texture_asin(v) - v.asin()).abs() < 0.0003);
        }
    }

    #[test]
    fn ring_projection_occludes_the_far_side_and_has_clear_exterior() {
        let assets = SolarAssets::load().unwrap();
        let bodies = solar_bodies(0.0);
        let camera = Camera::new(
            bodies[5].p.add(V::new(4.0, 0.0, 1.5).mul(bodies[5].radius)),
            bodies[5].p,
        );
        let mut surface = ImageSurface::create(Format::ARgb32, 640, 400).unwrap();
        {
            let c = Context::new(&surface).unwrap();
            saturn_rings(&c, &bodies[5], camera, 640.0, 400.0, &assets.rings).unwrap();
        }
        let stride = surface.stride() as usize;
        let (x, y, _) = camera.view(bodies[5].p, 640.0, 400.0).unwrap();
        let data = surface.data().unwrap();
        assert_eq!(data[3], 0);
        assert_eq!(data[y as usize * stride + x as usize * 4 + 3], 0);
        assert!(
            data.as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[3] > 100)
                .count()
                > 1000
        );
    }
    #[test]
    fn planets_are_opaque_inside_and_transparent_outside() {
        let assets = SolarAssets::load().unwrap();
        let geo = sphere_geometry(96);
        let bodies = solar_bodies(0.0);
        let body = &bodies[2];
        let mut image = photo_sphere(
            &assets,
            &geo,
            96,
            body,
            Camera::new(
                body.p.add(V::new(viewing_distance(body.radius), 0.0, 0.0)),
                body.p,
            ),
        )
        .unwrap();
        let stride = image.stride() as usize;
        let data = image.data().unwrap();
        assert_eq!(data[3], 0);
        assert_eq!(data[48 * stride + 48 * 4 + 3], 255);
        assert!(MAPS.iter().all(|bytes| Texture::load(bytes).is_ok()));
    }
}
