//! Side target game. Shared coordinates in millimetres, z downhill.
use super::*;
use rapier3d::na::Vector2;
type V = Vector2<f32>;
// Center positions and physical radii on the main floor.
pub const POPS: [(f32, f32, f32); 3] = [(17., 636., 12.), (46., 501., 17.), (101., 636., 12.)];
pub const FEED: [(f32, f32); 2] = [(RIGHT, 647.), (84., 676.)];
pub const EXIT_X: f32 = 89.;
pub const OPEN_END: f32 = 625.;
pub const LEFT: f32 = 5.;
pub const RIGHT: f32 = 106.;
pub const BACK: f32 = bank_z(RIGHT);
pub const HEEL: [(f32, f32); 4] = [(0., 650.), (3., 666.), (12., 705.), PIVOT];
pub const DRAIN: f32 = 770.;
pub const PIVOT: (f32, f32) = (17., 726.);
pub const LENGTH: f32 = 58.;
pub const REST_ANGLE: f32 = 0.17;
pub const BONUS: u32 = 15 * 240;
pub const TARGETS: [(f32, f32); 3] = [(21., bank_z(21.)), (55., bank_z(55.)), (89., bank_z(89.))];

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
            (last - 0.084).max(-0.43)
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
pub struct Ride {
    p: V,
    v: V,
    pub(super) cool: u32,
    rebounds: u32,
}
impl Ride {
    pub fn crossing(previous_z: f32, p: Vector<f32>, v: Vector<f32>) -> Option<Self> {
        let reverse =
            previous_z >= DRAIN && p.z < DRAIN && (76.0..106.0).contains(&p.x) && v.z < 0.;
        let inside = p.x <= RIGHT && (BACK + RADIUS..OPEN_END).contains(&p.z) && v.x < 0.;
        if !reverse && !inside {
            return None;
        }
        // Preserve the incoming direction off the bank. Limit speed at the small rubbers.
        Some(Self {
            p: V::new(p.x, p.z),
            v: V::new(v.x, v.z).cap_magnitude(if reverse { 430. } else { 230. }),
            cool: 0,
            rebounds: 0,
        })
    }
    pub fn advance(&mut self, body: &mut RigidBody, r: &mut Rules) -> bool {
        let Self {
            p,
            v,
            cool,
            rebounds,
        } = self;
        *cool = cool.saturating_sub(1);
        v.y += 1470. * DT;
        *p += *v * DT;
        if p.x < LEFT + RADIUS {
            p.x = LEFT + RADIUS;
            v.x = v.x.abs() * 0.72;
        }
        if p.y < OPEN_END - RADIUS && p.y > BACK + RADIUS && p.x > RIGHT && v.x > 0. {
            body.set_translation(vector![p.x, floor(p.x, p.y) + RADIUS, p.y], true);
            body.set_linvel(vector![v.x, 0., v.y], true);
            body.set_enabled(true);
            return true;
        }
        if p.y >= OPEN_END - RADIUS && p.x > 113. - RADIUS {
            p.x = 113. - RADIUS;
            v.x = -v.x.abs() * 0.72;
        }
        // Nearest point on the bank determines both restitution and which lamp is struck.
        if p.y < bank_z(p.x) + 24. {
            for edge in BANK_WALL.windows(2) {
                let a = V::new(edge[0].0, edge[0].1);
                let d = V::new(edge[1].0, edge[1].1) - a;
                let contact = a + d * (((*p - a).dot(&d) / d.norm_squared()).clamp(0., 1.));
                let delta = *p - contact;
                if delta.norm_squared() < (RADIUS + 3.).powi(2) {
                    let n = delta.try_normalize(0.001).unwrap_or(V::y());
                    *p = contact + n * (RADIUS + 3.);
                    if v.dot(&n) < 0. {
                        *v -= n * (1.45 * v.dot(&n));
                        let j = if contact.x < 39. {
                            0
                        } else if contact.x < 72. {
                            1
                        } else {
                            2
                        };
                        if r.loft.flash[j] == 0 {
                            r.strike(j);
                        }
                    }
                }
            }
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
        // The rubber guide directs descending balls onto the heel and middle of the bat.
        let [a, b] = FEED.map(|(x, z)| V::new(x, z));
        let d = b - a;
        let delta = *p - (a + d * (((*p - a).dot(&d) / d.norm_squared()).clamp(0., 1.)));
        if delta.norm_squared() < (RADIUS + 3.).powi(2) {
            let n = delta.try_normalize(0.001).unwrap_or(-V::x());
            *p += n * (RADIUS + 3. - delta.norm());
            *v -= n * (1.18 * v.dot(&n).min(0.));
        }
        if p.y > 660. && p.y < 720. {
            let edge = LEFT + RADIUS + 0.23 * (p.y - 660.);
            if p.x < edge {
                p.x = edge;
                v.x = v.x.abs() * 0.5 + v.y.max(0.) * 0.18;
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
                // A heel strike cuts left, a tip strike travels almost straight up.
                let angle = reach * 0.6 - 0.7;
                *v = V::new(angle.sin(), -angle.cos()) * 1100.;
                *cool = 30;
                *rebounds = 0;
            } else if v.dot(&n) < 0. {
                *v -= n * (1.06 * v.dot(&n));
                if r.loft.angle == REST_ANGLE && n.y < -0.7 {
                    // Dead rubber absorbs the impact but preserves the roll.
                    v.x = v.x.clamp(-90., 100.);
                }
                if r.loft.angle < 0. && p.x < LEFT + RADIUS + 2. {
                    *v *= 0.72;
                }
            }
        }

        body.set_translation(vector![p.x, floor(p.x, p.y) + RADIUS, p.y], true);
        if p.y >= DRAIN {
            body.set_linvel(
                vector![(EXIT_X - p.x) * 4. - 60., 0., v.y.clamp(240., 480.)],
                true,
            );
            body.set_angvel(Vector::zeros(), true);
            body.set_enabled(true);
            return true;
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
