//! CPU-only solar travel and softened Newtonian gravity, shared by previews and output.
use cairo::{Context, Error, Format, ImageSurface};
#[path = "solar_ephemeris.rs"]
mod ephemeris;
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
const OPENING_DISTANCE: f64 = 400.0;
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
const CRAFT_MAP: usize = 100;
// Continuous viewing passes, with extra Earth/Moon circles and major moon stops.
pub(super) const JOURNEY_SECONDS: f64 = 1136.0;
const TRANSFER_SECONDS: f64 = 20.0;
#[cfg(test)]
const TURN_PHASE: f64 = 0.0;
const CLEARANCE_SECONDS: f64 = 8.0;
const CRUISE_BLEND_PHASE: f64 = 0.4;
// Finish aiming with clearance, not several seconds before flight begins.
const AIM_PHASE: f64 = 1.0;
const FINALE_START: f64 = 1056.0;
const MOON_VISUAL_SCALE: f64 = 1.0;
const SUN_RADIUS: f64 = 695700.0 / AU_KM * BODY_SCALE;
#[derive(Clone, Copy)]
struct Visit {
    body: usize,
    start: f64,
    end: f64,
}
const VISITS: [Visit; 20] = [
    Visit {
        body: 9,
        start: 0.0,
        end: 52.0,
    },
    Visit {
        body: 0,
        start: 52.0,
        end: 104.0,
    },
    Visit {
        body: 1,
        start: 104.0,
        end: 156.0,
    },
    Visit {
        body: 2,
        start: 156.0,
        end: 258.0,
    },
    Visit {
        body: 8,
        start: 258.0,
        end: 448.0,
    },
    Visit {
        body: 3,
        start: 448.0,
        end: 500.0,
    },
    Visit {
        body: 4,
        start: 500.0,
        end: 560.0,
    },
    Visit {
        body: 13,
        start: 560.0,
        end: 590.0,
    },
    Visit {
        body: 10,
        start: 590.0,
        end: 620.0,
    },
    Visit {
        body: 12,
        start: 620.0,
        end: 650.0,
    },
    Visit {
        body: 14,
        start: 650.0,
        end: 694.0,
    },
    Visit {
        body: 5,
        start: 694.0,
        end: 754.0,
    },
    Visit {
        body: 15,
        start: 754.0,
        end: 784.0,
    },
    Visit {
        body: 11,
        start: 784.0,
        end: 814.0,
    },
    Visit {
        body: 18,
        start: 814.0,
        end: 844.0,
    },
    Visit {
        body: 28,
        start: 844.0,
        end: 874.0,
    },
    Visit {
        body: 19,
        start: 874.0,
        end: 918.0,
    },
    Visit {
        body: 6,
        start: 918.0,
        end: 978.0,
    },
    Visit {
        body: 7,
        start: 978.0,
        end: 1038.0,
    },
    Visit {
        body: 25,
        start: 1038.0,
        end: 1056.0,
    },
];
fn transfer_seconds(index: usize) -> f64 {
    if index + 1 == VISITS.len() {
        0.0
    } else if moon_parent(VISITS[index + 1].body).is_some() {
        6.0
    } else {
        TRANSFER_SECONDS
    }
}
fn opening_direction() -> V {
    V::new(0.25, -0.90, 0.0).unit()
}
#[cfg(test)]
fn close_pose(body: &SolarBody, phase: f64) -> (V, V) {
    let u = smooth(phase);
    if body.map == SUN_MAP {
        let angle = u * 1.8;
        let d = opening_direction();
        let dir = V::new(
            d.x * angle.cos() - d.y * angle.sin(),
            d.x * angle.sin() + d.y * angle.cos(),
            d.z,
        )
        .unit();
        return (
            dir.mul(SUN_RADIUS * (3.6 - 0.45 * (PI * u).sin().powi(2))),
            V::default(),
        );
    }
    let sun = V::new(-body.p.x, -body.p.y, 0.0).unit();
    let tangent = V::new(-sun.y, sun.x, 0.0);
    let angle = -0.95 + 2.4 * u;
    if body.map == 3 {
        // Stay level with Saturn; pass outside the entire tilted A ring.
        let radial = sun.mul(angle.cos()).add(tangent.mul(angle.sin()));
        let dip = (PI * u).sin().powi(4);
        let eye = body.p.add(radial.mul(body.radius * (5.8 - 3.0 * dip)));
        let target = body.p.add(radial.mul(body.radius * 0.35 * dip));
        return (eye, target);
    }
    let direction = sun.mul(angle.cos()).add(tangent.mul(angle.sin())).unit();
    let distance = body.radius * (3.6 - 0.35 * (PI * u).sin().powi(2));
    (
        body.p.add(direction.mul(distance)),
        body.p.add(tangent.mul(body.radius * 0.18 * (PI * u).sin())),
    )
}
fn orbit_blend_progress(center: V, a: (V, V), b: (V, V), u: f64) -> (V, V) {
    let da = a.0.sub(center);
    let db = b.0.sub(center);
    let angle = da.y.atan2(da.x);
    let delta = (db.y.atan2(db.x) - angle + PI).rem_euclid(TAU) - PI;
    let radius = da.length() * (1.0 - u) + db.length() * u;
    let z = da.z / da.length() * (1.0 - u) + db.z / db.length() * u;
    let xy = (1.0 - z * z).sqrt();
    (
        center.add(
            V::new(
                (angle + delta * u).cos() * xy,
                (angle + delta * u).sin() * xy,
                z,
            )
            .mul(radius),
        ),
        center,
    )
}
// Preserve the last visible turn rather than reversing to take a shorter route.
fn viewing_turn(bodies: &[SolarBody], visit: usize) -> f64 {
    let a = viewing_pose(bodies, visit, 0.98);
    let b = viewing_pose(bodies, visit, 0.99);
    let delta = yaw_delta(a.1.sub(a.0), b.1.sub(b.0));
    if delta.abs() < 1e-10 {
        1.0
    } else {
        delta.signum()
    }
}
fn directed_yaw(a: V, b: V, sign: f64) -> f64 {
    let delta = yaw_delta(a, b);
    if delta * sign < -1e-10 {
        delta + sign * TAU
    } else {
        delta
    }
}
// Integrate a positive daylight weight along the actual orbit. Dark-side
// passages continue moving; illuminated views receive most of the viewing time.
fn daylight_progress(a: V, tangent: V, sun: V, sweep: f64, phase: f64) -> f64 {
    if sweep.abs() < 1e-8 {
        return phase;
    }
    let c = a.dot(sun);
    let d = tangent.dot(sun);
    let integral =
        |u: f64| u + 0.8 * (c * (sweep * u).sin() + d * (1.0 - (sweep * u).cos())) / sweep;
    let target = phase * integral(1.0);
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..48 {
        let mid = (lo + hi) * 0.5;
        if integral(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    if phase <= 0.0 {
        0.0
    } else if phase >= 1.0 {
        1.0
    } else {
        (lo + hi) * 0.5
    }
}
fn departure_pose(bodies: &[SolarBody], visit: usize) -> (V, V) {
    type Cache = (Vec<u64>, Vec<Option<(V, V)>>);
    thread_local! { static DEPARTURES: RefCell<Cache> = RefCell::new((Vec::new(), vec![None; VISITS.len()])); }
    let key: Vec<_> = bodies
        .iter()
        .flat_map(|b| {
            [
                b.p.x.to_bits(),
                b.p.y.to_bits(),
                b.p.z.to_bits(),
                b.radius.to_bits(),
            ]
        })
        .collect();
    let cached = DEPARTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.0 != key {
            *cache = (key, vec![None; VISITS.len()]);
        }
        cache.1[visit]
    });
    if let Some(pose) = cached {
        return pose;
    }
    let pose = uncached_departure_pose(bodies, visit);
    DEPARTURES.with(|cache| cache.borrow_mut().1[visit] = Some(pose));
    pose
}
fn uncached_departure_pose(bodies: &[SolarBody], visit: usize) -> (V, V) {
    let body = &bodies[VISITS[visit].body];
    let next = &bodies[VISITS[visit + 1].body];
    let delta = next.p.sub(body.p);
    let radial = V::new(delta.x, delta.y, 0.0).unit();
    let mut distance = (body.radius * 5.8)
        .max(viewing_distance(body.radius) + body.radius * 1.2)
        .min(delta.length() * 0.72)
        .max(body.radius * 2.6);
    // Leave from the nearer flank instead of circling to the near side of
    // the destination. This preserves room to keep moving on short moon hops.
    let from = viewing_pose(bodies, visit, 1.0).0.sub(body.p);
    let sign = viewing_turn(bodies, visit);
    let radial = [-PI / 3.0, PI / 3.0]
        .into_iter()
        .map(|angle| {
            V::new(
                radial.x * angle.cos() - radial.y * angle.sin(),
                radial.x * angle.sin() + radial.y * angle.cos(),
                0.0,
            )
        })
        .min_by(|a, b| {
            directed_yaw(from, *a, sign)
                .abs()
                .total_cmp(&directed_yaw(from, *b, sign).abs())
        })
        .unwrap();
    if body.map == 3 {
        let axis = V::new(0.0, -body.tilt.sin(), body.tilt.cos());
        let planar = radial.sub(axis.mul(radial.dot(axis))).length();
        distance = distance.max(body.radius * 3.0 / planar);
    }
    let mut eye = body.p.add(radial.mul(distance));
    // Moon departures must clear their parent before committing to the direct
    // interplanetary leg. Shift only the clearance endpoint, never bend flight.
    if let Some(parent) = moon_parent(VISITS[visit].body) {
        let parent = &bodies[parent];
        for _ in 0..4 {
            let line = next.p.sub(eye);
            let u = parent.p.sub(eye).dot(line) / line.dot(line);
            if !(0.0..1.0).contains(&u) {
                break;
            }
            let closest = eye.add(line.mul(u));
            let away = closest.sub(parent.p);
            let gap = away.length();
            let clearance = parent.radius
                * if body.map >= CRAFT_MAP && body.map != SUN_MAP {
                    1.06
                } else {
                    3.5
                };
            if gap >= clearance {
                break;
            }
            let side = V::new(away.x, away.y, 0.0).unit();
            eye = eye.add(side.mul((clearance - gap) / (1.0 - u).max(0.1)));
        }
    }
    (eye, body.p)
}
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

fn arrival_pose(bodies: &[SolarBody], visit: usize) -> (V, V) {
    let body = &bodies[VISITS[visit].body];
    if visit == 0 {
        return (
            opening_direction().mul(viewing_distance(SUN_RADIUS)),
            body.p,
        );
    }
    let previous = departure_pose(bodies, visit - 1).0;
    let radius = viewing_distance(body.radius);
    let direction = previous.sub(body.p).unit();
    (body.p.add(direction.mul(radius)), body.p)
}
fn yaw_delta(a: V, b: V) -> f64 {
    (b.y.atan2(b.x) - a.y.atan2(a.x) + PI).rem_euclid(TAU) - PI
}
fn viewing_seconds(visit: usize) -> f64 {
    let duration = VISITS[visit].end - transfer_seconds(visit) - visit_motion_start(visit);
    if visit + 1 == VISITS.len() {
        duration
    } else {
        duration - CLEARANCE_SECONDS
    }
}
fn orbit_progress(phase: f64, duration: f64) -> f64 {
    // One-second acceleration, steady orbit, one-second braking. Do not spread
    // the near-stationary quintic ramp across a minute-long viewing pass.
    let ramp = 1.0f64.min(duration * 0.2);
    let t = phase.clamp(0.0, 1.0) * duration;
    let integral = |u: f64| 2.5 * u.powi(4) - 3.0 * u.powi(5) + u.powi(6);
    if t < ramp {
        ramp * integral(t / ramp) / (duration - ramp)
    } else if t > duration - ramp {
        1.0 - ramp * integral((duration - t) / ramp) / (duration - ramp)
    } else {
        (t - ramp * 0.5) / (duration - ramp)
    }
}
fn viewing_pose(bodies: &[SolarBody], visit: usize, phase: f64) -> (V, V) {
    let index = VISITS[visit].body;
    let body = &bodies[index];
    let start = arrival_pose(bodies, visit);
    if index == 9 {
        // Move the viewpoint through a restrained 45-degree arc, keeping the
        // Sun centered and the camera level with the planetary plane.
        let radial = start.0.sub(body.p);
        let angle = radial.y.atan2(radial.x) + PI / 4.0;
        let end = body.p.add(V::new(
            angle.cos() * radial.length(),
            angle.sin() * radial.length(),
            0.0,
        ));
        return orbit_blend_progress(
            body.p,
            start,
            (end, body.p),
            orbit_progress(phase, viewing_seconds(visit)),
        );
    }
    let radial = start.0.sub(body.p);
    if index >= 29 {
        // A brief lateral flyby exposes the actual mesh without a close portrait
        // or orbit. Only a 0.2-second velocity ramp joins approach and departure.
        let tangent = V::new(-radial.y, radial.x, 0.0).unit();
        let u = orbit_progress(phase, viewing_seconds(visit) * 5.0);
        let eye = start.0.add(tangent.mul(radial.length() * 0.7 * u));
        return (
            eye,
            eye.sub(radial.add(tangent.mul(radial.length() * 0.7 * u)).unit()),
        );
    }
    if index == 8 {
        return lunar_viewing_pose(bodies, start, phase * viewing_seconds(visit));
    }
    if let Some(parent) = moon_parent(index) {
        return parent_viewing_pose(
            bodies,
            index,
            parent,
            start,
            orbit_progress(phase, viewing_seconds(visit)),
        );
    }
    let sweep = if index >= 29 {
        0.6
    } else if index == 2 {
        let context = context_sweep(bodies, index, radial);
        context.signum() * TAU
    } else {
        context_sweep(bodies, index, radial)
    };
    let u = orbit_progress(phase, viewing_seconds(visit));
    let a = V::new(radial.x, radial.y, 0.0).unit();
    let u = daylight_progress(a, V::new(-a.y, a.x, 0.0), body.p.mul(-1.0).unit(), sweep, u);
    let yaw = radial.y.atan2(radial.x) + sweep * u;
    let z = radial.z / radial.length() * (1.0 - u);
    let xy = (1.0 - z * z).sqrt();
    let direction = V::new(yaw.cos() * xy, yaw.sin() * xy, z);
    let eye = body.p.add(direction.mul(viewing_distance(body.radius)));
    (
        eye,
        if index >= 29 {
            eye.sub(direction)
        } else {
            body.p
        },
    )
}
// A short moon portrait ends with the parent in the same view. Never add
// another revolution just to reach a preferred lighting angle.
fn parent_viewing_pose(
    bodies: &[SolarBody],
    index: usize,
    parent: usize,
    start: (V, V),
    u: f64,
) -> (V, V) {
    let body = &bodies[index];
    let radial = start.0.sub(body.p);
    let away = body.p.sub(bodies[parent].p).unit();
    let a = radial.unit();
    let toward = away.sub(a.mul(away.dot(a)));
    let tangent = if toward.length() < 1e-10 {
        V::new(-a.y, a.x, 0.0).unit()
    } else {
        toward.unit()
    };
    // Leave clear angular space between the moon's limb and its parent.
    let parent_angle = (bodies[parent].radius / body.p.sub(bodies[parent].p).length()).asin();
    let offset = if index >= 29 {
        0.16
    } else {
        (body.radius / viewing_distance(body.radius)).asin() + parent_angle + 0.09
    };
    let angle = a.dot(away).clamp(-1.0, 1.0).acos() - offset;
    let u = daylight_progress(a, tangent, body.p.mul(-1.0).unit(), angle, u);
    let dir = a.mul((angle * u).cos()).add(tangent.mul((angle * u).sin()));
    let eye = body.p.add(dir.mul(viewing_distance(body.radius)));
    (eye, if index >= 29 { eye.sub(dir) } else { body.p })
}
// A fixed elevated oval, without per-frame radial fitting that deforms the path.
// Aim between the two angular directions to retain both full discs in view.
fn earth_moon_pair_pose(bodies: &[SolarBody], angle: f64) -> (V, V) {
    let earth = &bodies[2];
    let moon = &bodies[8];
    let separation = moon.p.sub(earth.p);
    let gap = separation.length();
    let outward = separation.unit();
    let side = V::new(-outward.y, outward.x, 0.0).unit();
    let up = outward.cross(side).unit();
    let center = earth.p.lerp(moon.p, 0.5).add(up.mul(gap * 0.04));
    let eye = center
        .add(outward.mul((gap * 0.5 + 35000.0 / AU_KM) * angle.cos()))
        .add(side.mul(gap * 0.90 * angle.sin()));
    let direction = earth.p.sub(eye).unit().add(moon.p.sub(eye).unit()).unit();
    (eye, eye.add(direction))
}
fn lunar_viewing_pose(bodies: &[SolarBody], start: (V, V), seconds: f64) -> (V, V) {
    if seconds <= 12.0 {
        return parent_viewing_pose(bodies, 8, 2, start, orbit_progress(seconds / 12.0, 12.0));
    }
    let portrait = parent_viewing_pose(bodies, 8, 2, start, 1.0);
    let pair = earth_moon_pair_pose(bodies, 0.0);
    let bridge = |u: f64| {
        let eye = portrait.0.lerp(pair.0, u);
        let direction = portrait
            .1
            .sub(portrait.0)
            .unit()
            .spherical_lerp(pair.1.sub(pair.0).unit(), u);
        (eye, eye.add(direction))
    };
    if seconds < 24.0 {
        return bridge(orbit_progress((seconds - 12.0) / 12.0, 12.0));
    }
    if seconds < 144.0 {
        return earth_moon_pair_pose(
            bodies,
            TAU * orbit_progress((seconds - 24.0) / 120.0, 120.0),
        );
    }
    let visit = VISITS.iter().position(|v| v.body == 8).unwrap();
    let exit_seconds = viewing_seconds(visit) - 144.0;
    bridge(1.0 - orbit_progress((seconds - 144.0) / exit_seconds, exit_seconds))
}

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
fn context_sweep(bodies: &[SolarBody], index: usize, radial: V) -> f64 {
    // The dated geometry is fixed for a loop. Cache the bounded angular search;
    // frames only interpolate a continuous, one-direction orbit.
    type Plan = Option<(Vec<u64>, f64)>;
    thread_local! {
        static PLANS: std::cell::RefCell<Vec<Plan>> = std::cell::RefCell::new(vec![None; BODY_NAMES.len()]);
    }
    let mut key = vec![radial.x.to_bits(), radial.y.to_bits(), radial.z.to_bits()];
    for body in bodies {
        key.extend([body.p.x.to_bits(), body.p.y.to_bits(), body.p.z.to_bits()]);
    }
    if let Some(value) = PLANS.with(|plans| {
        plans.borrow()[index]
            .as_ref()
            .filter(|(k, _)| *k == key)
            .map(|(_, v)| *v)
    }) {
        return value;
    }
    let body = &bodies[index];
    let start = radial.y.atan2(radial.x);
    let companions = context_companions(index);
    let mut best = (0usize, TAU);
    let mut fallback = (0usize, 0.45f64);
    for sign in [-1.0, 1.0] {
        let mut seen = vec![false; companions.len()];
        let mut saw_daylight = false;
        for tick in 0..=360 {
            let sweep = sign * tick as f64 * TAU / 360.0;
            let yaw = start + sweep;
            let eye = body
                .p
                .add(V::new(yaw.cos(), yaw.sin(), 0.0).mul(radial.length()));
            saw_daylight |= eye.sub(body.p).unit().dot(body.p.mul(-1.0).unit()) > 0.5;
            let cam = Camera::new(eye, body.p);
            let visible = |other| {
                projected_label(other, bodies, cam, 1280.0, 800.0).is_some_and(|(x, y, r)| {
                    x - r > 32.0 && x + r < 1248.0 && y - r > 32.0 && y + r < 768.0
                })
            };
            for (seen, companion) in seen.iter_mut().zip(companions) {
                *seen |= visible(*companion);
            }
            let seen_count = seen.iter().filter(|v| **v).count();
            if tick >= 8
                && (seen_count > fallback.0
                    || seen_count == fallback.0 && sweep.abs() < fallback.1.abs())
            {
                fallback = (seen_count, sweep);
            }
            if tick >= 8 && saw_daylight && visible(moon_parent(index).unwrap_or(9)) {
                let score = 1 + seen.iter().filter(|v| **v).count();
                if score > best.0 || score == best.0 && sweep.abs() < best.1.abs() {
                    best = (score, sweep);
                }
                if seen.iter().all(|v| *v) {
                    break;
                }
            }
        }
    }
    // A moon can be in its parent's eclipse for the entire viewing orbit.
    // Keep the real occlusion and finish after companion context, not a futile lap.
    if best.0 == 0 {
        best.1 = fallback.1;
    }
    PLANS.with(|plans| plans.borrow_mut()[index] = Some((key, best.1)));
    best.1
}

fn route_pose(bodies: &[SolarBody], visit: usize, phase: f64) -> (V, V) {
    let body = &bodies[VISITS[visit].body];
    if visit + 1 == VISITS.len() {
        return viewing_pose(bodies, visit, phase);
    }
    let view_end = view_phase(visit);
    if phase <= view_end {
        return viewing_pose(bodies, visit, phase / view_end);
    }
    let u = (phase - view_end) / (1.0 - view_end);
    let end = viewing_pose(bodies, visit, 1.0);
    let departure = departure_pose(bodies, visit);
    let (direction, extension) = departure_extension(bodies, visit);
    // Continue into the outgoing ray with nonzero velocity and zero
    // acceleration at the join, rather than easing the clearance to a stop.
    let launch =
        ((u - departure_ramp_start(visit)) / (1.0 - departure_ramp_start(visit))).clamp(0.0, 1.0);
    let clearance = if VISITS[visit].body >= 29 {
        earlier_progress((u / 0.45).min(1.0))
    } else if moon_parent(VISITS[visit + 1].body).is_some() {
        earlier_progress((u / 0.65).min(1.0))
    } else {
        (u / 0.6).min(1.0)
    };
    let center = if VISITS[visit].body >= 29 {
        moon_parent(VISITS[visit].body).map_or(body.p, |i| bodies[i].p)
    } else {
        body.p
    };
    let sign = viewing_turn(bodies, visit);
    let da = end.0.sub(center);
    let db = departure.0.sub(center);
    let q = smooth(clearance);
    let yaw = da.y.atan2(da.x) + directed_yaw(da, db, sign) * q;
    let z = da.z / da.length() * (1.0 - q) + db.z / db.length() * q;
    let xy = (1.0 - z * z).sqrt();
    let eye = center
        .add(
            V::new(yaw.cos() * xy, yaw.sin() * xy, z)
                .mul(da.length() * (1.0 - q) + db.length() * q),
        )
        .add(direction.mul(extension * (2.0 * launch.powi(3) - launch.powi(4))));
    let forward = turn_heading_directed(
        end.1.sub(end.0).unit(),
        direction,
        orbit_progress(u / AIM_PHASE, CLEARANCE_SECONDS),
        sign,
    );
    (eye, eye.add(forward))
}
fn departure_ramp_start(visit: usize) -> f64 {
    // Clear the foreground limb first, then engage cruise during the turn.
    if VISITS[visit + 1].body < 8 { 0.5 } else { 0.0 }
}
fn departure_extension(bodies: &[SolarBody], visit: usize) -> (V, f64) {
    let body = &bodies[VISITS[visit].body];
    let start = viewing_pose(bodies, visit, 1.0).0.sub(body.p);
    let departure = departure_pose(bodies, visit).0;
    let end = departure.sub(body.p);
    let next = bodies[VISITS[visit + 1].body].p.sub(departure);
    let arc = yaw_delta(start, end).abs() * start.length().max(end.length())
        + (end.length() - start.length()).abs();
    let arrival = arrival_pose(bodies, visit + 1).0;
    let flight_distance = arrival.sub(departure).length();
    // Reserve enough straight-line distance for braking even on short moon hops.
    let ramp_seconds = CLEARANCE_SECONDS * (1.0 - departure_ramp_start(visit));
    let budget =
        flight_distance * ramp_seconds * 1.3 / (2.0 * transfer_seconds(visit) + ramp_seconds * 1.3);
    let cruise_launch =
        if VISITS[visit + 1].body < 8 || VISITS[visit + 1].body == 32 || VISITS[visit].body >= 29 {
            flight_distance * 0.08
        } else {
            0.0
        };
    (
        next.unit(),
        (arc * 2.0)
            .max(body.radius * 8.0)
            .max(cruise_launch)
            .min(budget),
    )
}
fn turn_heading_directed(a: V, b: V, u: f64, sign: f64) -> V {
    let yaw = a.y.atan2(a.x);
    let delta = directed_yaw(a, b, sign);
    let pitch = a.z.clamp(-1.0, 1.0).asin() * (1.0 - u) + b.z.clamp(-1.0, 1.0).asin() * u;
    V::new(
        (yaw + delta * u).cos() * pitch.cos(),
        (yaw + delta * u).sin() * pitch.cos(),
        pitch.sin(),
    )
}
// Advance the departure without changing either endpoint or the smooth
// position/velocity/acceleration joins supplied by the eased route segments.
fn earlier_progress(phase: f64) -> f64 {
    let phase = phase.clamp(0.0, 1.0);
    phase + 0.35 * phase * (1.0 - phase)
}
fn flight_progress(a: (V, V), b: (V, V), phase: f64, launch_rate: f64, fast_cruise: bool) -> f64 {
    // Spend time near each body at its own scale, instead of applying one
    // AU-scale velocity curve that makes the last few radii rush past.
    let length = b.0.sub(a.0).length().max(1e-12);
    let near_a = (a.0.sub(a.1).length() / length).clamp(1e-7, 0.25);
    let near_b = (b.0.sub(b.1).length() / length).clamp(1e-7, 0.25);
    // Keep the destination tail at a visible body scale. Oversteepening the
    // sigmoid or squaring its easing makes the last ten seconds look stopped.
    // A shallower departure tail gets cruise pulling immediately, rather
    // than holding the carried clearance speed for several seconds.
    let lo = near_a.ln() * 0.6;
    // Metre-scale targets after AU-scale flights still need the longer brake.
    let approach_scale = 0.6 + 0.2 * ((-near_b.ln() - 10.0) / 6.0).clamp(0.0, 1.0);
    let hi = -near_b.ln() * approach_scale;
    let sigmoid = |x: f64| 1.0 / (1.0 + (-x).exp());
    // Front-load empty-space travel, leaving most of the flight for braking.
    // The nonzero final clock rate avoids an extra easing tail that looks stopped.
    let phase = phase.clamp(0.0, 1.0);
    let clock = if fast_cruise {
        phase + 0.35 * (1.0 - (-phase / 0.06).exp() - phase * (1.0 - (-1.0f64 / 0.06).exp()))
    } else {
        // Short moon/craft hops already last six seconds; preserve their join.
        earlier_progress(phase)
    };
    let u = smooth(clock);
    let cruise =
        ((sigmoid(lo + (hi - lo) * u) - sigmoid(lo)) / (sigmoid(hi) - sigmoid(lo))).clamp(0.0, 1.0);
    // Carry the clearance velocity into cruise. The baseline keeps moving
    // until cruise has taken over, then brakes smoothly with the approach.
    // Its derivative is 1 before the blend, then 1-smooth(u), ending at zero.
    let tail = ((phase - CRUISE_BLEND_PHASE) / (1.0 - CRUISE_BLEND_PHASE)).clamp(0.0, 1.0);
    let baseline = phase
        - (1.0 - CRUISE_BLEND_PHASE) * (2.5 * tail.powi(4) - 3.0 * tail.powi(5) + tail.powi(6));
    let launch = launch_rate * baseline;
    launch + (1.0 - launch) * cruise
}
fn transfer(a: (V, V), b: (V, V), phase: f64, launch_rate: f64, fast_cruise: bool) -> (V, V) {
    let eye =
        a.0.lerp(b.0, flight_progress(a, b, phase, launch_rate, fast_cruise));
    (eye, eye.add(b.1.sub(a.0).unit()))
}
fn departure_rate(bodies: &[SolarBody], index: usize) -> f64 {
    let extension = departure_extension(bodies, index).1;
    let distance = route_pose(bodies, index + 1, 0.0)
        .0
        .sub(route_pose(bodies, index, 1.0).0)
        .length();
    (2.0 * extension / (CLEARANCE_SECONDS * (1.0 - departure_ramp_start(index))))
        * transfer_seconds(index)
        / distance
}
fn overview_height(bodies: &[SolarBody]) -> f64 {
    bodies
        .iter()
        .take(8)
        .map(|b| b.p.length())
        .fold(0.0, f64::max)
        * 3.2
}
fn overview_camera(bodies: &[SolarBody], t: f64) -> Camera {
    let t = t - FINALE_START + 700.0;
    let vertical = V::new(0.0, 0.0, 1.0);
    let top_up = opening_direction().mul(-1.0);
    let height = overview_height(bodies);
    let last = bodies[VISITS.last().unwrap().body].p;
    if t < 720.0 {
        // Leave Neptune once, rise above its plane and turn into the overhead view.
        let u = smooth((t - 700.0) / 20.0);
        let (start, target) = route_pose(bodies, VISITS.len() - 1, 1.0);
        let offset = start.sub(last);
        let radius = (offset.length().ln() * (1.0 - u) + height.ln() * u).exp();
        let eye = last.add(offset.unit().spherical_lerp(vertical, u).mul(radius));
        let forward = target
            .sub(start)
            .unit()
            .spherical_lerp(vertical.mul(-1.0), u);
        // Transport a perpendicular basis, then ease the final roll. Blending
        // unrelated pole vectors can become parallel to the gaze and flip.
        let right = target.sub(start).unit().cross(vertical).unit();
        let transported_up = right.cross(forward).unit();
        let final_up = right.cross(vertical.mul(-1.0)).unit();
        let roll = top_up.dot(right).atan2(top_up.dot(final_up)) * u;
        let pole = transported_up.mul(roll.cos()).add(right.mul(roll.sin()));
        Camera::with_pole(eye, eye.add(forward), pole)
    } else if t < 740.0 {
        let u = smooth((t - 720.0) / 20.0);
        let target = last.mul(1.0 - u);
        Camera::with_pole(target.add(vertical.mul(height)), target, top_up)
    } else if t < 755.0 {
        // Fifteen seconds at a true right angle, with every planetary position visible.
        Camera::with_pole(vertical.mul(height), V::default(), top_up)
    } else {
        // Pull all the way out and gently recover the opening heading; the next
        // loop approaches the Sun directly, without revisiting the planets.
        let u = smooth((t - 755.0) / 25.0);
        let direction = vertical.spherical_lerp(opening_direction(), u);
        let radius = (height.ln() * (1.0 - u) + OPENING_DISTANCE.ln() * u).exp();
        Camera::with_pole(
            direction.mul(radius),
            V::default(),
            top_up.spherical_lerp(vertical, u),
        )
    }
}
fn solar_camera_at(time: f64, day: f64) -> Camera {
    let t = time.rem_euclid(JOURNEY_SECONDS);
    let bodies = solar_bodies_at(t, day);
    if t >= FINALE_START {
        return overview_camera(&bodies, t);
    }
    let (eye, target) = if t < 20.0 {
        let u = smooth(t / 20.0);
        let d = (OPENING_DISTANCE.ln() * (1.0 - u) + viewing_distance(SUN_RADIUS).ln() * u).exp();
        (opening_direction().mul(d), V::default())
    } else {
        let index = VISITS.iter().position(|v| t < v.end).unwrap();
        let visit = VISITS[index];
        let start = if index == 0 { 20.0 } else { visit.start };
        let transit = transfer_seconds(index);
        let departure = visit.end - transit;
        if t < departure {
            route_pose(&bodies, index, (t - start) / (departure - start))
        } else {
            transfer(
                (route_pose(&bodies, index, 1.0).0, bodies[visit.body].p),
                (
                    route_pose(&bodies, index + 1, 0.0).0,
                    bodies[VISITS[index + 1].body].p,
                ),
                (t - departure) / transit,
                departure_rate(&bodies, index),
                transit >= 20.0,
            )
        }
    };
    Camera::new(eye, target)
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
            lod: texture.lod(size),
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
            // Reproject a real, flattened SDO white-light disc onto the sphere.
            // The world-fixed patch moves with the surface, not with the camera.
            let axis = opening_direction();
            let side = V::new(-axis.y, axis.x, 0.0);
            texture.sample(0.5 + 0.452 * n.dot(side), 0.5 - 0.452 * nz, lod)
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
fn viewport_rays(sw: usize, sh: usize, aspect: f64, zoom: f64) -> std::rc::Rc<Vec<V>> {
    type Rays = Option<((usize, usize, u64, u64), std::rc::Rc<Vec<V>>)>;
    thread_local! {static RAYS:RefCell<Rays>=const {RefCell::new(None)};}
    RAYS.with(|cache| {
        let key = (sw, sh, aspect.to_bits(), zoom.to_bits());
        let mut cache = cache.borrow_mut();
        if let Some((old, rays)) = cache.as_ref()
            && *old == key
        {
            return rays.clone();
        }
        let rays = std::rc::Rc::new(
            (0..sh)
                .flat_map(|y| {
                    (0..sw).map(move |x| {
                        V::new(
                            ((x as f64 + 0.5) / sw as f64 - 0.5) * aspect / (0.95 * zoom),
                            (0.5 - (y as f64 + 0.5) / sh as f64) / (0.95 * zoom),
                            1.0,
                        )
                        .unit()
                    })
                })
                .collect(),
        );
        *cache = Some((key, std::rc::Rc::clone(&rays)));
        rays
    })
}
fn uses_viewport_projection(body: &SolarBody, cam: Camera) -> bool {
    let delta = body.p.sub(cam.eye);
    // Earth stays on perspective viewport rays throughout Earth
    // close passes; no circular-sprite handoff near the horizon.
    delta.length() < body.radius * if body.map == 0 { 64.0 } else { 2.0 }
        || delta.dot(cam.forward) <= body.radius * 1.1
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
    let sw = w.ceil() as usize;
    let sh = (sw as f64 * h / w).ceil() as usize;
    let mut image = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = image.stride() as usize;
    let eye = cam.eye.sub(body.p).mul(1.0 / body.radius);
    let ray_storage = viewport_rays(sw, sh, w / h, cam.zoom);
    let rays = ray_storage.as_slice();
    let apparent =
        (sh as f64 * 1.9 * cam.zoom / (eye.dot(eye) - 1.0).max(1e-12).sqrt()).ceil() as usize;
    let mut shading = BodyShading::new(assets, body, apparent.max(1));
    if body.map == SUN_MAP {
        shading.lod = 0.0;
    }
    let eye_squared = eye.dot(eye);
    let edge_band = 3.0 * eye_squared.sqrt() / (sh as f64 * 0.95 * cam.zoom);
    {
        let mut data = image.data().map_err(|_| Error::ReadError)?;
        let render_rows = |data: &mut [u8], first_row: usize| {
            for (row, bytes) in data.chunks_mut(stride).enumerate() {
                let y = first_row + row;
                for x in 0..sw {
                    let local = rays[y * sw + x];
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
        if sw > 640 {
            let rows = sh.div_ceil(4);
            std::thread::scope(|scope| {
                for (i, stripe) in data.chunks_mut(rows * stride).enumerate() {
                    let render_rows = &render_rows;
                    scope.spawn(move || render_rows(stripe, i * rows));
                }
            });
        } else {
            render_rows(&mut data, 0);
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
fn saturn_rings(
    c: &Context,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
    texture: &Texture,
) -> Result<(), Error> {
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
        return Ok(());
    }
    let factor = (640.0 / width.max(height)).min(1.0);
    let sw = (width * factor).ceil() as usize;
    let sh = (height * factor).ceil() as usize;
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
fn visit_motion_start(index: usize) -> f64 {
    if index == 0 {
        20.0
    } else {
        VISITS[index].start
    }
}
fn view_phase(index: usize) -> f64 {
    let duration = VISITS[index].end - transfer_seconds(index) - visit_motion_start(index);
    1.0 - CLEARANCE_SECONDS.min(duration) / duration
}
fn aim_times(index: usize) -> (f64, f64) {
    let visit = VISITS[index];
    let start = visit_motion_start(index);
    let duration = visit.end - transfer_seconds(index) - start;
    (
        start + duration * view_phase(index),
        start + duration * (view_phase(index) + (1.0 - view_phase(index)) * AIM_PHASE),
    )
}
#[cfg(test)]
fn primary_body(time: f64) -> Option<usize> {
    let t = time.rem_euclid(JOURNEY_SECONDS);
    let index = VISITS.iter().position(|v| t >= v.start && t < v.end)?;
    if index + 1 < VISITS.len() && t >= aim_times(index).1 {
        Some(VISITS[index + 1].body)
    } else {
        Some(VISITS[index].body)
    }
}
fn destination_body(time: f64) -> Option<usize> {
    let t = time.rem_euclid(JOURNEY_SECONDS);
    let index = VISITS.iter().position(|v| t >= v.start && t < v.end)?;
    (index + 1 < VISITS.len() && t >= aim_times(index).0).then(|| VISITS[index + 1].body)
}
// Navigation follows the destination as soon as the turn begins.
#[cfg(test)]
fn navigation_subject(time: f64) -> Option<usize> {
    destination_body(time).or_else(|| primary_body(time))
}
fn moon_label_allowed(index: usize, time: f64) -> bool {
    let Some(parent) = moon_parent(index) else {
        return true;
    };
    // The navigation target changes during the departure turn; that does not
    // mean we have arrived in its system. Unlock companion labels only for
    // the system currently being visited, including local moon/craft hops.
    let t = time.rem_euclid(JOURNEY_SECONDS);
    let Some(visit) = VISITS.iter().find(|v| t >= v.start && t < v.end) else {
        return false;
    };
    let system = |body| moon_parent(body).unwrap_or(body);
    system(visit.body) == parent && destination_body(time).is_none_or(|next| system(next) == parent)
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
            let mut bodies = solar_bodies_at(time, day);
            bodies.sort_by(|a, b| {
                b.p.sub(cam.eye)
                    .length()
                    .total_cmp(&a.p.sub(cam.eye).length())
            });
            for body in bodies {
                if !cam.sphere_visible(body.p, body.radius, w, h) {
                    if body.map == 3 && cam.sphere_visible(body.p, body.radius * 2.33, w, h) {
                        saturn_rings(c, &body, cam, w, h, &assets.rings)?;
                    }
                    continue;
                }
                if uses_viewport_projection(&body, cam) {
                    draw_close_body(c, assets, &body, cam, w, h)?;
                    if body.map == 3 {
                        saturn_rings(c, &body, cam, w, h, &assets.rings)?;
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
                    photo_sphere(assets, big, size, &body, cam)?
                } else {
                    photo_sphere(assets, &sphere_geometry(size), size, &body, cam)?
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
                    saturn_rings(c, &body, cam, w, h, &assets.rings)?;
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
    #[ignore = "manual full-route CPU frame timing"]
    fn flight_frame_cost_across_route() {
        let surface = ImageSurface::create(Format::ARgb32, 1280, 800).unwrap();
        let c = Context::new(&surface).unwrap();
        let render = |t| {
            crate::draw_screensaver_scene(
                &c,
                crate::CoreRect::new(0, 0, 1280, 800),
                crate::ScreensaverKind::OrbitGarden,
                std::time::Duration::from_secs_f64(t),
                false,
            )
        };
        let times = VISITS
            .iter()
            .enumerate()
            .map(|(i, _)| visit_motion_start(i) + viewing_seconds(i) * 0.6)
            .chain([
                19.0,
                VISITS.iter().find(|v| v.body == 8).unwrap().start + 95.0,
                FINALE_START + 45.0,
            ]);
        for t in times {
            render(t).unwrap();
            let mut times = Vec::new();
            for frame in 0..60 {
                let start = std::time::Instant::now();
                render(t + frame as f64 / 60.0).unwrap();
                times.push(start.elapsed().as_micros());
            }
            times.sort_unstable();
            println!(
                "flight {t:.0}s mean={}us p95={}us max={}us",
                times.iter().sum::<u128>() / 60,
                times[56],
                times[59]
            );
        }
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
    fn daylight_weight_spends_more_time_on_illuminated_hemisphere() {
        let a = V::new(1.0, 0.0, 0.0);
        let tangent = V::new(0.0, 1.0, 0.0);
        for sweep in [-TAU, TAU] {
            let lit = (0..1000)
                .filter(|i| {
                    let u = daylight_progress(a, tangent, a, sweep, *i as f64 / 1000.0);
                    (sweep * u).cos() > 0.0
                })
                .count();
            assert!(lit > 700, "lit samples {lit}");
        }
    }
    #[test]
    fn departures_keep_the_existing_camera_turn_direction() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for i in 0..VISITS.len() - 1 {
                let sign = viewing_turn(&bodies, i);
                let start = view_phase(i);
                let mut last = route_pose(&bodies, i, start);
                for tick in 1..=200 {
                    let current =
                        route_pose(&bodies, i, start + (1.0 - start) * tick as f64 / 200.0);
                    let delta = yaw_delta(last.1.sub(last.0), current.1.sub(current.0));
                    assert!(
                        delta * sign >= -1e-8,
                        "reverse departure {i} day {day} tick {tick}"
                    );
                    last = current;
                }
            }
        }
    }
    #[test]
    fn shared_path_is_a_single_planar_ellipse_with_smooth_tangent() {
        let bodies = solar_bodies_at(0.0, 2461396.5);
        let at = |angle| earth_moon_pair_pose(&bodies, angle).0;
        let center = at(0.0).lerp(at(PI), 0.5);
        let a = at(0.0).sub(center);
        let b = at(PI * 0.5).sub(center);
        let normal = a.cross(b).unit();
        for tick in 0..=720 {
            let angle = tick as f64 * TAU / 720.0;
            let p = at(angle).sub(center);
            let x = p.dot(a.unit()) / a.length();
            let y = p.dot(b.unit()) / b.length();
            assert!((x * x + y * y - 1.0).abs() < 1e-9);
            assert!(p.dot(normal).abs() < 1e-12);
            let before = at(angle).sub(at(angle - 0.001)).unit();
            let after = at(angle + 0.001).sub(at(angle)).unit();
            assert!(before.dot(after) > 0.99999);
        }
    }
    #[test]
    fn shared_ellipse_uses_closer_end_passes_and_landscape_width() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            let gap = bodies[8].p.sub(bodies[2].p).length();
            let center = bodies[2].p.lerp(bodies[8].p, 0.5);
            for (angle, body) in [(0.0, 8), (PI, 2)] {
                let (eye, _) = earth_moon_pair_pose(&bodies, angle);
                assert!((eye.sub(bodies[body].p).length() - bodies[body].radius) * AU_KM < 40000.0);
            }
            for angle in [PI * 0.5, PI * 1.5] {
                let (eye, target) = earth_moon_pair_pose(&bodies, angle);
                assert!(eye.sub(center).length() < gap * 0.95);
                let cam = Camera::new(eye, target);
                let a = projected_label(2, &bodies, cam, 1280.0, 800.0).unwrap();
                let b = projected_label(8, &bodies, cam, 1280.0, 800.0).unwrap();
                assert!((a.0 - b.0).abs() > 750.0);
            }
        }
    }
    #[test]
    fn earth_circle_short_moon_pass_and_close_shared_ellipse() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            let earth_visit = VISITS.iter().position(|v| v.body == 2).unwrap();
            let mut previous = viewing_pose(&bodies, earth_visit, 0.0).0.sub(bodies[2].p);
            let mut angle = 0.0;
            for tick in 1..=360 {
                let current = viewing_pose(&bodies, earth_visit, tick as f64 / 360.0)
                    .0
                    .sub(bodies[2].p);
                angle += yaw_delta(previous, current);
                previous = current;
            }
            assert!((angle.abs() - TAU).abs() < 1e-8);
            let moon_visit = VISITS.iter().position(|v| v.body == 8).unwrap();
            for tick in 0..=1520 {
                let (eye, target) = viewing_pose(
                    &bodies,
                    moon_visit,
                    (12.0 + tick as f64 / 10.0) / viewing_seconds(moon_visit),
                );
                let cam = Camera::new(eye, target);
                assert_eq!(cam.zoom, 1.0);
                for (w, h) in [(1280.0, 800.0), (1024.0, 768.0), (1920.0, 1080.0)] {
                    for i in [2, 8] {
                        let (x, y, r) =
                            projected_label(i, &bodies, cam, w, h).unwrap_or_else(|| {
                                panic!("body {i} hidden at shared-ellipse tick {tick}, day {day}")
                            });
                        assert!(
                            x - r > 12.0 && x + r < w - 12.0,
                            "day {day} tick {tick} body {i} screen {w}x{h} x={x} y={y} r={r}"
                        );
                        assert!(y - r > 12.0 && y + r < h - 12.0);
                    }
                }
            }
            assert_eq!(viewing_seconds(1), 24.0);
            for (i, v) in VISITS
                .iter()
                .enumerate()
                .filter(|(_, v)| moon_parent(v.body).is_some() && v.body < 29)
            {
                let duration = if v.body == 8 {
                    12.0
                } else {
                    viewing_seconds(i)
                };
                assert!(duration <= 28.0);
                let start = arrival_pose(&bodies, i);
                let parent = moon_parent(v.body).unwrap();
                let mut travel = 0.0;
                let mut prior = start.0.sub(bodies[v.body].p).unit();
                for tick in 1..=200 {
                    let now =
                        parent_viewing_pose(&bodies, v.body, parent, start, tick as f64 / 200.0)
                            .0
                            .sub(bodies[v.body].p)
                            .unit();
                    travel += prior.dot(now).clamp(-1.0, 1.0).acos();
                    prior = now;
                }
                assert!(
                    travel < PI + 0.2,
                    "moon {} makes an excessive circuit",
                    v.body
                );
            }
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
    fn mercury_approach_and_view_do_not_pause() {
        for day in [2461396.5, 2461580.5, 2451545.0] {
            let body = &solar_bodies_at(0.0, day)[0];
            let arrival = VISITS.iter().find(|v| v.body == 0).unwrap().start;
            for seconds in -12..24 {
                let t = arrival + seconds as f64;
                let a = solar_camera_at(t, day);
                let b = solar_camera_at(t + 3.0, day);
                let motion = b.eye.sub(a.eye).length() / body.radius;
                assert!(
                    motion > 0.1,
                    "Mercury effectively stationary at {t}, day {day}: {motion} radii"
                );
            }
        }
    }

    #[test]
    fn natural_bodies_only_and_close_ray_cache_preserve_scene_geometry() {
        assert!(VISITS.iter().all(|visit| visit.body < 29));
        assert_eq!(solar_bodies(0.0).len(), 29);
        let rays = viewport_rays(64, 40, 1.6, 1.0);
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
        let mimas = VISITS.iter().position(|v| v.body == 15).unwrap();
        assert_eq!(VISITS[mimas - 1].body, 5);
        assert_eq!(moon_parent(15), Some(5));
        assert_eq!(viewing_seconds(mimas), 16.0);
        assert_eq!(solar_bodies(0.0)[15].map, 14);
    }
    #[test]
    fn major_moon_catalog_has_distinct_maps_and_real_separations() {
        let bodies = solar_bodies(0.0);
        assert_eq!(bodies.len(), BODY_NAMES.len());
        assert_eq!(context_companions(4).len(), 4);
        assert_eq!(context_companions(5).len(), 7);
        assert_eq!(context_companions(6).len(), 5);
        assert!(VISITS.iter().all(|v| moon_parent(v.body) != Some(6)));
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
    fn viewing_motion_reaches_cruise_within_one_second() {
        for duration in [6.0, 26.0, 64.0] {
            assert_eq!(orbit_progress(0.0, duration), 0.0);
            assert_eq!(orbit_progress(1.0, duration), 1.0);
            assert!(orbit_progress(1.0 / duration, duration) >= 0.5 / duration);
            let dt = 0.0001;
            let speed = |t| {
                (orbit_progress((t + dt) / duration, duration)
                    - orbit_progress((t - dt) / duration, duration))
                    / (2.0 * dt)
            };
            assert!(speed(0.0) < 1e-8 && speed(duration) < 1e-8);
            assert!((speed(1.0) - speed(2.0)).abs() < 1e-6);
            assert!((speed(duration - 1.0) - speed(duration - 2.0)).abs() < 1e-6);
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
    fn small_body_view_keeps_subject_centered_until_departure() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            for (i, visit) in VISITS.iter().enumerate() {
                let end = if i + 1 < VISITS.len() {
                    aim_times(i).0
                } else {
                    visit.end
                };
                for tick in 0..100 {
                    let t =
                        visit_motion_start(i) + (end - visit_motion_start(i)) * tick as f64 / 100.0;
                    if visit.body == 8 && t > visit.start + 12.0 {
                        continue;
                    }
                    let bodies = solar_bodies_at(t, day);
                    let cam = solar_camera_at(t, day);
                    let (x, y, _) = cam.view(bodies[visit.body].p, 1280.0, 800.0).unwrap();
                    assert!(
                        (x - 640.0).abs() < if visit.body >= 29 { 0.1 } else { 0.01 }
                            && (y - 400.0).abs() < if visit.body >= 29 { 0.1 } else { 0.01 },
                        "off subject at {t}: {x}, {y}"
                    );
                }
            }
        }
    }
    #[test]
    fn viewing_arcs_are_monotonic_and_subjects_fit() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (visit, item) in VISITS.iter().enumerate() {
                let body = &bodies[item.body];
                let start = viewing_pose(&bodies, visit, 0.0).0.sub(body.p);
                let mut last = start;
                let mut direction: f64 = 0.0;
                for tick in 0..=100 {
                    let phase = tick as f64 / 100.0;
                    if item.body == 8 && phase * viewing_seconds(visit) > 12.0 {
                        continue;
                    }
                    let (eye, target) = viewing_pose(&bodies, visit, phase);
                    let current = eye.sub(body.p);
                    let delta = yaw_delta(last, current);
                    assert!(
                        moon_parent(item.body).is_some()
                            || direction == 0.0
                            || delta * direction >= -1e-9
                    );
                    if delta.abs() > 1e-9 {
                        direction = delta.signum();
                    }
                    last = current;
                    let cam = Camera::new(eye, target);
                    let (x, y, depth) = cam.view(body.p, 1280.0, 800.0).unwrap();
                    let extent = framing_radius(body.radius);
                    let radius = 760.0 * extent / (depth * depth - extent * extent).sqrt();
                    assert!(x - radius >= 0.0 && x + radius <= 1280.0);
                    assert!(y - radius >= 39.99 && y + radius <= 760.01);
                }
            }
        }
    }
    #[test]
    fn viewing_endpoints_keep_sun_or_parent_in_sight() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (i, visit) in VISITS.iter().enumerate() {
                if visit.body == 9 || visit.body >= 29 {
                    continue;
                }
                let context = moon_parent(visit.body).unwrap_or(9);
                // Earth ends at its arrival heading after exactly one lap;
                // Sun context must occur during that lap, not add a second sweep.
                if visit.body == 2 {
                    assert!((0..=360).any(|tick| {
                        let (eye, target) = viewing_pose(&bodies, i, tick as f64 / 360.0);
                        projected_label(context, &bodies, Camera::new(eye, target), 1280.0, 800.0)
                            .is_some()
                    }));
                    continue;
                }
                let (eye, target) = viewing_pose(&bodies, i, 1.0);
                assert!(
                    projected_label(context, &bodies, Camera::new(eye, target), 1280.0, 800.0)
                        .is_some(),
                    "missing context {context} at body {} day {day}",
                    visit.body
                );
            }
        }
    }
    #[test]
    fn moon_orbits_reveal_parent_and_keep_the_same_sky_projection() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (visit, item) in VISITS.iter().enumerate().filter(|(_, v)| v.body < 29) {
                let Some(parent) = moon_parent(item.body) else {
                    continue;
                };
                let mut seen = false;

                for tick in 0..=360 {
                    let (eye, target) = viewing_pose(&bodies, visit, tick as f64 / 360.0);
                    let cam = Camera::new(eye, target);
                    assert_eq!(cam.zoom, 1.0);
                    seen |= projected_label(parent, &bodies, cam, 1280.0, 800.0).is_some();
                }
                assert!(seen, "parent missing for {} day {day}", item.body);
            }
        }
    }
    #[test]
    fn physical_sun_scale_and_earth_viewpoints() {
        let bodies = solar_bodies(0.0);
        let angular = |i: usize| {
            2.0 * ((SUN_RADIUS / BODY_SCALE) / bodies[i].p.length())
                .asin()
                .to_degrees()
        };
        let displayed = 2.0 * (SUN_RADIUS / bodies[0].p.length()).asin().to_degrees();
        assert!((displayed / angular(0) - BODY_SCALE).abs() < 0.005);
        assert!((1.0..1.6).contains(&displayed));
        assert!((0.50..0.56).contains(&angular(2)));
        assert!(angular(3) < angular(2));
        assert!(angular(0) > angular(1) && angular(1) > angular(2));
        assert_eq!(viewing_seconds(3), 88.0);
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
        let time = VISITS.iter().find(|v| v.body == 8).unwrap().start;
        let bodies = solar_bodies(time);
        let camera = solar_camera(time);
        assert!(visible_label(8, &bodies, camera, 1280.0, 800.0).is_some());
        assert!(visible_label(10, &bodies, camera, 1280.0, 800.0).is_none());
        assert!(visible_label(12, &bodies, camera, 1280.0, 800.0).is_none());
        let away = Camera::new(camera.eye, camera.eye.add(camera.forward.mul(-1.0)));
        assert!(visible_label(8, &bodies, away, 1280.0, 800.0).is_none());
    }
    #[test]
    fn earth_sweep_does_not_stop_at_lunar_view() {
        let before = solar_camera(185.99);
        let after = solar_camera(186.01);
        assert!(after.eye.sub(before.eye).length() > 1e-9);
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
    fn overview_points_do_not_mask_neighboring_names() {
        let bodies = solar_bodies(0.0);
        let cam = solar_camera(FINALE_START + 45.0);
        for i in 0..8 {
            let (x, y, _) = visible_label(i, &bodies, cam, 1280.0, 800.0).unwrap();
            assert!(label_clear_of_bodies(
                (x, y - 18.0, 100.0, 22.0),
                i,
                &bodies,
                cam,
                1280.0,
                800.0
            ));
        }
    }
    #[test]
    fn navigation_restores_planets_and_prioritizes_the_destination() {
        let bodies = solar_bodies(0.0);
        let top = solar_camera(FINALE_START + 45.0);
        let candidates = navigation_candidates(FINALE_START + 45.0, &bodies, top, 1280.0, 800.0);
        assert!((0..8).all(|i| candidates.iter().any(|v| v.0 == i)));
        for (i, pair) in VISITS.windows(2).enumerate() {
            let acquired = aim_times(i).1;
            let mut transferred = false;
            for tick in 0..=200 {
                let time = acquired + (pair[0].end - acquired) * tick as f64 / 200.0;
                let cam = solar_camera(time);
                let candidates = navigation_candidates(time, &bodies, cam, 1280.0, 800.0);
                let resolved = projected_label(pair[1].body, &bodies, cam, 1280.0, 800.0)
                    .is_some_and(|(_, _, r)| r >= 2.0);
                if resolved {
                    transferred = true;
                    assert!(candidates.iter().any(|c| c.0 == pair[1].body));
                    assert_eq!(navigation_subject(time), Some(pair[1].body));
                } else {
                    assert!(!transferred, "caption must not bounce back during approach");
                    assert_eq!(navigation_subject(time), Some(pair[1].body));
                    if projected_label(pair[1].body, &bodies, cam, 1280.0, 800.0).is_some() {
                        assert!(candidates.iter().any(|c| c.0 == pair[1].body));
                    }
                }
            }
            assert!(transferred);
            let turn = aim_times(i).0;
            assert_eq!(navigation_subject(turn - 0.001), Some(pair[0].body));
            for tick in 0..=100 {
                let time = turn + (pair[0].end - turn) * tick as f64 / 100.0;
                assert_eq!(navigation_subject(time), Some(pair[1].body));
            }
        }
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
        let cam = solar_camera(FINALE_START + 45.0);
        // The same camera must label all eight planets even outside overview.
        for time in [30.0, 186.0, 370.0, FINALE_START + 45.0] {
            let candidates = navigation_candidates(time, &bodies, cam, 1280.0, 800.0);
            assert!((0..8).all(|i| candidates.iter().any(|c| c.0 == i)));
        }
    }
    #[test]
    fn companion_labels_wait_for_planet_arrival_and_hide_on_departure() {
        for (i, visit) in VISITS.iter().enumerate().filter(|(_, v)| v.body < 8) {
            for body in 8..BODY_NAMES.len() {
                if moon_parent(body) != Some(visit.body) {
                    continue;
                }
                for tick in 0..100 {
                    let previous = i - 1;
                    let start = aim_times(previous).0;
                    let t = start + (visit.start - start) * tick as f64 / 100.0;
                    assert!(
                        !moon_label_allowed(body, t),
                        "early companion {body} at {t}"
                    );
                }
                assert!(moon_label_allowed(body, visit.start));
            }
        }
        // Local hops retain the arrived system; leaving it hides all companions.
        for (i, visit) in VISITS.iter().enumerate().take(VISITS.len() - 1) {
            let parent = moon_parent(visit.body).unwrap_or(visit.body);
            let next = VISITS[i + 1].body;
            let local = moon_parent(next).unwrap_or(next) == parent;
            for body in 8..BODY_NAMES.len() {
                if moon_parent(body) == Some(parent) {
                    assert_eq!(moon_label_allowed(body, aim_times(i).0 + 0.01), local);
                }
            }
        }
    }
    #[test]
    fn moon_names_are_limited_to_their_parent_system() {
        for visit in VISITS {
            for index in (8..BODY_NAMES.len()).filter(|i| moon_parent(*i).is_some()) {
                let system = moon_parent(visit.body).unwrap_or(visit.body);
                assert_eq!(
                    moon_label_allowed(index, visit.start + 2.0),
                    moon_parent(index) == Some(system)
                );
            }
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
        let candidates = navigation_candidates(FINALE_START + 45.0, &bodies, cam, 1280.0, 800.0);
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
    fn viewing_passes_follow_requested_arcs_and_approaches_stay_centered() {
        let bodies = solar_bodies(0.0);
        for (i, visit) in VISITS.iter().enumerate() {
            let mut last = route_pose(&bodies, i, 0.0).0.sub(bodies[visit.body].p);
            let mut rotation = 0.0;
            for tick in 1..=100 {
                if matches!(visit.body, 2 | 8) {
                    break;
                }
                let phase = tick as f64 / 100.0
                    * if i + 1 == VISITS.len() {
                        1.0
                    } else {
                        view_phase(i)
                    };
                let (eye, target) = route_pose(&bodies, i, phase);
                let radial = eye.sub(bodies[visit.body].p);
                rotation +=
                    (radial.y.atan2(radial.x) - last.y.atan2(last.x) + PI).rem_euclid(TAU) - PI;
                assert!(
                    target
                        .sub(eye)
                        .unit()
                        .dot(bodies[visit.body].p.sub(eye).unit())
                        > 0.999999
                );
                last = radial;
            }
            assert!(moon_parent(visit.body).is_some() || rotation.abs() < TAU - 0.01);
            if i > 0 {
                let a = route_pose(&bodies, i - 1, 1.0);
                let b = route_pose(&bodies, i, 0.0);
                for tick in 0..=100 {
                    let phase = TURN_PHASE + (1.0 - TURN_PHASE) * tick as f64 / 100.0;
                    let (eye, target) = transfer(
                        a,
                        b,
                        phase,
                        departure_rate(&bodies, i - 1),
                        transfer_seconds(i - 1) >= 20.0,
                    );
                    let cam = Camera::new(eye, target);
                    let (x, y, _) = cam.view(bodies[visit.body].p, 1280.0, 800.0).unwrap();
                    let tolerance = if visit.body >= 29 { 0.1 } else { 1e-6 };
                    assert!((x - 640.0).abs() < tolerance && (y - 400.0).abs() < tolerance);
                }
            }
        }
    }
    #[test]
    fn speed_readout_uses_camera_distance_and_light_speed_units() {
        assert_eq!(speed_text(0.25), "0.25 Impulse");
        assert_eq!(speed_text(12.0), "Warp 2.1");
        for day in [2451545.0, 2461396.5, 2462502.5] {
            assert!(travel_speed_c(FINALE_START + 45.0, day) < 1e-8);
            let arrival = VISITS[1].start;
            let departure = arrival - transfer_seconds(0);
            let peak = (0..200)
                .map(|tick| {
                    travel_speed_c(departure + tick as f64 / 200.0 * transfer_seconds(0), day)
                })
                .fold(0.0, f64::max);
            assert!(peak > 1.0);
            assert!(travel_speed_c(departure + 0.001, day) > 0.0);
            assert!(travel_speed_c(arrival - 0.1, day) < peak * 0.01);
        }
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
    fn sun_view_moves_the_camera_through_a_level_partial_arc() {
        let bodies = solar_bodies(0.0);
        let start = viewing_pose(&bodies, 0, 0.0).0;
        let end = viewing_pose(&bodies, 0, 1.0).0;
        assert!((yaw_delta(start, end).abs() - PI / 4.0).abs() < 1e-12);
        for tick in 0..=100 {
            let (eye, target) = viewing_pose(&bodies, 0, tick as f64 / 100.0);
            assert!(eye.z.abs() < 1e-12);
            assert!((eye.length() - start.length()).abs() < 1e-12);
            assert!(target.length() < 1e-12);
        }
        assert!(solar_camera(25.0).eye.sub(solar_camera(35.0).eye).length() > SUN_RADIUS * 0.5);
        assert!(
            (solar_bodies(35.0)[9].spin - solar_bodies(25.0)[9].spin - 10.0 / 2500.0).abs() < 1e-12
        );
    }
    #[test]
    fn moon_flights_are_shorter_and_still_arrive_gently() {
        for (i, pair) in VISITS.windows(2).enumerate() {
            if !moon_parent(pair[1].body).is_some() {
                continue;
            }
            let duration = transfer_seconds(i);
            assert_eq!(duration, 6.0);
            let departure = pair[0].end - duration;
            let arrival = solar_camera(pair[0].end).eye;
            let before = solar_camera(pair[0].end - 0.01).eye;
            let body = &solar_bodies(0.0)[pair[1].body];
            assert!(arrival.sub(before).length() < body.radius * 0.001);
            assert!(solar_camera(departure).eye.sub(arrival).length() > body.radius * 2.0);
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
    fn departure_advances_earlier_without_changing_endpoints() {
        assert_eq!(earlier_progress(0.0), 0.0);
        assert_eq!(earlier_progress(1.0), 1.0);
        for phase in [0.05, 0.1, 0.2, 0.3] {
            assert!(smooth(earlier_progress(phase)) > smooth(phase) * 1.3);
        }
    }
    #[test]
    fn acquired_heading_launches_immediately_at_a_visible_body_scale() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (i, pair) in VISITS.windows(2).enumerate() {
                let departure = pair[0].end - transfer_seconds(i);
                assert!((aim_times(i).1 - departure).abs() < 1e-9);
                assert!((departure - aim_times(i).0 - CLEARANCE_SECONDS).abs() < 1e-9);
                let turning = solar_camera_at(aim_times(i).0, day);
                let moving = solar_camera_at(aim_times(i).0 + 1.0, day);
                assert!(
                    moving.eye.sub(turning.eye).length() > bodies[pair[0].body].radius * 0.05,
                    "slow departure body {} day {day}: {} radii",
                    pair[0].body,
                    moving.eye.sub(turning.eye).length() / bodies[pair[0].body].radius
                );
                let start = solar_camera_at(departure, day);
                let after = solar_camera_at(departure + 0.5, day);
                assert!(
                    after.eye.sub(start.eye).length()
                        > travel_speed_c(departure, day) * 299792.458 / AU_KM * 0.49,
                    "imperceptible launch from {} on {}",
                    pair[0].body,
                    day
                );
                let heading = bodies[pair[1].body].p.sub(start.eye).unit();
                assert!(after.eye.sub(start.eye).unit().dot(heading) > 0.999999);
            }
        }
    }
    #[test]
    fn departure_keeps_moving_through_turn_and_cruise_handoffs() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (i, visit) in VISITS.iter().enumerate().take(VISITS.len() - 1) {
                let departure = visit.end - transfer_seconds(i);
                let join_speed = travel_speed_c(departure, day);
                assert!(join_speed > 0.0);
                assert!(departure_rate(&bodies, i) <= 1.300001);
                let mut peak = 0.0f64;
                let mut lowest = 1.0f64;
                for tick in 0..=300 {
                    let window = if VISITS[i + 1].body >= 29 { 0.25 } else { 1.0 };
                    let t = departure - window + 2.0 * window * tick as f64 / 300.0;
                    let speed = travel_speed_c(t, day);
                    if peak > 0.0 {
                        lowest = lowest.min(speed / peak);
                    }
                    peak = peak.max(speed);
                }
                assert!(
                    lowest > 0.75,
                    "handoff speed trough for {} at {day}: {lowest}",
                    visit.body
                );
                let speeds: Vec<_> = (0..=200)
                    .map(|tick| {
                        travel_speed_c(departure + transfer_seconds(i) * tick as f64 / 200.0, day)
                    })
                    .collect();
                let peak_index = speeds
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1.total_cmp(b.1))
                    .unwrap()
                    .0;
                let mut previous_peak = speeds[0];
                for speed in &speeds[..=peak_index] {
                    assert!(
                        *speed >= previous_peak * 0.98,
                        "cruise handoff dip for {} at {day}",
                        visit.body
                    );
                    previous_peak = previous_peak.max(*speed);
                }
                let before = travel_speed_c(departure - 0.001, day);
                let after = travel_speed_c(departure + 0.001, day);
                assert!(
                    (before - after).abs() < join_speed * 0.01,
                    "join body {} day {day}: {before} {after} join {join_speed}",
                    visit.body
                );
            }
        }
    }
    #[test]
    fn interplanetary_departures_reach_warp_during_the_turn() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            for i in 0..VISITS.len() - 1 {
                if VISITS[i + 1].body >= 8 {
                    continue;
                }
                let (start, end) = aim_times(i);
                assert!(
                    travel_speed_c(start + (end - start) * 0.8, day) > 1.0,
                    "not at warp before aiming finished: visit {i}, day {day}"
                );
            }
        }
    }
    #[test]
    fn low_impulse_departures_accelerate_without_a_cruise_plateau() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            for (i, visit) in VISITS.iter().enumerate().take(VISITS.len() - 1) {
                if transfer_seconds(i) < 20.0 {
                    continue;
                }
                let start = visit.end - transfer_seconds(i);
                let speed = travel_speed_c(start, day);
                if speed >= 1.0 {
                    continue;
                }
                assert!(
                    travel_speed_c(start + 0.5, day) > speed * 1.5,
                    "slow half-second launch from {} on {day}",
                    visit.body
                );
                assert!(
                    travel_speed_c(start + 1.0, day) > speed * 3.0,
                    "low impulse plateau from {} on {day}",
                    visit.body
                );
            }
        }
    }
    #[test]
    fn planet_transfers_take_twenty_seconds_and_moon_hops_six() {
        for (i, pair) in VISITS.windows(2).enumerate() {
            assert_eq!(pair[0].end, pair[1].start);
            let expected = if moon_parent(pair[1].body).is_some() {
                6.0
            } else {
                20.0
            };
            assert_eq!(transfer_seconds(i), expected);
            assert!((pair[1].start - aim_times(i).1 - expected).abs() < 1e-9);
        }
        // Preserve twenty-second flight; allow eight seconds for a directed turn.
        assert_eq!(VISITS[1].start, 52.0);
        assert!((viewing_seconds(0) - 4.0).abs() < 1e-9);
        assert_eq!(VISITS.last().unwrap().end, FINALE_START);
        assert_eq!(JOURNEY_SECONDS - FINALE_START, 80.0);
    }
    #[test]
    fn long_flights_peak_early_and_spend_time_on_visible_approach() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for i in 0..VISITS.len() - 1 {
                if transfer_seconds(i) < 20.0 || VISITS[i + 1].body >= 29 {
                    continue;
                }
                let a = (route_pose(&bodies, i, 1.0).0, bodies[VISITS[i].body].p);
                let b = (
                    route_pose(&bodies, i + 1, 0.0).0,
                    bodies[VISITS[i + 1].body].p,
                );
                let launch = departure_rate(&bodies, i);
                let mut peak = (0, 0.0f64);
                let mut resolved = 1000;
                for tick in 1..1000 {
                    let phase = tick as f64 / 1000.0;
                    let progress = flight_progress(a, b, phase, launch, true);
                    let rate =
                        (flight_progress(a, b, phase + 0.0001, launch, true) - progress) / 0.0001;
                    if rate > peak.1 {
                        peak = (tick, rate);
                    }
                    let camera = transfer(a, b, phase, launch, true).0;
                    let target = &bodies[VISITS[i + 1].body];
                    let diameter = 1520.0 * target.radius / camera.sub(target.p).length();
                    if diameter >= 6.0 {
                        resolved = resolved.min(tick);
                    }
                }
                eprintln!(
                    "flight {} -> {} day {day}: peak {:.1}s, 6px at {:.1}s of {}s",
                    VISITS[i].body,
                    VISITS[i + 1].body,
                    peak.0 as f64 / 1000.0 * transfer_seconds(i),
                    resolved as f64 / 1000.0 * transfer_seconds(i),
                    transfer_seconds(i)
                );
                assert!(peak.0 < 120, "peak too late: {peak:?}");
                assert!(resolved < 600, "not enough visible approach: {resolved}");
            }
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
    fn flights_ease_at_each_body_scale() {
        let a = (V::new(0.001, 0.0, 0.0), V::default());
        let b = (V::new(10.0, 0.0, 0.0), V::new(10.00001, 0.0, 0.0));
        assert_eq!(flight_progress(a, b, 0.0, 0.001, true), 0.0);
        assert!((flight_progress(a, b, 1.0, 0.001, true) - 1.0).abs() < 1e-12);
        assert!(flight_progress(a, b, 0.1, 0.001, true) > 0.00005);
        assert!(1.0 - flight_progress(a, b, 0.9, 0.001, true) < (1.0 - smooth(0.9)) * 0.01);
        let mut speed = f64::MAX;
        for phase in [0.5, 0.6, 0.7, 0.8, 0.9, 0.99] {
            let next = (flight_progress(a, b, phase + 0.0001, 0.001, true)
                - flight_progress(a, b, phase, 0.001, true))
                / 0.0001;
            assert!(
                next < speed,
                "braking must be progressive throughout the final half"
            );
            speed = next;
        }
        let mut prior = 0.0;
        for tick in 0..=1000 {
            let p = flight_progress(a, b, tick as f64 / 1000.0, 0.001, true);
            assert!(p >= prior);
            prior = p;
        }
    }
    #[test]
    fn transfers_follow_a_straight_line_without_an_extra_turn() {
        let bodies = solar_bodies(0.0);
        for i in 0..VISITS.len() - 1 {
            let a = route_pose(&bodies, i, 1.0);
            let b = route_pose(&bodies, i + 1, 0.0);
            for tick in 0..=100 {
                let phase = tick as f64 / 100.0;
                let (eye, target) = transfer(
                    a,
                    b,
                    phase,
                    departure_rate(&bodies, i),
                    transfer_seconds(i) >= 20.0,
                );
                if phase <= TURN_PHASE {
                    assert!(eye.sub(a.0).length() < 1e-10);
                }
                if (TURN_PHASE..1.0).contains(&phase) {
                    let heading = b.0.sub(a.0).unit();
                    assert!(eye.sub(a.0).cross(heading).length() < 1e-10);
                    assert!(target.sub(eye).unit().dot(heading) > 0.999999);
                }
            }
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
    fn dated_routes_remain_clear_and_turn_without_single_frame_snaps() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for tick in 0..(JOURNEY_SECONDS * 20.0) as usize {
                let t = tick as f64 / 20.0;
                let a = solar_camera_at(t, day);
                let b = solar_camera_at(t + 1.0 / 60.0, day);
                assert!(
                    a.forward.dot(b.forward) > (1.0f64 / 60.0).cos(),
                    "fast turn at {t} day {day}"
                );
                assert!(a.up.dot(b.up) > 0.995, "roll snap at {t} day {day}");
                for body in &bodies {
                    assert!(
                        a.eye.sub(body.p).length() > body.radius * 1.05,
                        "collision {t} day {day}"
                    );
                }
            }
        }
    }
    #[test]
    fn flight_stays_level_without_artificial_altitude() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for (index, visit) in VISITS.iter().enumerate() {
                if moon_parent(visit.body).is_some() {
                    continue;
                }
                for tick in 0..=100 {
                    let phase = tick as f64 / 100.0;
                    let (eye, _) = route_pose(&bodies, index, phase);
                    let end_z = route_pose(&bodies, index, 1.0).0.z;
                    let body_z = bodies[visit.body].p.z;
                    let allowance = viewing_distance(bodies[visit.body].radius) * 0.2;
                    assert!(
                        eye.z >= body_z.min(end_z) - allowance,
                        "low z for {}",
                        visit.body
                    );
                    assert!(
                        eye.z <= body_z.max(end_z) + allowance,
                        "high z for {}",
                        visit.body
                    );
                }
            }
            for index in 0..VISITS.len() - 1 {
                let a = route_pose(&bodies, index, 1.0);
                let b = route_pose(&bodies, index + 1, 0.0);
                for tick in 0..=100 {
                    let phase = tick as f64 / 100.0;
                    let (eye, target) = transfer(
                        a,
                        b,
                        phase,
                        departure_rate(&bodies, index),
                        transfer_seconds(index) >= 20.0,
                    );
                    assert!(eye.z >= a.0.z.min(b.0.z) - 1e-10);
                    assert!(eye.z <= a.0.z.max(b.0.z) + 1e-10);
                    assert!(Camera::new(eye, target).right.z.abs() < 1e-10);
                    if phase <= TURN_PHASE {
                        assert!((eye.z - a.0.z).abs() < 1e-10);
                    }
                    if phase >= 1.0 {
                        assert!((eye.z - b.0.z).abs() < 1e-10);
                    }
                }
            }
        }
        assert_eq!(opening_direction().z, 0.0);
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
    fn route_boundaries() -> Vec<f64> {
        let mut points = vec![
            0.0,
            20.0,
            190.0,
            202.0,
            212.0,
            224.0,
            FINALE_START,
            FINALE_START + 20.0,
            FINALE_START + 40.0,
            FINALE_START + 55.0,
            JOURNEY_SECONDS,
        ];
        let moon_start = VISITS.iter().find(|v| v.body == 8).unwrap().start;
        points.extend([12.0, 24.0, 144.0, 164.0].map(|s| moon_start + s));
        for (i, visit) in VISITS.iter().enumerate() {
            let start = if i == 0 { 20.0 } else { visit.start };
            let end = visit.end - transfer_seconds(i);
            let view_end = if i + 1 < VISITS.len() {
                view_phase(i)
            } else {
                1.0
            };
            for f in [0.4, 0.5, 0.55, 0.8, 0.9, 1.0] {
                points.push(start + (end - start) * view_end * f);
            }
            if i + 1 < VISITS.len() {
                points.push(start + (end - start) * view_phase(i));
                points.push(aim_times(i).1);
                points.push(aim_times(i).0 + CLEARANCE_SECONDS * 0.8);
                points.push(aim_times(i).0 + CLEARANCE_SECONDS * 0.65);
                points.push(aim_times(i).0 + CLEARANCE_SECONDS * departure_ramp_start(i));
                for f in [0.0, TURN_PHASE, CRUISE_BLEND_PHASE, 1.0] {
                    points.push(end + transfer_seconds(i) * f);
                }
            }
        }
        points
    }
    #[test]
    fn flight_velocity_and_angular_steps_are_continuous() {
        for t in route_boundaries() {
            let dt = if navigation_subject(t).is_some_and(|i| i >= 29) {
                0.001
            } else {
                0.0001
            };
            let a = solar_camera(t - dt);
            let b = solar_camera(t);
            let c = solar_camera(t + dt);
            let va = b.eye.sub(a.eye).mul(1.0 / dt);
            let vb = c.eye.sub(b.eye).mul(1.0 / dt);
            assert!(
                va.sub(vb).length() < 0.002,
                "velocity jump at {t}: {:?}",
                va.sub(vb)
            );
            let wa = b.forward.sub(a.forward).mul(1.0 / dt);
            let wb = c.forward.sub(b.forward).mul(1.0 / dt);

            let tolerance = if navigation_subject(t).is_some_and(|i| i >= 29) {
                0.01
            } else {
                0.002
            };
            assert!(
                wa.sub(wb).length() < tolerance,
                "angular jump at {t}: {}",
                wa.sub(wb).length()
            );
        }
    }
    #[test]
    fn solar_scale_and_camera_remain_consistent() {
        assert!((PLANETS[4].radius / PLANETS[2].radius - 11.209).abs() < 0.01);
        let bodies = solar_bodies(400.0);
        assert!((bodies[2].radius / bodies[8].radius * MOON_VISUAL_SCALE - 3.6708).abs() < 0.001);
        assert!((350000.0..410000.0).contains(&(bodies[8].p.sub(bodies[2].p).length() * AU_KM)));
        for tick in 0..(JOURNEY_SECONDS * 10.0) as usize {
            let t = tick as f64 / 10.0;
            let camera = solar_camera(t);
            assert!(camera.eye.length().is_finite());
            for vector in [camera.forward, camera.up, camera.right] {
                assert!((vector.length() - 1.0).abs() < 1e-9);
            }
            assert!(camera.forward.dot(camera.up).abs() < 1e-9);
            for body in solar_bodies(t) {
                assert!(
                    camera.eye.sub(body.p).length() > body.radius * 1.05,
                    "collision at {t}, map {}",
                    body.map
                );
            }
        }
        for boundary in route_boundaries() {
            let before = solar_camera(boundary - 0.000001);
            let after = solar_camera(boundary + 0.000001);
            assert!(
                before.eye.sub(after.eye).length() < 0.0001,
                "position join {boundary}"
            );
            assert!(
                before.forward.sub(after.forward).length() < 0.0001,
                "direction join {boundary}"
            );
        }
    }
    #[test]
    fn expedition_visits_planets_in_order_and_repeats_after_thirteen_minutes() {
        assert_eq!(
            VISITS
                .iter()
                .filter(|v| v.body < 8)
                .map(|v| v.body)
                .collect::<Vec<_>>(),
            (0..8).collect::<Vec<_>>()
        );
        assert_eq!(VISITS[0].body, 9);
        assert_eq!(VISITS.last().unwrap().end, FINALE_START);
        for t in [0.0, 48.0, 400.0, 1090.0, 1600.0, 1799.0] {
            let a = solar_camera(t);
            let b = solar_camera(t + JOURNEY_SECONDS);
            assert!(a.eye.sub(b.eye).length() < 1e-10);
            assert!(a.forward.sub(b.forward).length() < 1e-10);
        }
        assert!(solar_camera(0.0).eye.length() > 99.0);
        assert!(solar_camera(20.0).eye.length() < SUN_RADIUS * 4.0);
        // Sun stays centered in the distant opening and closing view.
        assert!(solar_camera(0.0).forward.dot(opening_direction()) < -0.9999);
    }
    #[test]
    fn ending_holds_entire_system_overhead_without_return_visits() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            let bodies = solar_bodies_at(0.0, day);
            for t in [
                FINALE_START + 40.0,
                FINALE_START + 45.0,
                FINALE_START + 54.9,
            ] {
                let cam = solar_camera_at(t, day);
                assert!(cam.forward.dot(V::new(0.0, 0.0, -1.0)) > 0.999999);
                for i in 0..8 {
                    let (x, y, _) = visible_label(i, &bodies, cam, 1280.0, 800.0).unwrap();
                    assert!(x > 40.0 && x < 1240.0 && y > 40.0 && y < 760.0);
                }
            }
            let mut prior = 0.0;
            for tick in (FINALE_START * 10.0) as usize..(JOURNEY_SECONDS * 10.0) as usize {
                let t = tick as f64 / 10.0;
                let cam = solar_camera_at(t, day);
                let nearest = bodies
                    .iter()
                    .take(8)
                    .map(|b| cam.eye.sub(b.p).length())
                    .fold(f64::MAX, f64::min);
                // Retreat monotonically from Neptune, then stay at overview
                // distance while centering over the inclined planetary orbits.
                if t < FINALE_START + 20.0 {
                    let last = bodies[VISITS.last().unwrap().body].p;
                    let distance = cam.eye.sub(last).length();
                    assert!(distance + 1e-7 >= prior, "return descent at {t} day {day}");
                    prior = distance;
                } else {
                    assert!(nearest > overview_height(&bodies) * 0.95);
                }
            }
        }
    }
    #[test]
    fn saturn_pass_stays_clear_of_rings() {
        for day in [2451545.0, 2461396.5, 2462502.5] {
            for tick in (VISITS.iter().find(|v| v.body == 5).unwrap().start * 10.0) as usize
                ..(VISITS.iter().find(|v| v.body == 6).unwrap().start * 10.0) as usize
            {
                let t = tick as f64 / 10.0;
                let bodies = solar_bodies_at(t, day);
                let saturn = &bodies[5];
                let delta = solar_camera_at(t, day)
                    .eye
                    .sub(saturn.p)
                    .mul(1.0 / saturn.radius);
                let axis = V::new(0.0, -saturn.tilt.sin(), saturn.tilt.cos());
                let height = delta.dot(axis);
                let radius = delta.sub(axis.mul(height)).length();
                assert!(
                    radius < 1.11 || radius > 2.33 || height.abs() > 0.005,
                    "ring crossing at {t} on {day}: {radius} {height}"
                );
            }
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
            Camera::new(close_pose(body, 0.0).0, body.p),
        )
        .unwrap();
        let stride = image.stride() as usize;
        let data = image.data().unwrap();
        assert_eq!(data[3], 0);
        assert_eq!(data[48 * stride + 48 * 4 + 3], 255);
        assert!(MAPS.iter().all(|bytes| Texture::load(bytes).is_ok()));
    }
}
