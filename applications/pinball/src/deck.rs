//! Switchback. Positions are track bed coordinates in millimetres.
//! Both the guide and its rendering sample the same three paths.
use super::*;
pub const MOUTH: f32 = 700.;
pub const ENTRY: f32 = 181.;
pub const SPLIT: f32 = 548.;
pub const SWITCH: f32 = 658.;
pub const EXIT: f32 = 818.;
pub const HEIGHT: f32 = 72.;
pub const PITCH: f32 = 37.;
pub const X: f32 = 24.;
pub const INNER: f32 = 145.;
pub const ARC: usize = 24;
pub const LIP: usize = 6;
pub const fn lane_x(lane: usize) -> f32 {
    X + lane as f32 * PITCH
}

pub fn path(lane: usize) -> &'static [Vector<f32>] {
    static TRACKS: std::sync::LazyLock<[Vec<Vector<f32>>; 3]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|i| {
            let x = lane_x(i);
            let radius = (INNER - x) * 0.5;
            let mut pts = Vec::new();
            for n in 0..=LIP {
                let t = n as f32 / LIP as f32;
                pts.push(vector![
                    INNER + (ENTRY - INNER) * (1. - t).powi(2),
                    HEIGHT * t,
                    MOUTH + (SPLIT - MOUTH) * t
                ]);
            }
            for n in 1..=ARC {
                let a = std::f32::consts::PI * n as f32 / ARC as f32;
                pts.push(vector![
                    INNER - radius * (1. - a.cos()),
                    HEIGHT,
                    SPLIT - radius * a.sin()
                ]);
            }
            pts.push(vector![x, HEIGHT - 10., SWITCH]);
            pts.push(vector![x, HEIGHT - 13., 690.]);
            pts.push(vector![70. + (x - 70.) * 0.48, 46., 734.]);
            pts.push(vector![70., 28., 774.]);
            pts.push(vector![72., 6., EXIT]);
            pts
        })
    });
    &TRACKS[lane]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    lane: usize,
    segment: usize,
    distance: f32,
    speed: f32,
    offset: f32,
}
impl Ride {
    pub fn enter(p: Vector<f32>, v: Vector<f32>) -> Option<Self> {
        let offset = p.x - ENTRY;
        let speed = -v.z * 0.91 - v.x * 0.41;
        if offset.abs() > 16.
            || p.y > RADIUS + 4.
            || speed < 1320.
            || v.z >= 0.
            || !(0.21..0.72).contains(&(v.x / v.z))
        {
            return None;
        }
        // The outer edge takes the longest bend. A more oblique
        // approach carries the ball farther across the fan.
        let aim = offset + 35. * (0.42 - v.x / v.z);
        let lane = if aim < -5. {
            0
        } else if aim > 5. {
            2
        } else {
            1
        };
        Some(Self {
            lane,
            segment: 0,
            distance: 0.,
            speed: speed.min(1720.),
            offset,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        let path = path(self.lane);
        let d = path[self.segment + 1] - path[self.segment];
        let tangent = d.normalize();
        let accel = 1030. * tangent.z - 9740. * tangent.y;
        self.speed = (self.speed + accel * DT).max(250.);
        if self.segment >= LIP {
            // A brake on the crown gives time to move the lit lane.
            self.speed = self
                .speed
                .min(if self.segment < LIP + ARC { 340. } else { 610. });
        }
        self.distance += self.speed * DT;
        if self.distance >= d.norm() {
            self.distance -= d.norm();
            self.segment += 1;
            if self.segment == LIP + ARC + 1 {
                if self.lane == r.deck_light {
                    r.award(25000, AudioCue::PowerUp, "SWITCHBACK +25K");
                    r.burst = 144;
                } else {
                    r.award(2500, AudioCue::Switch, "SWITCHBACK +2500");
                }
                r.deck_light = (self.lane + 1) % 3;
            }
            if self.segment == path.len() - 1 {
                body.set_translation(path[self.segment] + Vector::y() * RADIUS, true);
                body.set_enabled(true);
                body.set_linvel(tangent * self.speed, true);
                body.set_angvel(Vector::zeros(), true);
                return true;
            }
        }
        let a = path[self.segment];
        let mut p = a + (path[self.segment + 1] - a).normalize() * self.distance;
        p.x += self.offset * (1. - p.y / HEIGHT).max(0.) * if self.segment < LIP { 1. } else { 0. };
        body.set_translation(p + Vector::y() * RADIUS, true);
        false
    }
}
