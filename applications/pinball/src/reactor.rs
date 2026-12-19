//! The ramp and return rails constrain travel. Inside the bowl the ball
//! rolls freely on a tilted plane, with a flush impeller and three pops.
use super::*;
use rapier3d::na::Vector2;
type V = Vector2<f32>;
pub const CENTER: V = V::new(93., 554.);
pub const BOWL: f32 = 90.;
pub const SKIRT: f32 = 17.;
pub const HUB: f32 = 24.;
pub const POPS: [(f32, f32); 3] = [(93., 489.), (34., 574.), (152., 574.)];
pub const ENTRY: f32 = 181.;
pub const MOUTH: f32 = 700.;
// The outer lip rises through the bend, then levels at the bowl.
pub const BANK_HEIGHT: [f32; 4] = [0., 6., 10., 0.];
pub const BONUS: u32 = 15 * 240;
pub const fn bed(z: f32) -> f32 {
    72. - (z - 554.) * 0.095
}
pub const RAMP: [Vector<f32>; 4] = [
    vector![ENTRY, 0., MOUTH],
    vector![171., 12., 665.],
    vector![152., 42., 634.],
    vector![129., bed(615.), 615.],
];
pub const LOWER: [Vector<f32>; 4] = [
    vector![93., bed(628.), 628.],
    vector![88., 53., 682.],
    vector![68., 32., 747.],
    vector![72., 6., 818.],
];
pub const UPPER: [Vector<f32>; 4] = [
    vector![93., 72., 554.],
    vector![144., bed(484.), 484.],
    vector![154., 48., 428.],
    vector![154., 26., 370.],
];

#[derive(Default)]
pub struct State {
    pub charge: u8,
    pub flash: [u32; 3],
    pub remaining: u32,
    pub angle: f32,
    pub spin: f32,
    pub gate: u32,
}
impl State {
    pub fn tick(&mut self) {
        for f in &mut self.flash {
            *f = f.saturating_sub(1);
        }
        self.remaining = self.remaining.saturating_sub(1);
        self.gate = self.gate.saturating_sub(1);
        self.angle = (self.angle + self.spin * DT) % std::f32::consts::TAU;
        self.spin *= 0.994;
    }
}
impl Rules {
    fn strike(&mut self, j: usize) {
        self.award(750, AudioCue::PowerBumper, "");
        self.sounds.last_mut().unwrap().1 = -0.7;
        let s = &mut self.reactor;
        s.flash[j] = 42;
        if s.remaining == 0 {
            s.charge |= 1 << j;
            if s.charge == 7 {
                s.charge = 0;
                s.remaining = BONUS;
                self.burst = 144;
                self.award(0, AudioCue::PowerUp, "REACTOR 2X");
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    Ramp,
    Lower,
    Upper,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ride {
    Guide {
        path: Route,
        segment: usize,
        distance: f32,
        speed: f32,
        offset: f32,
        start: Vector<f32>,
    },
    Bowl {
        p: V,
        v: V,
        cool: [u16; 3],
        inside: bool,
        hits: u32,
    },
}
impl Ride {
    fn guide(path: Route, speed: f32, offset: f32, start: Vector<f32>) -> Self {
        Self::Guide {
            path,
            segment: 0,
            distance: 0.,
            speed,
            offset,
            start,
        }
    }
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
        Some(Self::guide(Route::Ramp, speed.min(1720.), offset, RAMP[0]))
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules, right: bool) -> bool {
        match self {
            Self::Guide {
                path,
                segment,
                distance,
                speed,
                offset,
                start,
            } => {
                let mut points = match path {
                    Route::Ramp => RAMP,
                    Route::Upper => UPPER,
                    Route::Lower => LOWER,
                };
                points[0] = *start;
                let d = points[*segment + 1] - points[*segment];
                let t = d.normalize();
                *speed = (*speed + (1030. * t.z - 9740. * t.y) * DT)
                    .clamp(300., if *path == Route::Lower { 610. } else { 1720. });
                *distance += *speed * DT;
                let mut pos = points[*segment] + t * distance.min(d.norm());
                let lateral =
                    *offset * (1. - (*segment as f32 + *distance / d.norm()) / 3.).max(0.);
                pos.x += lateral;
                if *path == Route::Ramp {
                    let rise = BANK_HEIGHT[*segment]
                        + (BANK_HEIGHT[*segment + 1] - BANK_HEIGHT[*segment])
                            * (*distance / d.norm()).min(1.);
                    pos.y += rise * (lateral / 37. + 0.5);
                }
                body.set_translation(pos + Vector::y() * RADIUS, true);
                if *distance >= d.norm() {
                    *segment += 1;
                    *distance -= d.norm();
                    if *segment == 3 {
                        if *path == Route::Ramp {
                            *self = Self::Bowl {
                                p: V::new(pos.x, pos.z),
                                v: V::new(-380. + *offset * 22., -*speed * 0.58),
                                cool: [0; 3],
                                inside: false,
                                hits: 0,
                            };
                            r.award(1500, AudioCue::Switch, "REACTOR");
                        } else {
                            body.set_enabled(true);
                            body.set_linvel(
                                if *path == Route::Upper {
                                    vector![165., -165., -1390.]
                                } else {
                                    t * *speed
                                },
                                true,
                            );
                            body.set_angvel(Vector::zeros(), true);
                            return true;
                        }
                    }
                }
            }
            Self::Bowl {
                p,
                v,
                cool,
                inside,
                hits,
            } => {
                v.y += 1955. * DT;
                *p += *v * DT;
                let delta = *p - CENTER;
                let radius = delta.norm();
                if radius > BOWL - RADIUS {
                    let n = delta / radius;
                    *p = CENTER + n * (BOWL - RADIUS);
                    *v -= n * (1.64 * v.dot(&n).max(0.));
                }
                for (j, (x, z)) in POPS.into_iter().enumerate() {
                    cool[j] = cool[j].saturating_sub(1);
                    let center = V::new(x, z);
                    let d = *p - center;
                    if d.norm() >= RADIUS + SKIRT {
                        continue;
                    }
                    let n = d.normalize();
                    *p = center + n * (RADIUS + SKIRT);
                    let incoming = v.dot(&n);
                    if incoming >= 0. {
                        continue;
                    }
                    if cool[j] == 0 {
                        *v += n * (640. - incoming);
                        *v += V::new(-n.y, n.x) * [110., -175., 175.][j];
                        cool[j] = 120;
                        *hits += 1;
                        r.strike(j);
                    } else {
                        *v -= n * (1.43 * incoming);
                    }
                }
                let delta = *p - CENTER;
                body.set_translation(vector![p.x, bed(p.y) + RADIUS, p.y], true);
                let over = delta.norm() < HUB;
                if over && !*inside {
                    r.reactor.spin = (r.reactor.spin + 16.).min(38.);
                    r.award(500, AudioCue::Ratchet, "");
                    if right && *hits > 0 {
                        r.reactor.gate = 100;
                        r.award(2500, AudioCue::Kicker, "UPPER FEED");
                        *self = Self::guide(Route::Upper, 1340., 0., vector![p.x, bed(p.y), p.y]);
                        return false;
                    }
                    *v += V::new(-delta.y, delta.x) * 6.;
                }
                *inside = over;
                if delta.y >= 74. && delta.x.abs() < 23. {
                    *self = Self::guide(Route::Lower, 500., 0., vector![p.x, bed(p.y), p.y]);
                }
            }
        }
        false
    }
}

#[test]
fn reactor_clearance() {
    let mut g = Rig::default();
    let body = &mut g.bodies[g.balls[0].id];
    let mut stalls = 0;
    let mut upper = 0;
    let mut charged = 0;
    let mut longest = 0;
    for right in [false, true] {
        for offset in -16..=16 {
            for speed in (1320..=1720).step_by(20) {
                let mut r = Rules::default();
                let mut ride = Ride::guide(Route::Ramp, speed as f32, offset as f32, RAMP[0]);
                for tick in 0..1920 {
                    r.tick();
                    if ride.advance(body, &mut r, right) {
                        longest = longest.max(tick);
                        if body.translation().z < 400. {
                            upper += 1;
                        }
                        if r.reactor.remaining > 0 {
                            charged += 1;
                        }
                        break;
                    }
                    if tick == 1919 {
                        stalls += 1;
                        if stalls < 3 {
                            println!("{ride:?}");
                        }
                    }
                }
            }
        }
    }
    println!("stalls {stalls} upper {upper} charged {charged} longest {longest}");
    assert_eq!(stalls, 0);
    assert!(upper > 0 && charged > 0);
}

#[test]
fn reactor_multiplier() {
    let mut r = Rules::default();
    for j in [0, 0, 2] {
        r.strike(j);
    }
    assert_eq!((r.reactor.charge, r.reactor.remaining), (5, 0));
    r.strike(1);
    assert_eq!(r.score, 3000);
    assert_eq!(r.reactor.remaining, BONUS);
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 5000);
    for _ in 0..BONUS {
        r.tick();
    }
    r.award(1000, AudioCue::Switch, "");
    assert_eq!(r.score, 6000);
    assert_eq!(r.reactor.charge, 0);
}
