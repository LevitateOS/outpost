//! Cast through the actual Rapier shapes. Cache only the stationary hits.
use super::*;
pub const W: usize = 704;
pub const H: usize = 484;
pub struct View {
    eye: Point<f32>,
    forward: Vector<f32>,
    right: Vector<f32>,
    up: Vector<f32>,
    depth: Vec<f32>,
    base: Vec<u32>,
}
impl View {
    const F: f32 = 775.;
    fn ray(&self, x: usize, y: usize) -> Ray {
        Ray::new(
            self.eye,
            self.forward
                + (self.right * (x as f32 - W as f32 / 2.) + self.up * (H as f32 / 2. - y as f32))
                    / Self::F,
        )
    }
    pub fn new(rig: &Rig, side: bool) -> Self {
        let eye = if side {
            point![1.28, 0.39, 0.10]
        } else {
            point![0.94, 0.84, 0.83]
        };
        let forward = (point![0., 0.03, 0.] - eye).normalize();
        let right = forward.cross(&Vector::y()).normalize();
        let mut v = Self {
            eye,
            forward,
            right,
            up: right.cross(&forward),
            depth: vec![3.; W * H],
            base: vec![0x11181d; W * H],
        };
        let light = vector![0.35, 0.85, -0.4];
        for i in 0..W * H {
            let ray = v.ray(i % W, i / W);
            for (_, shape) in rig.shapes.iter().filter(|(_, s)| s.parent().is_none()) {
                if let Some(hit) =
                    shape
                        .shape()
                        .cast_ray_and_get_normal(shape.position(), &ray, v.depth[i], true)
                {
                    v.depth[i] = hit.time_of_impact;
                    let q = ray.point_at(hit.time_of_impact);
                    let local = shape.position().inverse_transform_point(&q);
                    let edge = shape.shape().as_cuboid().unwrap().half_extents - local.coords.abs();
                    let rim = edge.iter().filter(|&&d| d < 0.002).count() >= 2;
                    let tick = (q.z * 20.).rem_euclid(1.) < 0.036 && q.x.abs() > 0.105;
                    let k = if rim || tick {
                        211
                    } else {
                        (54. + 117. * hit.normal.dot(&light).max(0.) + q.y * 130.) as u32
                    };
                    v.base[i] = (k - 10) << 16 | k << 8 | (k + 6);
                }
            }
        }
        v
    }
    pub fn frame(&self, rig: &Rig) -> Vec<u32> {
        let mut pixels = self.base.clone();
        let ball = rig.shapes.get(rig.bodies[rig.ball].colliders()[0]).unwrap();
        let d = rig.position() - self.eye.coords;
        let scale = Self::F / d.dot(&self.forward);
        let x = (W as f32 / 2. + scale * d.dot(&self.right)) as usize;
        let y = (H as f32 / 2. - scale * d.dot(&self.up)) as usize;
        let r = (scale * RADIUS * 1.4).ceil() as usize;
        for row in y.saturating_sub(r)..(y + r + 1).min(H) {
            for col in x.saturating_sub(r)..(x + r + 1).min(W) {
                let i = row * W + col;
                if let Some(hit) = ball.shape().cast_ray_and_get_normal(
                    ball.position(),
                    &self.ray(col, row),
                    self.depth[i],
                    true,
                ) {
                    let l = hit.normal.dot(&vector![0.52, 0.85, 0.09]).max(0.);
                    let highlight = (l.powi(26) * 210.) as u32;
                    pixels[i] = ((141 + (114. * l) as u32) << 16)
                        | ((56 + (124. * l) as u32 + highlight).min(255) << 8)
                        | (16 + highlight);
                }
            }
        }
        pixels
    }
}

#[test]
fn both_views_follow_the_same_ball() {
    let mut rig = Rig::default();
    let views = [View::new(&rig, false), View::new(&rig, true)];
    let first = views.each_ref().map(|v| v.frame(&rig));
    assert_ne!(views[0].base, views[1].base);
    for _ in 0..80 {
        rig.step();
    }
    for (v, start) in views.iter().zip(first) {
        let frame = v.frame(&rig);
        assert!(start != v.base && frame != v.base && start != frame);
    }
}
