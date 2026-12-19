//! Switchback. Positions are track bed coordinates in millimetres.
//! Both the guide and its rendering sample the same three paths.
use super::*;
use rapier3d::na::Vector2;
const SLOPE: f32 = 0.16;
pub const MOUTH: f32 = 700.;
pub const ENTRY: f32 = 181.;
pub const SPLIT: f32 = 548.;
pub const SWITCH: f32 = 605.;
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
            pts.push(vector![72., bed(THROAT), THROAT]);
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
    rally: Option<Rally>,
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
            rally: None,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        let path = path(self.lane);
        if let Some(rally) = &mut self.rally {
            rally.step(r);
            let p = rally.p;
            if p.y < THROAT {
                body.set_translation(vector![p.x, bed(p.y) + RADIUS, p.y], true);
                return false;
            }
            self.offset = rally.p.x - 72.;
            self.speed = rally.v.y.clamp(300., 610.);
            self.segment += 1;
            self.distance = 0.;
            self.rally = None;
        }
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
                let x = lane_x(self.lane);
                self.rally = Some(Rally {
                    p: Vector2::new(x, SWITCH),
                    v: Vector2::new(self.offset * 6., self.speed),
                    cool: [0; 3],
                });
                body.set_translation(vector![x, bed(SWITCH) + RADIUS, SWITCH], true);
                return false;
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
        if self.segment < LIP {
            p.x += self.offset * (1. - p.y / HEIGHT).max(0.);
        } else if self.segment == path.len() - 2 {
            p.x += self.offset * (EXIT - p.z) / (EXIT - THROAT);
        }
        body.set_translation(p + Vector::y() * RADIUS, true);
        false
    }
}

// After the lane switch the guide opens onto a sloping playfield.
// Wall points run clockwise in screen space, excluding the return throat.
pub const POPS: [(f32, f32); 3] = [(16., 652.), (110., 659.), (62., 710.)];
pub const SKIRT: f32 = 16.;
pub const THROAT: f32 = 782.;
pub const WALLS: [(f32, f32); 6] = [
    (54., THROAT),
    (4., 743.),
    (4., SWITCH),
    (122., SWITCH),
    (122., 743.),
    (90., THROAT),
];
pub fn bed(z: f32) -> f32 {
    HEIGHT - 10. - (z - SWITCH) * SLOPE
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rally {
    p: Vector2<f32>,
    v: Vector2<f32>,
    cool: [u16; 3],
}

impl Rally {
    fn step(&mut self, rules: &mut Rules) {
        self.v.y += (1030. + 9740. * SLOPE) * DT;
        self.p += self.v * DT;
        for (i, edge) in WALLS.windows(2).enumerate() {
            // One-way lane flap admits shots and prevents repeat lane scoring.
            if i == 2 && self.v.y >= 0. {
                continue;
            }
            let [(x, z), (a, b)] = [edge[0], edge[1]];
            let start = Vector2::new(x, z);
            let d = Vector2::new(a - x, b - z);
            let closest = start + d * ((self.p - start).dot(&d) / d.norm_squared()).clamp(0., 1.);
            let delta = self.p - closest;
            if delta.norm() < RADIUS {
                let n = delta.normalize();
                self.p = closest + n * RADIUS;
                self.v -= n * (1.57 * self.v.dot(&n).min(0.));
            }
        }
        if self.p.y >= THROAT {
            self.p.x = self.p.x.clamp(WALLS[0].0 + RADIUS, WALLS[5].0 - RADIUS);
        }
        for (j, (x, z)) in POPS.into_iter().enumerate() {
            self.cool[j] = self.cool[j].saturating_sub(1);
            let center = Vector2::new(x, z);
            let delta = self.p - center;
            if delta.norm() >= RADIUS + SKIRT {
                continue;
            }
            let n = delta.normalize();
            self.p = center + n * (RADIUS + SKIRT);
            let incoming = self.v.dot(&n);
            if incoming >= 0. {
                continue;
            }
            if self.cool[j] == 0 {
                self.v += n * (540. - incoming);
                // Tangential deflection keeps a square hit off the same line.
                self.v += Vector2::new(-n.y, n.x) * [200., -200., 125.][j];
                self.cool[j] = 132;
                rules.deck_flash[j] = 42;
                rules.award(750, AudioCue::PowerBumper, "");
                rules.sounds.last_mut().unwrap().1 = -0.7;
            } else {
                self.v -= n * (1.42 * incoming);
            }
        }
    }
}

#[test]
fn deck_rally_clearance() {
    let mut hits = [0; 3];
    let mut stalls = 0;
    let mut longest = 0;
    for lane in 0..3 {
        for offset in -16..=16 {
            for speed in [400., 500., 610.] {
                let mut r = Rules::default();
                let mut rally = Rally {
                    p: Vector2::new(lane_x(lane), SWITCH),
                    v: Vector2::new(offset as f32 * 6., speed),
                    cool: [0; 3],
                };
                for tick in 0..1440 {
                    rally.step(&mut r);
                    assert!((15.9..110.1).contains(&rally.p.x), "{rally:?}");
                    for (j, f) in r.deck_flash.iter_mut().enumerate() {
                        if *f > 0 {
                            hits[j] += 1;
                            *f = 0;
                        }
                    }
                    if rally.p.y >= THROAT {
                        assert!((65.9..78.1).contains(&rally.p.x));
                        longest = longest.max(tick);
                        break;
                    }
                    if tick == 1439 {
                        stalls += 1;
                        if stalls < 3 {
                            println!("{rally:?}");
                        }
                    }
                }
            }
        }
    }
    println!("hits {hits:?} stalls {stalls} longest {longest}");
    assert_eq!(stalls, 0);
    assert!(hits.iter().all(|&h| h > 0));
}
