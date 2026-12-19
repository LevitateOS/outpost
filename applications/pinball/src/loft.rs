//! Elevated target game. Shared coordinates in millimetres, z downhill.
use super::*;
use rapier3d::na::Vector2;
type V = Vector2<f32>;
pub const MOUTH: f32 = 700.;
pub const HALF_MOUTH: f32 = 44.;
pub const POP_RADIUS: f32 = 10.;
pub const POPS: [(f32, f32); 2] = [(15., 575.), (103., 625.)];
pub const X: f32 = 170.;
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
// Both the guide and its two rails follow this cubic curve.
pub fn track(out: bool, t: f32) -> Vector<f32> {
    let [a, b, c, d] = if out {
        [
            vector![95., bed(DRAIN), DRAIN],
            vector![95., 35., 751.],
            vector![76., 10., 772.],
            vector![76., 2., 790.],
        ]
    } else {
        [
            vector![X, 0., MOUTH],
            vector![X, 8., 629.],
            vector![169., bed(578.), 578.],
            vector![101., bed(578.), 578.],
        ]
    };
    let u = 1. - t;
    a * u.powi(3) + b * (3. * u * u * t) + c * (3. * u * t * t) + d * t.powi(3)
}
pub fn flare(t: f32) -> f32 {
    (1. - t / 0.28).max(0.).powi(2)
}
pub const TARGETS: [f32; 3] = [23., 59., 95.];

pub struct State {
    pub charge: u8,
    pub remaining: u32,
    pub angle: f32,
    rising: bool,
    pub pops: [u32; 2],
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
            pops: [0; 2],
        }
    }
}
impl State {
    pub fn tick(&mut self, left: bool) {
        self.remaining = self.remaining.saturating_sub(1);
        for f in self.flash.iter_mut().chain(&mut self.pops) {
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
        progress: f32,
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
        (offset.abs() <= HALF_MOUTH - RADIUS
            && p.y <= RADIUS + 4.
            && speed >= 1320.
            && v.z < 0.
            && (0.18..0.84).contains(&(v.x / v.z)))
        .then_some(Self::Guide {
            out: false,
            progress: 0.,
            speed: speed.min(1720.),
            offset,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        match self {
            Self::Guide {
                out,
                progress,
                speed,
                offset,
            } => {
                let d = (track(*out, *progress + 0.001) - track(*out, *progress)) * 1000.;
                let t = d.normalize();
                *speed = (*speed + (1030. * t.z - 9740. * t.y) * DT)
                    .clamp(320., if *out { 600. } else { 1720. });
                *progress = (*progress + *speed * DT / d.norm()).min(1.);
                let mut pos = track(*out, *progress);
                pos.x += *offset
                    * if *out {
                        (1. - *progress).powi(2)
                    } else {
                        flare(*progress)
                    };
                body.set_translation(pos + Vector::y() * RADIUS, true);
                if *progress >= 1. {
                    if *out {
                        body.set_enabled(true);
                        body.set_linvel(t * *speed, true);
                        body.set_angvel(Vector::zeros(), true);
                        return true;
                    }
                    // The curved end of the guide feeds across the bat.
                    *self = Self::Play {
                        p: V::new(pos.x, pos.z),
                        v: V::new(-260. + *offset * 1.5, 65.),
                        cool: 0,
                    };
                    r.award(1500, AudioCue::Servo, "LOFT");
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
                for (i, (x, z)) in POPS.into_iter().enumerate() {
                    let center = V::new(x, z);
                    let delta = *p - center;
                    if delta.norm_squared() < (RADIUS + POP_RADIUS).powi(2) {
                        let n = delta.try_normalize(0.001).unwrap_or(V::y());
                        *p = center + n * (RADIUS + POP_RADIUS);
                        let speed = v.dot(&n);
                        if speed < 0. {
                            let kick = if r.loft.pops[i] == 0 {
                                r.loft.pops[i] = 42;
                                r.award(500, AudioCue::Bumper, "");
                                400.
                            } else {
                                0.
                            };
                            *v += n * ((-speed * 0.78).max(kick) - speed);
                        }
                    }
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
                        progress: 0.,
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
