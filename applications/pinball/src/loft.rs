//! Elevated target game. Shared coordinates in millimetres, z downhill.
use super::*;
use rapier3d::na::Vector2;
type V = Vector2<f32>;
pub const MOUTH: f32 = 700.;
pub const X: f32 = 181.;
pub const LEFT: f32 = 5.;
pub const RIGHT: f32 = 113.;
pub const BACK: f32 = 529.;
pub const DRAIN: f32 = 731.;
pub const PIVOT: (f32, f32) = (17., 688.);
pub const LENGTH: f32 = 58.;
pub const REST_ANGLE: f32 = 0.49;
pub const BONUS: u32 = 15 * 240;
pub const fn bed(z: f32) -> f32 {
    64. - 0.105 * (z - BACK)
}
pub const RAMP: [Vector<f32>; 4] = [
    vector![X, 0., MOUTH],
    vector![166., 12., 649.],
    vector![145., 36., 599.],
    vector![101., bed(578.), 578.],
];
pub const RETURN_LANE: [Vector<f32>; 4] = [
    vector![95., bed(DRAIN), DRAIN],
    vector![92., 32., 755.],
    vector![74., 16., 790.],
    vector![74., 3., 818.],
];
pub const TARGETS: [f32; 3] = [23., 59., 95.];

pub struct State {
    pub charge: u8,
    pub remaining: u32,
    pub angle: f32,
    rising: bool,
    pub flash: [u32; 3],
}
impl Default for State {
    fn default() -> Self {
        Self {
            charge: 0,
            remaining: 0,
            angle: REST_ANGLE,
            rising: false,
            flash: [0; 3],
        }
    }
}
impl State {
    pub fn tick(&mut self, left: bool) {
        self.remaining = self.remaining.saturating_sub(1);
        for f in &mut self.flash {
            *f = f.saturating_sub(1);
        }
        let last = self.angle;
        self.angle = if left {
            (last - 0.084).max(-0.55)
        } else {
            (last + 0.052).min(REST_ANGLE)
        };
        self.rising = self.angle < last;
    }
    pub fn tip(&self) -> (f32, f32) {
        (
            PIVOT.0 + LENGTH * self.angle.cos(),
            PIVOT.1 + LENGTH * self.angle.sin(),
        )
    }
}
impl Rules {
    pub(super) fn strike(&mut self, j: usize) {
        let fresh = self.loft.charge & (1 << j) == 0;
        self.award(if fresh { 3000 } else { 750 }, AudioCue::Switch, "");
        self.sounds.last_mut().unwrap().1 = -0.8;
        let s = &mut self.loft;
        s.flash[j] = 42;
        s.charge |= 1 << j;
        if s.charge == 7 {
            s.charge = 0;
            s.remaining = BONUS;
            self.burst = 144;
            self.award(0, AudioCue::PowerUp, "LOFT 2X");
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ride {
    Guide {
        out: bool,
        segment: usize,
        distance: f32,
        speed: f32,
        offset: f32,
    },
    Play {
        p: V,
        v: V,
        cool: u32,
    },
}
impl Ride {
    pub fn enter(p: Vector<f32>, v: Vector<f32>) -> Option<Self> {
        let offset = p.x - X;
        let speed = -v.z * 0.91 - v.x * 0.41;
        (offset.abs() <= 16.
            && p.y <= RADIUS + 4.
            && speed >= 1320.
            && v.z < 0.
            && (0.21..0.72).contains(&(v.x / v.z)))
        .then_some(Self::Guide {
            out: false,
            segment: 0,
            distance: 0.,
            speed: speed.min(1720.),
            offset,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        match self {
            Self::Guide {
                out,
                segment,
                distance,
                speed,
                offset,
            } => {
                let path = if *out { RETURN_LANE } else { RAMP };
                let d = path[*segment + 1] - path[*segment];
                let t = d.normalize();
                *speed = (*speed + (1030. * t.z - 9740. * t.y) * DT)
                    .clamp(320., if *out { 600. } else { 1720. });
                *distance += *speed * DT;
                let mut pos = path[*segment] + t * distance.min(d.norm());
                pos.x += *offset * (1. - (*segment as f32 + *distance / d.norm()) / 3.).max(0.);
                body.set_translation(pos + Vector::y() * RADIUS, true);
                if *distance >= d.norm() {
                    *segment += 1;
                    *distance -= d.norm();
                    if *segment == 3 {
                        if *out {
                            body.set_enabled(true);
                            body.set_linvel(t * *speed, true);
                            body.set_angvel(Vector::zeros(), true);
                            return true;
                        }
                        // The curved end of the guide feeds across the bat.
                        *self = Self::Play {
                            p: V::new(pos.x, pos.z),
                            v: V::new(-260. + *offset * 3., 65.),
                            cool: 0,
                        };
                        r.award(1500, AudioCue::Servo, "LOFT");
                    }
                }
            }
            Self::Play { p, v, cool } => {
                *cool = cool.saturating_sub(1);
                v.y += 1470. * DT;
                *p += *v * DT;
                if p.x < LEFT + RADIUS {
                    p.x = LEFT + RADIUS;
                    v.x = v.x.abs() * 0.72;
                }
                if p.x > RIGHT - RADIUS {
                    p.x = RIGHT - RADIUS;
                    v.x = -v.x.abs() * 0.72;
                }
                if p.y < BACK + RADIUS {
                    p.y = BACK + RADIUS;
                    v.y = v.y.abs() * 0.45;
                    let j = (((p.x - LEFT) / 36.) as usize).min(2);
                    r.strike(j);
                }
                let base = V::new(PIVOT.0, PIVOT.1);
                let tip = r.loft.tip();
                let axis = V::new(tip.0, tip.1) - base;
                let reach = (((*p - base).dot(&axis)) / axis.norm_squared()).clamp(0., 1.);
                let nearest = base + axis * reach;
                let delta = *p - nearest;
                let radius = RADIUS + 6.;
                if delta.norm() < radius {
                    let n = delta.try_normalize(0.001).unwrap_or(-V::y());
                    *p = nearest + n * radius;
                    if r.loft.rising && *cool == 0 && n.y < 0. {
                        // Earlier contact drives left, later contact crosses right.
                        let angle = reach * 0.40 - 0.105;
                        *v = V::new(angle.sin(), -angle.cos()) * 900.;
                        *cool = 30;
                    } else if v.dot(&n) < 0. {
                        *v -= n * (1.13 * v.dot(&n));
                        if r.loft.angle < 0. && p.x < LEFT + RADIUS + 2. {
                            *v *= 0.72;
                        }
                    }
                }
                body.set_translation(vector![p.x, bed(p.y) + RADIUS, p.y], true);
                if p.y >= DRAIN {
                    *self = Self::Guide {
                        out: true,
                        segment: 0,
                        distance: 0.,
                        speed: 430.,
                        offset: p.x - 95.,
                    };
                }
            }
        }
        false
    }
}

#[test]
fn loft_multiplier() {
    let mut r = Rules::default();
    for j in [0, 0, 2] {
        r.strike(j);
    }
    assert_eq!((r.loft.charge, r.loft.remaining), (5, 0));
    r.strike(1);
    assert_eq!(r.score, 9750);
    assert_eq!(r.loft.remaining, BONUS);
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 11750);
    for _ in 0..BONUS {
        r.loft.tick(false);
    }
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 12750);
    assert_eq!(r.loft.charge, 0);
}
