//! Bundled spacecraft geometry within Solar Journey's shared CPU scene.
//! Offline conversion removes the need for a runtime model parser or network.
use super::{Camera, SolarBody, Texture, V};
use cairo::{Context, Error, Format, ImageSurface};

const DATA: [(&[u8], &[u8]); 4] = [
    (
        include_bytes!("../../../design/solar/spacecraft/iss.mesh"),
        include_bytes!("../../../design/solar/spacecraft/iss.png"),
    ),
    (
        include_bytes!("../../../design/solar/spacecraft/hubble.mesh"),
        include_bytes!("../../../design/solar/spacecraft/hubble.png"),
    ),
    (
        include_bytes!("../../../design/solar/spacecraft/discovery.mesh"),
        include_bytes!("../../../design/solar/spacecraft/discovery.png"),
    ),
    (
        include_bytes!("../../../design/solar/spacecraft/voyager.mesh"),
        include_bytes!("../../../design/solar/spacecraft/voyager.png"),
    ),
];
#[derive(Clone, Copy)]
struct Vertex {
    p: V,
    n: V,
    uv: [f64; 2],
}
pub(super) struct Mesh {
    vertices: Vec<Vertex>,
    faces: Vec<[usize; 4]>,
    materials: Vec<[f64; 2]>,
    atlas: Texture,
}
impl Mesh {
    fn load(data: &[u8], image: &[u8]) -> Result<Self, Error> {
        if data.get(..8) != Some(b"OPMESH01") {
            return Err(Error::ReadError);
        }
        let mut cursor = 8;
        let mut word = || {
            let bytes: [u8; 4] = data
                .get(cursor..cursor + 4)
                .ok_or(Error::ReadError)?
                .try_into()
                .map_err(|_| Error::ReadError)?;
            cursor += 4;
            Ok::<u32, Error>(u32::from_le_bytes(bytes))
        };
        let nv = word()? as usize;
        let nf = word()? as usize;
        let nm = word()? as usize;
        if nv > 400_000
            || nf > 300_000
            || nm == 0
            || nm > 64
            || data.len() != 20 + nv * 32 + nf * 16 + nm * 8
        {
            return Err(Error::ReadError);
        }
        let mut vertices = Vec::with_capacity(nv);
        for _ in 0..nv {
            let mut v = [0.; 8];
            for x in &mut v {
                *x = f32::from_bits(word()?) as f64;
            }
            if v.iter().any(|x| !x.is_finite()) {
                return Err(Error::ReadError);
            }
            vertices.push(Vertex {
                p: V::new(v[0], v[1], v[2]),
                n: V::new(v[3], v[4], v[5]),
                uv: [v[6], v[7]],
            });
        }
        let mut faces = Vec::with_capacity(nf);
        for _ in 0..nf {
            let f = [
                word()? as usize,
                word()? as usize,
                word()? as usize,
                word()? as usize,
            ];
            if f[..3].iter().any(|i| *i >= nv) || f[3] >= nm {
                return Err(Error::ReadError);
            }
            faces.push(f);
        }
        let mut materials = Vec::with_capacity(nm);
        for _ in 0..nm {
            materials.push([
                f32::from_bits(word()?) as f64,
                f32::from_bits(word()?) as f64,
            ]);
        }
        Ok(Self {
            vertices,
            faces,
            materials,
            atlas: Texture::load(image)?,
        })
    }
    fn texel(&self, material: usize, uv: [f64; 2]) -> u32 {
        let columns = (self.materials.len() as f64).sqrt().ceil() as usize;
        let rows = self.materials.len().div_ceil(columns);
        let u = (material % columns) as f64 + (2.0 + uv[0].clamp(0.0, 1.0) * 507.0) / 512.0;
        let v = (material / columns) as f64 + (2.0 + uv[1].clamp(0.0, 1.0) * 507.0) / 512.0;
        self.atlas.sample(u / columns as f64, v / rows as f64)
    }
}
pub(super) fn load() -> Result<Vec<Mesh>, Error> {
    DATA.iter().map(|(m, t)| Mesh::load(m, t)).collect()
}
// NASA models are Y-up. Orient them in the ecliptic using a fixed local pose;
// the camera moves around actual geometry, never a camera-facing billboard.
#[derive(Clone, Copy)]
struct Projected {
    x: f64,
    y: f64,
    z: f64,
    n: V,
    uv: [f64; 2],
}
pub(super) fn draw(
    c: &Context,
    mesh: &Mesh,
    body: &SolarBody,
    cam: Camera,
    w: f64,
    h: f64,
) -> Result<(), Error> {
    let Some((cx, cy, depth)) = cam.view(body.p, w, h) else {
        return Ok(());
    };
    let radius = h * 0.95 * cam.zoom * body.radius / (depth - body.radius).max(body.radius * 0.1);
    if radius < 0.6 {
        return Ok(());
    }
    // Render only the object's screen bounds, with 1.5x sampling for thin trusses.
    let left = (cx - radius - 2.0).floor().max(0.0);
    let top = (cy - radius - 2.0).floor().max(0.0);
    let width = ((cx + radius + 2.0).ceil().min(w) - left).max(0.0);
    let height = ((cy + radius + 2.0).ceil().min(h) - top).max(0.0);
    if width < 1.0 || height < 1.0 {
        return Ok(());
    }
    let scale = 1.5;
    let sw = (width * scale).ceil() as usize;
    let sh = (height * scale).ceil() as usize;
    let mut surface = ImageSurface::create(Format::ARgb32, sw as i32, sh as i32)?;
    let stride = surface.stride() as usize;
    let mut zbuffer = vec![f64::INFINITY; sw * sh];
    let offset = body.p.sub(cam.eye);
    let pitch: f64 = match body.map - super::CRAFT_MAP {
        0 => 0.3,
        1 => 0.45,
        2 => 0.18,
        _ => 1.1,
    };
    let (sp, cp) = pitch.sin_cos();
    let (sy, cy) = body.tilt.sin_cos();
    let bx = V::new(cy, sy, 0.0);
    let by = V::new(sp * sy, -sp * cy, cp);
    let bz = V::new(cp * sy, -cp * cy, -sp);
    let rotate = |v: V| bx.mul(v.x).add(by.mul(v.y)).add(bz.mul(v.z));

    let points: Vec<_> = mesh
        .vertices
        .iter()
        .map(|v| {
            // Subtract the astronomical origin before adding metre-scale detail.
            let d = offset.add(rotate(v.p).mul(body.radius));
            let z = d.dot(cam.forward);
            Projected {
                x: (w * 0.5 + h * 0.95 * cam.zoom * d.dot(cam.right) / z - left) * scale,
                y: (h * 0.5 - h * 0.95 * cam.zoom * d.dot(cam.up) / z - top) * scale,
                z,
                n: rotate(v.n),
                uv: v.uv,
            }
        })
        .collect();
    let sun = body.p.mul(-1.0).unit();
    let view = offset.mul(-1.0).unit();
    let half = sun.add(view).unit();
    {
        let mut bytes = surface.data().map_err(|_| Error::ReadError)?;
        for face in &mesh.faces {
            let [a, b, d] = [points[face[0]], points[face[1]], points[face[2]]];
            if a.z <= 0.0 || b.z <= 0.0 || d.z <= 0.0 {
                continue;
            }
            let area = (b.x - a.x) * (d.y - a.y) - (b.y - a.y) * (d.x - a.x);
            if area.abs() < 0.08 {
                continue;
            }
            let x0 = a.x.min(b.x).min(d.x).floor().max(0.0) as usize;
            let y0 = a.y.min(b.y).min(d.y).floor().max(0.0) as usize;
            let x1 = a.x.max(b.x).max(d.x).ceil().max(0.0).min(sw as f64) as usize;
            let y1 = a.y.max(b.y).max(d.y).ceil().max(0.0).min(sh as f64) as usize;
            let [metal, rough] = mesh.materials[face[3]];
            for y in y0..y1 {
                for x in x0..x1 {
                    let px = x as f64 + 0.5;
                    let py = y as f64 + 0.5;
                    let u = ((b.x - px) * (d.y - py) - (b.y - py) * (d.x - px)) / area;
                    let v = ((d.x - px) * (a.y - py) - (d.y - py) * (a.x - px)) / area;
                    let q = 1.0 - u - v;
                    if u < 0.0 || v < 0.0 || q < 0.0 {
                        continue;
                    }
                    let inv = u / a.z + v / b.z + q / d.z;
                    let z = 1.0 / inv;
                    let index = y * sw + x;
                    if z >= zbuffer[index] {
                        continue;
                    }
                    let weights = [u / a.z * z, v / b.z * z, q / d.z * z];
                    let n =
                        a.n.mul(weights[0])
                            .add(b.n.mul(weights[1]))
                            .add(d.n.mul(weights[2]))
                            .unit();
                    // Thin solar panels are double-sided, matching their glTF materials.
                    let n = if n.dot(view) < 0.0 { n.mul(-1.0) } else { n };
                    let diffuse = n.dot(sun).max(0.0);
                    let spec = n.dot(half).max(0.0).powf(12.0 + 72.0 * (1.0 - rough))
                        * (0.12 + metal * 0.45)
                        * diffuse;
                    let uv = [
                        a.uv[0] * weights[0] + b.uv[0] * weights[1] + d.uv[0] * weights[2],
                        a.uv[1] * weights[0] + b.uv[1] * weights[1] + d.uv[1] * weights[2],
                    ];
                    let color = mesh.texel(face[3], uv);
                    let mut rgb = 0xff000000;
                    for shift in [0, 8, 16] {
                        let channel = ((color >> shift) & 255) as f64;
                        rgb |= ((channel * (0.16 + 0.84 * diffuse) + 255.0 * spec).min(255.0)
                            as u32)
                            << shift;
                    }
                    zbuffer[index] = z;
                    let at = y * stride + x * 4;
                    bytes[at..at + 4].copy_from_slice(&rgb.to_ne_bytes());
                }
            }
        }
    }
    surface.mark_dirty();
    c.save()?;
    c.translate(left, top);
    c.scale(1.0 / scale, 1.0 / scale);
    c.set_source_surface(&surface, 0.0, 0.0)?;
    c.source().set_filter(cairo::Filter::Bilinear);
    c.paint()?;
    c.restore()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detailed_models_render_and_change_with_camera_angle() {
        for (i, mesh) in load().unwrap().iter().enumerate() {
            let body = SolarBody {
                p: V::new(1.0, 0.0, 0.0),
                radius: 0.001,
                map: super::super::CRAFT_MAP + i,
                tilt: 0.7,
                spin: 0.0,
            };
            let render = |angle: f64| {
                let eye = body
                    .p
                    .add(V::new(angle.cos(), angle.sin(), 0.2).unit().mul(0.004));
                let cam = Camera::new(eye, body.p);
                let mut image = ImageSurface::create(Format::ARgb32, 480, 320).unwrap();
                {
                    let c = Context::new(&image).unwrap();
                    draw(&c, mesh, &body, cam, 480.0, 320.0).unwrap();
                }
                let pixels = image.data().unwrap().to_vec();
                assert!(
                    pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|p| p[3] > 0)
                        .count()
                        > 250,
                    "empty spacecraft {i}"
                );
                pixels
            };
            let a = render(2.0);
            assert_eq!(a, render(2.0));
            assert_ne!(a, render(2.7));
        }
    }
    #[test]
    fn bundled_meshes_are_bounded_valid_and_detailed() {
        let meshes = load().unwrap();
        assert_eq!(meshes.len(), 4);
        for m in meshes {
            assert!(m.faces.len() > 1000);
            assert!(m.vertices.iter().all(|v| v.p.length() < 1.00001));
        }
        assert!(Mesh::load(b"broken", DATA[0].1).is_err());
        assert!(Mesh::load(&DATA[0].0[..100], DATA[0].1).is_err());
    }
}
