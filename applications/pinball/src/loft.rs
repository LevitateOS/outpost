//! Elevated target game. Shared coordinates in millimetres, z downhill.
use super::*;
use rapier3d::na::Vector2;
type V = Vector2<f32>;
pub const MOUTH: f32 = 700.;
pub const HALF_MOUTH: f32 = 44.;
// Center positions and physical radii in deck coordinates.
pub const POPS: [(f32, f32, f32); 3] = [(17., 630., 12.), (59., 575., 17.), (101., 630., 12.)];
pub const HOLE: (f32, f32) = (93., 711.);
pub const HOLE_RADIUS: f32 = 16.;
pub const FALL_TICKS: u32 = 24;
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
pub fn track(t: f32) -> Vector<f32> {
    let [a, b, c, d] = [
        vector![X, 0., MOUTH],
        vector![X, 8., 629.],
        vector![169., bed(578.), 578.],
        vector![101., bed(578.), 578.],
    ];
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
    pub pops: [u32; POPS.len()],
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
            pops: [0; POPS.len()],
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
        progress: f32,
        speed: f32,
        offset: f32,
    },
    Fall {
        tick: u32,
        start: V,
    },
    Play {
        p: V,
        v: V,
        cool: u32,
        rebounds: u32,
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
            progress: 0.,
            speed: speed.min(1720.),
            offset,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        match self {
            Self::Guide {
                progress,
                speed,
                offset,
            } => {
                let d = (track(*progress + 0.001) - track(*progress)) * 1000.;
                let t = d.normalize();
                *speed = (*speed + (1030. * t.z - 9740. * t.y) * DT).clamp(320., 1720.);
                *progress = (*progress + *speed * DT / d.norm()).min(1.);
                let mut pos = track(*progress);
                pos.x += *offset * flare(*progress);
                body.set_translation(pos + Vector::y() * RADIUS, true);
                if *progress >= 1. {
                    // The curved end of the guide feeds across the bat.
                    *self = Self::Play {
                        p: V::new(pos.x, pos.z),
                        v: V::new(-260. + *offset * 1.5, 240.),
                        cool: 0,
                        rebounds: 0,
                    };
                    r.award(1500, AudioCue::Servo, "LOFT");
                }
            }
            Self::Fall { tick, start } => {
                *tick += 1;
                let t = *tick as f32 / FALL_TICKS as f32;
                let p = start.lerp(&V::new(HOLE.0, HOLE.1), (t * 3.).min(1.));
                let h = bed(p.y) * (1. - t * t);
                body.set_translation(vector![p.x, h + RADIUS, p.y], true);
                if *tick >= FALL_TICKS {
                    // The concealed outlet clears the front skirt and feeds the inlane.
                    body.set_translation(vector![HOLE.0, RADIUS, DRAIN + 26.], true);
                    body.set_linvel(vector![-72., 0., 410.], true);
                    body.set_angvel(Vector::zeros(), true);
                    body.set_enabled(true);
                    r.sounds.push((AudioCue::Switch, -0.8));
                    return true;
                }
            }
            Self::Play {
                p,
                v,
                cool,
                rebounds,
            } => {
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
                for (i, (x, z, radius)) in POPS.into_iter().enumerate() {
                    let center = V::new(x, z);
                    let delta = *p - center;
                    if delta.norm_squared() < (RADIUS + radius).powi(2) {
                        let n = delta.try_normalize(0.001).unwrap_or(V::y());
                        *p = center + n * (RADIUS + radius);
                        let speed = v.dot(&n);
                        if speed < 0. {
                            let kick = if r.loft.pops[i] == 0 {
                                r.loft.pops[i] = 42;
                                r.award(500, AudioCue::Bumper, "");
                                // Reduce repeated kicks until the next bat stroke to break orbits.
                                *rebounds += 1;
                                if *rebounds <= 4 { 350. } else { 135. }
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
                // The recessed trough runs below the blade once a miss passes behind it.
                let in_trough = p.y >= DRAIN - RADIUS && delta.y > 0.;
                if !in_trough && delta.norm() < radius {
                    let n = delta.try_normalize(0.001).unwrap_or(-V::y());
                    *p = nearest + n * radius;
                    if r.loft.rising && *cool == 0 && n.y < 0. {
                        // Earlier contact drives left, later contact crosses right.
                        let angle = reach * 0.9 - 0.46;
                        *v = V::new(angle.sin(), -angle.cos()) * 900.;
                        *cool = 30;
                        *rebounds = 0;
                    } else if v.dot(&n) < 0. {
                        *v -= n * (1.13 * v.dot(&n));
                        if r.loft.angle < 0. && p.x < LEFT + RADIUS + 2. {
                            *v *= 0.72;
                        }
                    }
                }
                // A shallow cross-slope behind the bat feeds misses into the cup.
                if p.y >= DRAIN - RADIUS {
                    p.y = DRAIN - RADIUS;
                    v.y = 0.;
                    v.x = v.x.max(110.);
                }
                body.set_translation(vector![p.x, bed(p.y) + RADIUS, p.y], true);
                if (*p - V::new(HOLE.0, HOLE.1)).norm_squared() <= HOLE_RADIUS.powi(2) {
                    *self = Self::Fall { tick: 0, start: *p };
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

#[test]
fn misses_fall_through_the_cup_and_clear_the_skirt() {
    let mut body = RigidBodyBuilder::dynamic().build();
    for offset in -32..=32 {
        for flip in [0, 65, 92, 118, 156, 212] {
            let mut r = Rules::default();
            let mut ride = Ride::enter(
                vector![X + offset as f32, RADIUS, MOUTH],
                vector![-750., 0., -1450.],
            )
            .unwrap();
            let mut falling = 0;
            for tick in 0..1500 {
                r.loft.tick(flip != 0 && (flip..flip + 24).contains(&tick));
                if let Ride::Fall { start, .. } = ride {
                    assert!((start - V::new(HOLE.0, HOLE.1)).norm() <= HOLE_RADIUS);
                    falling += 1;
                }
                if ride.advance(&mut body, &mut r) {
                    assert_eq!(falling, FALL_TICKS);
                    assert!(body.translation().z > DRAIN + RADIUS && body.linvel().z > 0.);
                    break;
                }
                assert!(tick < 1499, "offset {offset}, flip {flip}, {ride:?}");
            }
        }
    }
}
