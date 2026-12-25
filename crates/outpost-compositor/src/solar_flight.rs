//! A single dated, continuous flight plan. Geometry, speed and attitude share
//! the same clock; there is no stop/turn/restart state at an encounter boundary.
use super::{
    Camera, PI, SolarBody, TAU, V, moon_parent, smooth, solar_bodies_at, viewing_distance,
};
use std::cell::RefCell;

pub(super) const BODIES: [usize; 20] = [
    9, 0, 1, 2, 8, 3, 4, 13, 10, 12, 14, 5, 15, 11, 18, 28, 19, 6, 7, 25,
];
const OPENING: f64 = 20.0;
#[cfg(test)]
const SOLAR_REVIEW_LEAD: f64 = 26.0;
const fn viewing(body: usize) -> f64 {
    if body == 9 {
        40.0
    } else if body < 8 {
        88.0
    } else {
        80.0
    }
}
// Include moving sublight clearance before the fast transfer. Nearby giant
// planet moons use shorter transfers so clearance does not become a long wait.
const fn transit(i: usize) -> f64 {
    if i + 1 == BODIES.len() {
        0.0
    } else if BODIES[i] == 9 {
        20.0
    } else if BODIES[i] == 5 || BODIES[i] == 4 {
        12.0
    } else if BODIES[i + 1] >= 8 {
        18.0
    } else {
        28.0
    }
}
const fn finale() -> f64 {
    let mut t = OPENING;
    let mut i = 0;
    while i < BODIES.len() {
        t += viewing(BODIES[i]) + transit(i);
        i += 1;
    }
    t
}
pub(super) const FINALE: f64 = finale();
pub(super) const DURATION: f64 = FINALE + 80.0;
fn start(index: usize) -> f64 {
    OPENING
        + (0..index)
            .map(|i| viewing(BODIES[i]) + transit(i))
            .sum::<f64>()
}
#[cfg(test)]
pub(super) fn solar_departure_window() -> (f64, f64) {
    let end = OPENING + viewing(9);
    (end - SOLAR_REVIEW_LEAD - 2.0, end + 1.0)
}
#[cfg(test)]
pub(super) fn encounter_time(body: usize) -> f64 {
    let i = BODIES.iter().position(|b| *b == body).unwrap();
    start(i) + viewing(body) * 0.5
}
pub(super) fn destination(time: f64) -> Option<usize> {
    let t = time.rem_euclid(DURATION);
    if t < OPENING {
        return Some(9);
    }
    (0..BODIES.len() - 1)
        .find(|i| t >= start(*i) + viewing(BODIES[*i]) - 4.0 && t < start(*i + 1))
        .map(|i| BODIES[i + 1])
}
pub(super) fn system(time: f64) -> Option<usize> {
    let t = time.rem_euclid(DURATION);
    (0..BODIES.len())
        .find(|i| t >= start(*i) && t < start(*i) + viewing(BODIES[*i]))
        .map(|i| moon_parent(BODIES[i]).unwrap_or(BODIES[i]))
        .or_else(|| {
            (0..BODIES.len() - 1)
                .find(|i| {
                    moon_parent(BODIES[*i + 1]).is_some() && t >= start(*i) && t < start(*i + 1)
                })
                .map(|i| moon_parent(BODIES[i + 1]).unwrap())
        })
}

#[derive(Clone, Copy)]
struct Knot {
    t: f64,
    p: V,
    v: V,
    a: V,
}
struct Curve {
    knots: Vec<Knot>,
}
impl Curve {
    fn new(points: Vec<(f64, V)>, periodic: bool) -> Self {
        let mut knots: Vec<_> = points
            .into_iter()
            .map(|(t, p)| Knot {
                t,
                p,
                v: V::default(),
                a: V::default(),
            })
            .collect();
        for i in 1..knots.len() - 1 {
            let a = knots[i]
                .p
                .sub(knots[i - 1].p)
                .mul(1.0 / (knots[i].t - knots[i - 1].t));
            let b = knots[i + 1]
                .p
                .sub(knots[i].p)
                .mul(1.0 / (knots[i + 1].t - knots[i].t));
            // A bounded bisector prevents the distant cruise knot from pulling
            // a close encounter through the surface. Shared velocity and zero
            // acceleration at each knot give C2 joins without stationary resets.
            knots[i].v = a
                .unit()
                .add(b.unit())
                .unit()
                .mul(2.0 * a.length() * b.length() / (a.length() + b.length()).max(1e-20));
        }
        if periodic {
            let n = knots.len();
            let a = knots[n - 1]
                .p
                .sub(knots[n - 2].p)
                .mul(1.0 / (knots[n - 1].t - knots[n - 2].t));
            let b = knots[1]
                .p
                .sub(knots[0].p)
                .mul(1.0 / (knots[1].t - knots[0].t));
            let v = a
                .unit()
                .add(b.unit())
                .unit()
                .mul(2.0 * a.length() * b.length() / (a.length() + b.length()).max(1e-20));
            knots[0].v = v;
            knots[n - 1].v = v;
        }
        // Component-wise monotone slopes keep short approach segments from
        // overshooting after a fast bend, while sharing velocity at each join.
        for i in 0..knots.len() - 1 {
            let delta = knots[i + 1].p.sub(knots[i].p);
            let dt = knots[i + 1].t - knots[i].t;
            let bound = |v: f64, d: f64| {
                if v * d <= 0.0 {
                    0.0
                } else {
                    v.signum() * v.abs().min(2.0 * d.abs() / dt)
                }
            };
            for k in &mut knots[i..=i + 1] {
                k.v = V::new(
                    bound(k.v.x, delta.x),
                    bound(k.v.y, delta.y),
                    bound(k.v.z, delta.z),
                );
            }
        }
        if periodic {
            let last = knots.len() - 1;
            let a = knots[0].v;
            let b = knots[last].v;
            let v = V::new(
                a.x.signum() * a.x.abs().min(b.x.abs()),
                a.y.signum() * a.y.abs().min(b.y.abs()),
                a.z.signum() * a.z.abs().min(b.z.abs()),
            );
            knots[0].v = v;
            knots[last].v = v;
        }
        Self { knots }
    }
    fn with_acceleration(mut self) -> Self {
        for i in 1..self.knots.len() - 1 {
            self.knots[i].a = self.knots[i + 1]
                .v
                .sub(self.knots[i - 1].v)
                .mul(1.0 / (self.knots[i + 1].t - self.knots[i - 1].t));
        }
        self
    }
    fn at(&self, t: f64) -> V {
        let i = self
            .knots
            .partition_point(|k| k.t <= t)
            .saturating_sub(1)
            .min(self.knots.len() - 2);
        let a = self.knots[i];
        let b = self.knots[i + 1];
        let dt = b.t - a.t;
        let u = ((t - a.t) / dt).clamp(0.0, 1.0);
        let u2 = u * u;
        let u3 = u2 * u;
        let u4 = u3 * u;
        let u5 = u4 * u;
        a.p.add(b.p.sub(a.p).mul(10.0 * u3 - 15.0 * u4 + 6.0 * u5))
            .add(a.v.mul(dt * (u - 6.0 * u3 + 8.0 * u4 - 3.0 * u5)))
            .add(b.v.mul(dt * (-4.0 * u3 + 7.0 * u4 - 3.0 * u5)))
            .add(a.a.mul(0.5 * dt * dt * (u2 - 3.0 * u3 + 3.0 * u4 - u5)))
            .add(b.a.mul(0.5 * dt * dt * (u3 - 2.0 * u4 + u5)))
    }
}
// Distance remaining on the straight incoming tangent. Its derivative is a
// positive exponentially decreasing speed, matching the arc at arrival.
struct Approach {
    speed: f64,
    rate: f64,
}
impl Approach {
    fn new(distance: f64, speed: f64, duration: f64) -> Self {
        let mut lo = -20.0 / duration;
        let mut hi = 30.0 / duration;
        for _ in 0..64 {
            let rate = (lo + hi) * 0.5;
            let d = if rate.abs() < 1e-10 {
                speed * duration
            } else {
                speed * (rate * duration).exp_m1() / rate
            };
            if d < distance {
                lo = rate;
            } else {
                hi = rate;
            }
        }
        Self {
            speed,
            rate: (lo + hi) * 0.5,
        }
    }
    fn distance(&self, remaining: f64) -> f64 {
        if self.rate.abs() < 1e-10 {
            self.speed * remaining
        } else {
            self.speed * (self.rate * remaining).exp_m1() / self.rate
        }
    }
}

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * x * (10.0 + x * (-15.0 + 6.0 * x))
}

#[derive(Clone, Copy)]
struct Leg {
    from: V,
    to: V,
}
impl Leg {
    fn direction(self) -> V {
        self.to.sub(self.from).unit()
    }
}
struct Arc {
    center: V,
    from: V,
    to: V,
    incoming: V,
    outgoing: V,
    sense: f64,
    radius: f64,
    extra_turn: bool,
}
impl Arc {
    fn at(&self, u: f64) -> V {
        self.raw(u)
    }
    fn raw(&self, u: f64) -> V {
        let a = self.from.sub(self.center);
        let b = self.to.sub(self.center);
        let na = a.unit();
        let nb = b.unit();
        let theta = na.y.atan2(na.x);
        let sweep = (((nb.y.atan2(nb.x) - theta) * self.sense).rem_euclid(TAU)
            + if self.extra_turn { TAU } else { 0.0 })
            * self.sense;
        let phi_a = na.z.asin();
        let phi_b = nb.z.asin();
        let slope = |n: V, v: V| v.z * (1.0 - n.z * n.z).sqrt() / (n.x * v.y - n.y * v.x);
        let ma = slope(na, self.incoming) * sweep;
        let mb = slope(nb, self.outgoing) * sweep;
        let phi = phi_a
            + (phi_b - phi_a) * ease(u)
            + ma * u * (1.0 - u).powi(10)
            + mb * (u - 1.0) * u.powi(10);
        let radius = if u <= 0.5 {
            a.length() + (self.radius - a.length()) * ease(u * 2.0)
        } else {
            self.radius + (b.length() - self.radius) * ease(u * 2.0 - 1.0)
        };
        let theta = theta + sweep * u;
        self.center
            .add(V::new(phi.cos() * theta.cos(), phi.cos() * theta.sin(), phi.sin()).mul(radius))
    }
    fn tangent(&self, u: f64) -> V {
        if u <= 0.0 {
            return self.incoming;
        }
        if u >= 1.0 {
            return self.outgoing;
        }
        self.at(u + 1e-5).sub(self.at(u - 1e-5)).unit()
    }
}
struct Geometry {
    arcs: Vec<Arc>,
    legs: Vec<Leg>,
}
fn safe_radius(body: &SolarBody, id: usize) -> f64 {
    body.radius
        * if id == 9 {
            1.06
        } else if id == 5 {
            2.5
        } else {
            1.15
        }
}
fn line_clear(leg: Leg, bodies: &[SolarBody]) -> bool {
    let delta = leg.to.sub(leg.from);
    bodies.iter().enumerate().all(|(id, body)| {
        let u = body.p.sub(leg.from).dot(delta) / delta.dot(delta);
        body.p
            .sub(leg.from.add(delta.mul(u.clamp(0.0, 1.0))))
            .length()
            > safe_radius(body, id)
    })
}
fn common_tangent(a: V, b: V, ra: f64, rb: f64, sense: f64, same: bool) -> Option<Leg> {
    let delta = b.sub(a);
    let distance = delta.length();
    let direction = delta.unit();
    let side = V::new(-direction.y, direction.x, 0.0).unit();
    let sign = if same { 1.0 } else { -1.0 };
    let q = (ra - sign * rb) / distance;
    if q.abs() >= 1.0 {
        return None;
    }
    let normal = direction.mul(q).sub(side.mul(sense * (1.0 - q * q).sqrt()));
    Some(Leg {
        from: a.add(normal.mul(ra)),
        to: b.add(normal.mul(sign * rb)),
    })
}
impl Geometry {
    fn new(bodies: &[SolarBody]) -> Self {
        let radii: Vec<_> = BODIES
            .iter()
            .map(|id| {
                viewing_distance(bodies[*id].radius).max(safe_radius(&bodies[*id], *id) * 1.05)
            })
            .collect();
        // Choose tangent sides jointly. A lit-side arc may be longer, but no
        // transfer bends to compensate for independently chosen orbit sides.
        let candidates: Vec<_> = (0..BODIES.len() - 1)
            .map(|i| {
                let a = bodies[BODIES[i]].p;
                let b = bodies[BODIES[i + 1]].p;
                let separation = b.sub(a).length();
                let mut ra = radii[i];
                let mut rb = radii[i + 1];
                if ra - rb >= separation {
                    ra = rb + separation * 0.9;
                }
                if rb - ra >= separation {
                    rb = ra + separation * 0.9;
                }
                std::array::from_fn::<_, 2, _>(|left| {
                    std::array::from_fn::<_, 2, _>(|right| {
                        let sense = if left == 0 { 1.0 } else { -1.0 };
                        let same = left == right;
                        let mut extra = 0.0;
                        for _ in 0..64 {
                            if let Some(leg) =
                                common_tangent(a, b, ra + extra, rb + extra, sense, same)
                                && line_clear(leg, bodies)
                            {
                                return Some(leg);
                            }
                            if !same {
                                return None;
                            }
                            extra += (separation * 0.02).max(radii[i].max(radii[i + 1]) * 0.25);
                        }
                        None
                    })
                })
            })
            .collect();
        let mut choices: Vec<(f64, Vec<usize>)> = (0..2)
            .filter(|next| candidates[0][0][*next].is_some())
            .map(|next| (0.0, vec![0, next]))
            .collect();
        for i in 1..BODIES.len() - 1 {
            let mut best: Vec<Option<(f64, Vec<usize>)>> = vec![None; 4];
            for (cost, sequence) in choices {
                let current = sequence[i];
                let incoming = candidates[i - 1][sequence[i - 1]][current].unwrap();
                for next in 0..2 {
                    let Some(outgoing) = candidates[i][current][next] else {
                        continue;
                    };
                    let arc = Arc {
                        center: bodies[BODIES[i]].p,
                        from: incoming.to,
                        to: outgoing.from,
                        incoming: incoming.direction(),
                        outgoing: outgoing.direction(),
                        sense: if current == 0 { 1.0 } else { -1.0 },
                        radius: radii[i],
                        extra_turn: false,
                    };
                    let light = arc.center.mul(-1.0).unit();
                    let lit = (0..100)
                        .filter(|n| {
                            arc.raw(*n as f64 / 100.0).sub(arc.center).unit().dot(light) > 0.4
                        })
                        .count() as f64
                        / 100.0;
                    let a = arc.from.sub(arc.center);
                    let b = arc.to.sub(arc.center);
                    let sweep = ((b.y.atan2(b.x) - a.y.atan2(a.x)) * arc.sense).rem_euclid(TAU);
                    let score = cost + (0.35 - lit).max(0.0) * 1000.0 + sweep;
                    let slot = &mut best[current * 2 + next];
                    if slot.as_ref().is_none_or(|old| score < old.0) {
                        let mut route = sequence.clone();
                        route.push(next);
                        *slot = Some((score, route));
                    }
                }
            }
            choices = best.into_iter().flatten().collect();
        }
        let sequence = choices
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("safe tangent course")
            .1;
        let senses: Vec<_> = sequence
            .iter()
            .map(|s| if *s == 0 { 1.0 } else { -1.0 })
            .collect();
        let legs: Vec<_> = (0..BODIES.len() - 1)
            .map(|i| candidates[i][sequence[i]][sequence[i + 1]].unwrap())
            .collect();
        let mut arcs = Vec::new();
        for i in 0..BODIES.len() {
            let center = bodies[BODIES[i]].p;
            let (from, incoming) = if i == 0 {
                // The Sun has no preceding planet constraining its entry.
                // Start on the departure tangent so one revolution returns
                // directly to Mercury's leg without an extra trailing arc.
                (legs[0].from, legs[0].direction())
            } else {
                (legs[i - 1].to, legs[i - 1].direction())
            };
            let (to, outgoing) = if i + 1 == BODIES.len() {
                let n = from.sub(center).unit();
                (
                    center.add(
                        n.mul(0.9f64.cos())
                            .add(incoming.mul(0.9f64.sin()))
                            .mul(from.sub(center).length()),
                    ),
                    incoming.mul(0.9f64.cos()).sub(n.mul(0.9f64.sin())),
                )
            } else {
                (legs[i].from, legs[i].direction())
            };
            let mut arc = Arc {
                center,
                from,
                to,
                incoming,
                outgoing,
                sense: senses[i],
                radius: radii[i],
                extra_turn: false,
            };
            arc.extra_turn = true;
            arcs.push(arc);
        }
        Self { arcs, legs }
    }
    fn at(&self, body: usize, u: f64) -> V {
        self.arcs[BODIES.iter().position(|b| *b == body).unwrap()].at(u)
    }
    fn tangent(&self, body: usize, u: f64) -> V {
        self.arcs[BODIES.iter().position(|b| *b == body).unwrap()].tangent(u)
    }
}
#[cfg(test)]
fn tangent(bodies: &[SolarBody], body: usize, u: f64) -> V {
    Geometry::new(bodies).tangent(body, u)
}

// Resolve obstacles during planning, not by pushing the camera around at
// runtime. Insert a smooth detour in the same C2 curve; dated moon alignments can
// otherwise put a parent directly across a local transfer.
fn clear_path(mut points: Vec<(f64, V)>, bodies: &[SolarBody]) -> Curve {
    for (_, p) in &mut points {
        for (i, b) in bodies.iter().enumerate() {
            let limit = b.radius
                * if i == 5 {
                    2.5
                } else if i == 9 {
                    1.06
                } else {
                    1.15
                };
            if p.sub(b.p).length() < limit {
                *p = b.p.add(p.sub(b.p).unit().mul(limit * 1.6));
            }
        }
    }

    for _ in 0..24 {
        let curve = Curve::new(points.clone(), true);
        let mut additions = Vec::new();
        for pair in curve.knots.windows(2) {
            let dt = pair[1].t - pair[0].t;
            if dt < 0.01 {
                continue;
            }
            let mut worst: Option<(f64, f64, usize, V)> = None;
            for n in 1..40 {
                let t = pair[0].t + dt * n as f64 / 40.0;
                let p = curve.at(t);
                for (i, body) in bodies.iter().enumerate() {
                    let limit = body.radius
                        * if i == 5 {
                            2.5
                        } else if i == 9 {
                            1.06
                        } else {
                            1.10
                        };
                    let ratio = p.sub(body.p).length() / limit;
                    if ratio < 1.0 && worst.as_ref().is_none_or(|w| ratio < w.0) {
                        worst = Some((ratio, t, i, p));
                    }
                }
            }
            if let Some((_, t, i, p)) = worst {
                let body = &bodies[i];
                let line = pair[1].p.sub(pair[0].p).unit();
                let north = V::new(0.0, 0.0, 1.0);
                let side = north.sub(line.mul(line.z)).unit();
                let limit = body.radius * if i == 5 { 3.0 } else { 1.6 };
                let along = line.mul(p.sub(body.p).dot(line));
                additions.push((t, body.p.add(along).add(side.mul(limit))));
            }
        }
        if additions.is_empty() {
            return curve;
        }
        points.extend(additions);
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    Curve::new(points, true)
}

#[derive(Clone, Copy)]
struct Departure {
    start: f64,
    from: V,
    slope: f64,
    visible: bool,
}
impl Departure {
    fn plan(bodies: &[SolarBody], path: &Curve, i: usize) -> Self {
        let body = BODIES[i];
        let next = BODIES[i + 1];
        let begin = start(i);
        let end = begin + viewing(body);
        let mut selected = None;
        let mut in_window = false;
        for n in 0..((viewing(body) - 4.0) * 20.0) as usize {
            let t = begin + n as f64 / 20.0;
            let eye = path.at(t);
            let from = bodies[body].p.sub(eye).unit();
            let after = bodies[body].p.sub(path.at(t + 0.01)).unit();
            let to = bodies[next].p.sub(eye).unit();
            let camera = Camera::with_pole(eye, bodies[body].p, V::new(0.0, 0.0, 1.0));
            let in_view = super::projected_label(next, bodies, camera, 1600.0, 1000.0)
                .is_some_and(|(x, y, _)| (24.0..1576.0).contains(&x) && (24.0..976.0).contains(&y));
            let same_turn = from.cross(to).dot(from.cross(after)) > 0.0;
            let visible = in_view && same_turn;
            if visible && !in_window {
                let angle = from.dot(to).clamp(-1.0, 1.0).acos();
                let rate = from.dot(after).clamp(-1.0, 1.0).acos() / 0.01;
                selected = Some(Self {
                    start: t,
                    from,
                    slope: rate * (end - t) / angle.max(1e-6),
                    visible: true,
                });
            }
            in_window = visible;
        }
        selected
            .filter(|d| d.slope <= 4.5 && end - d.start <= viewing(body) * 0.4)
            .unwrap_or_else(|| Self {
                start: end - 8.0,
                from: bodies[body].p.sub(path.at(end - 8.0)).unit(),
                slope: 1.0,
                visible: false,
            })
    }
    fn blend(self, u: f64) -> f64 {
        // Monotone Bezier: match the incoming angular velocity, then settle
        // onto the destination without a reverse pan or endpoint correction.
        let u = u.clamp(0.0, 1.0);
        let k = (self.slope / 9.0).clamp(0.0, 0.5);
        let mut p = [0.0, k, 2.0 * k, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        for n in (1..p.len()).rev() {
            for j in 0..n {
                p[j] += (p[j + 1] - p[j]) * u;
            }
        }
        p[0]
    }
}
struct Plan {
    path: Curve,
    attitude: Curve,
}
impl Plan {
    fn build(day: f64) -> Self {
        let bodies = solar_bodies_at(0.0, day);
        let geometry = Geometry::new(&bodies);
        let mut points = Vec::new();
        let mut approach_knots = Vec::new();
        let opening = geometry.at(9, 0.0).sub(geometry.tangent(9, 0.0).mul(400.0));
        let first = geometry.at(9, 0.0);
        for (t, f) in [
            (0.0, 0.0),
            (2.0, 0.1),
            (4.0, 0.65),
            (6.0, 0.95),
            (8.0, 0.995),
            (11.0, 0.9995),
            (14.0, 0.99995),
            (17.0, 0.999995),
        ] {
            points.push((t, opening.lerp(first, f)));
        }
        for (i, body) in BODIES.iter().copied().enumerate() {
            let begin = start(i);
            let duration = viewing(body);
            let samples = (duration / 0.125) as usize;
            for n in 0..=samples {
                let u = n as f64 / samples as f64;
                points.push((begin + duration * u, geometry.at(body, u)));
            }
            if i + 1 == BODIES.len() {
                break;
            }
            let line = geometry.legs[i];
            let a = line.from;
            let next = BODIES[i + 1];
            let b = line.to;
            let distance = b.sub(a).length();
            let entry = line.direction();
            let local_a = a.sub(bodies[body].p).length();
            let local_b = b.sub(bodies[next].p).length();
            let exit_speed = geometry
                .at(body, 1.0001)
                .sub(geometry.at(body, 0.9999))
                .length()
                / (0.0002 * duration);
            let near_a = (local_a * 0.7)
                .max(exit_speed * transit(i) * 0.45)
                .min(distance * 0.15);
            let near_b = (local_b * 8.0).max(distance * 0.03).min(distance * 0.50);
            let cleared = a.add(entry.mul(near_a));
            let approach = b.sub(entry.mul(near_b));
            let leg = transit(i);
            let clearance_phase = 0.08_f64.min(near_a / (exit_speed * 1.5 * leg));
            let clearance_duration = leg * clearance_phase;
            let acceleration_rate =
                3.0 * (near_a - exit_speed * clearance_duration) / clearance_duration.powi(3);
            let clock = |phase: f64| {
                if phase <= 0.30 {
                    phase * clearance_phase / 0.30
                } else {
                    clearance_phase + (phase - 0.30) * (1.0 - clearance_phase) / 0.70
                }
            };
            for (phase, f) in [
                (0.10, 0.0),
                (0.20, 0.0),
                (0.30, 0.0),
                (0.38, 0.35),
                (0.46, 0.80),
            ] {
                let p = if phase <= 0.30 {
                    let elapsed = clearance_duration * phase / 0.30;
                    a.add(
                        entry.mul(exit_speed * elapsed + acceleration_rate * elapsed.powi(3) / 3.0),
                    )
                } else {
                    cleared.lerp(approach, f)
                };
                let clock_phase = clock(phase);
                let t = begin + duration + clock_phase * leg;
                points.push((t, p));
                if phase <= 0.30 {
                    approach_knots.push(Knot {
                        t,
                        p,
                        v: entry.mul(exit_speed + acceleration_rate * (clock_phase * leg).powi(2)),
                        a: entry.mul(2.0 * acceleration_rate * clock_phase * leg),
                    });
                }
            }
            // One continuous braking law, ending at the viewing arc's actual
            // speed. No near-body speed steps or final alignment correction.
            let approach_phase = clock(0.62);
            let arrival = start(i + 1);
            let braking = leg * (1.0 - approach_phase);
            let entry_speed = geometry
                .at(next, 0.001)
                .sub(geometry.at(next, -0.001))
                .length()
                / (0.002 * viewing(next));
            let approach = Approach::new(near_b, entry_speed, braking);
            let samples = (braking / 0.125).ceil() as usize;
            for n in 0..samples {
                let remaining = braking * (1.0 - n as f64 / samples as f64);
                let t = arrival - remaining;
                let p = b.sub(entry.mul(approach.distance(remaining)));
                let v = entry.mul(entry_speed * (approach.rate * remaining).exp());
                points.push((t, p));
                approach_knots.push(Knot {
                    t,
                    p,
                    v,
                    a: v.mul(-approach.rate),
                });
            }
        }
        let last = points.last().unwrap().1;
        let top = V::new(0.0, 0.0, bodies[7].p.length() * 3.2);
        for (dt, p) in [
            (3.0, last.add(geometry.tangent(25, 1.0).mul(0.0002))),
            (10.0, last.lerp(top, 0.12)),
            (20.0, last.lerp(top, 0.7)),
            (30.0, top),
            (45.0, top.add(V::new(0.2, 0.0, 0.0))),
            (55.0, top.lerp(opening, 0.15)),
            (65.0, top.lerp(opening, 0.7)),
            (75.0, top.lerp(opening, 0.98)),
            (80.0, opening),
        ] {
            points.push((FINALE + dt, p));
        }
        let mut path = clear_path(points, &bodies);
        for boundary in approach_knots {
            let index = path.knots.partition_point(|k| k.t < boundary.t);
            if index == 0 || index + 1 >= path.knots.len() {
                continue;
            }
            let knot = path.knots[index];
            let admissible = [
                (
                    knot.p.sub(path.knots[index - 1].p),
                    knot.t - path.knots[index - 1].t,
                ),
                (
                    path.knots[index + 1].p.sub(knot.p),
                    path.knots[index + 1].t - knot.t,
                ),
            ]
            .iter()
            .all(|(delta, dt)| {
                let speed = boundary.v.dot(delta.unit());
                speed >= 0.0 && speed <= 2.0 * delta.length() / dt
            });
            if knot.t == boundary.t && knot.p.sub(boundary.p).length() < 1e-12 && admissible {
                path.knots[index] = boundary;
            }
        }
        for (i, leg) in geometry.legs.iter().enumerate() {
            for t in [start(i) + viewing(BODIES[i]), start(i + 1)] {
                let index = path.knots.partition_point(|k| k.t < t);
                path.knots[index].v = leg.direction().mul(path.knots[index].v.length());
                path.knots[index].a = V::default();
            }
        }
        let departures: Vec<_> = (0..BODIES.len() - 1)
            .map(|i| Departure::plan(&bodies, &path, i))
            .collect();
        let step = 0.125;
        let count = (DURATION / step) as usize;
        let mut angles = Vec::with_capacity(count + 1);
        let mut yaw = 0.0;
        for n in 0..=count {
            let t = n as f64 * step;
            let eye = path.at(t);
            let forward = Self::look(&bodies, &path, &departures, t, eye);
            let raw = forward.y.atan2(forward.x);
            if n == 0 {
                yaw = raw;
            } else {
                yaw += (raw - yaw + PI).rem_euclid(TAU) - PI;
            }
            let pitch = forward.z.clamp(-1.0, 1.0).asin();
            // Gentle bank; no hard switch of 'up' near a pole.
            let bank = 0.16 * (TAU * t / DURATION * 5.0).sin();
            let roll = bank;
            angles.push(V::new(yaw, pitch, roll));
        }
        let winding = (angles[count].x - angles[0].x) / TAU;
        let wrap = winding.round() * TAU;
        let mut filtered = Vec::with_capacity(count + 1);
        for n in 0..=count {
            let sigma = 18.0;
            let mut sum = V::default();
            let mut weight = 0.0;
            let mut close = V::default();
            let mut close_weight = 0.0;
            for j in -72i64..=72 {
                let k = n as i64 + j;
                let cycle = k.div_euclid(count as i64);
                let index = k.rem_euclid(count as i64) as usize;
                let w = (-0.5 * (j as f64 / sigma).powi(2)).exp();
                sum = sum.add(
                    angles[index]
                        .add(V::new(cycle as f64 * wrap, 0.0, 0.0))
                        .mul(w),
                );
                weight += w;
                let w_close = (-0.5 * (j as f64 / 3.0).powi(2)).exp();
                close = close.add(
                    angles[index]
                        .add(V::new(cycle as f64 * wrap, 0.0, 0.0))
                        .mul(w_close),
                );
                close_weight += w_close;
            }
            let close = close.mul(1.0 / close_weight);
            let t = n as f64 * step;
            let mut tracking: f64 = 0.0;
            for (i, body) in BODIES.iter().copied().enumerate() {
                let begin = start(i);
                let end = begin + viewing(body);
                if i == 0 {
                    // The solar gaze already eases smoothly onto the tangent.
                    // Keep its short tracking filter through the faster exit;
                    // the broad transit filter otherwise lags behind the turn.
                    tracking = tracking.max(1.0 - ease((t - end - 3.0) / 6.0));
                    continue;
                }
                let braking = (transit(i - 1) * 0.38).min(8.0);
                let local_moon = transit(i - 1) <= 20.0 && moon_parent(body) == Some(BODIES[i - 1]);
                let capture = if local_moon {
                    ease((t - begin + transit(i - 1) + 2.0) / 2.0)
                } else {
                    ease((t - begin + braking) / (braking * 0.55))
                };
                tracking = tracking.max(capture * (1.0 - ease((t - end - 3.0) / 6.0)));
            }
            // During the resolved approach and pass, follow the subject's
            // bearing with only a short anti-jitter filter. The wide transit pan
            // blends into this close tracking before arrival.
            let broad = sum.mul(1.0 / weight);
            filtered.push((
                t,
                V::new(
                    broad.x + (close.x - broad.x) * tracking,
                    broad.y + (close.y - broad.y) * tracking,
                    broad.z,
                ),
            ));
        }
        let mut attitude = Curve::new(filtered, false).with_acceleration();
        let n = attitude.knots.len();
        let v = attitude.knots[1]
            .p
            .sub(attitude.knots[n - 2].p.sub(V::new(wrap, 0.0, 0.0)))
            .mul(1.0 / (2.0 * step));
        attitude.knots[0].v = v;
        attitude.knots[n - 1].v = v;
        Self { path, attitude }
    }
    fn look(bodies: &[SolarBody], path: &Curve, departures: &[Departure], t: f64, eye: V) -> V {
        let toward = |i: usize| bodies[i].p.sub(eye).unit();
        if t >= FINALE {
            let local = t - FINALE;
            let from = bodies[*BODIES.last().unwrap()]
                .p
                .sub(path.at(FINALE))
                .unit();
            return from.spherical_lerp(eye.mul(-1.0).unit(), smooth(local / 28.0));
        }
        if t < OPENING {
            return toward(9);
        }
        let i = (0..BODIES.len())
            .find(|i| t < start(*i) + viewing(BODIES[*i]) + transit(*i))
            .unwrap();
        let body = BODIES[i];
        let end = start(i) + viewing(body);
        let subject = toward(body);
        if i + 1 == BODIES.len() {
            return subject;
        }
        let departure = departures[i];
        if t <= departure.start {
            return subject;
        }
        let u = (t - departure.start) / (end - departure.start);
        let next = toward(BODIES[i + 1]);
        if departure.visible {
            departure.from.spherical_lerp(next, departure.blend(u))
        } else {
            // Dated moon geometry can prevent co-visibility. The approved
            // fallback is a short look-ahead while still on the orbital arc.
            subject.spherical_lerp(next, ease(u))
        }
    }

    fn camera(&self, t: f64) -> Camera {
        let eye = self.path.at(t);
        let a = self.attitude.at(t);
        let forward = V::new(a.x.cos() * a.y.cos(), a.x.sin() * a.y.cos(), a.y.sin());
        let right = V::new(a.x.sin(), -a.x.cos(), 0.0);
        let up = right.cross(forward).unit();
        let pole = up.mul(a.z.cos()).add(right.mul(a.z.sin()));
        Camera::with_pole(eye, eye.add(forward), pole)
    }
}
thread_local! {static PLAN:RefCell<Option<(u64,Plan)>>=const {RefCell::new(None)};}
pub(super) fn camera(time: f64, day: f64) -> Camera {
    PLAN.with(|cell| {
        let mut cache = cell.borrow_mut();
        if cache.as_ref().is_none_or(|(key, _)| *key != day.to_bits()) {
            *cache = Some((day.to_bits(), Plan::build(day)));
        }
        cache.as_ref().unwrap().1.camera(time.rem_euclid(DURATION))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const DAYS: [f64; 3] = [2451545.0, 2461396.5, 2462502.5];
    #[test]
    fn orbits_make_one_revolution_plus_exit_arc_at_steady_angular_speed() {
        for day in DAYS {
            let bodies = solar_bodies_at(0.0, day);
            let g = Geometry::new(&bodies);
            for (index, arc) in g.arcs.iter().enumerate() {
                let mut total = 0.0;
                let mut last = arc.at(0.0).sub(arc.center);
                let mut step: Option<f64> = None;
                for n in 1..=1000 {
                    let p = arc.at(n as f64 / 1000.0).sub(arc.center);
                    let d = (p.y.atan2(p.x) - last.y.atan2(last.x) + PI).rem_euclid(TAU) - PI;
                    assert!(d * arc.sense > 0.0);
                    if let Some(previous) = step {
                        assert!((d - previous).abs() < 1e-7);
                    }
                    step = Some(d);
                    total += d.abs();
                    last = p;
                }
                assert!((TAU - 1e-7..2.0 * TAU).contains(&total));
                if index == 0 {
                    assert!((total - TAU).abs() < 1e-7, "extra solar departure arc");
                }
            }
        }
    }
    #[test]
    fn transfers_are_straight_common_tangents_without_lateral_corrections() {
        for day in DAYS {
            let bodies = solar_bodies_at(0.0, day);
            let geometry = Geometry::new(&bodies);
            let plan = Plan::build(day);
            for (i, leg) in geometry.legs.iter().enumerate() {
                let direction = leg.direction();
                let length = leg.to.sub(leg.from).length();
                assert!(
                    direction
                        .dot(leg.from.sub(bodies[BODIES[i]].p).unit())
                        .abs()
                        < 1e-8
                );
                assert!(
                    direction
                        .dot(leg.to.sub(bodies[BODIES[i + 1]].p).unit())
                        .abs()
                        < 1e-8
                );
                let departure = start(i) + viewing(BODIES[i]);
                let arrival = start(i + 1);
                let mut previous = -1e-10;
                for tick in 0..=((arrival - departure) * 60.0) as usize {
                    let t = departure + tick as f64 / 60.0;
                    let offset = plan.path.at(t).sub(leg.from);
                    let progress = offset.dot(direction);
                    assert!(
                        offset.sub(direction.mul(progress)).length() < 1e-10,
                        "bent transfer {} to {} day {day} time {t}",
                        BODIES[i],
                        BODIES[i + 1]
                    );
                    assert!(progress >= previous - 1e-10 && progress <= length + 1e-10);
                    previous = progress;
                }
            }
        }
    }
    #[test]
    fn sun_is_viewed_head_on() {
        for day in DAYS {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for t in [26.0, 30.0, 34.0, 36.0] {
                let cam = plan.camera(t);
                assert!(cam.forward.dot(bodies[9].p.sub(cam.eye).unit()) > 0.99);
            }
        }
    }
    #[test]
    #[ignore = "export dated route coordinates for flight-plan review"]
    fn export_flight_overview() {
        use std::io::Write;
        let output = std::env::var("OUTPOST_FLIGHT_OVERVIEW").expect("output directory");
        std::fs::create_dir_all(&output).unwrap();
        let unix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let day = 2440587.5 + unix / 86400.0;
        let bodies = solar_bodies_at(0.0, day);
        let plan = Plan::build(day);
        let mut route = std::fs::File::create(format!("{output}/route.csv")).unwrap();
        writeln!(route, "t,x,y,z,forward_x,forward_y,forward_z").unwrap();
        for n in 0..=(DURATION * 20.0) as usize {
            let t = n as f64 / 20.0;
            let c = plan.camera(t);
            writeln!(
                route,
                "{t},{},{},{},{},{},{}",
                c.eye.x, c.eye.y, c.eye.z, c.forward.x, c.forward.y, c.forward.z
            )
            .unwrap();
        }
        let mut catalog = std::fs::File::create(format!("{output}/bodies.csv")).unwrap();
        writeln!(catalog, "id,name,x,y,z,radius").unwrap();
        for (i, b) in bodies.iter().enumerate() {
            writeln!(
                catalog,
                "{i},{},{},{},{},{}",
                super::super::BODY_NAMES[i],
                b.p.x,
                b.p.y,
                b.p.z,
                b.radius
            )
            .unwrap();
        }
        let mut visits = std::fs::File::create(format!("{output}/visits.csv")).unwrap();
        writeln!(visits, "id,start,end").unwrap();
        for (i, b) in BODIES.iter().enumerate() {
            writeln!(visits, "{b},{},{}", start(i), start(i) + viewing(*b)).unwrap();
        }
        std::fs::write(
            format!("{output}/epoch.txt"),
            format!("{unix}\n{FINALE}\n{DURATION}\n"),
        )
        .unwrap();
    }
    #[test]
    fn solar_departure_does_not_double_back_or_reveal_the_sun_again() {
        for day in DAYS.into_iter().chain([2461398.5]) {
            let bodies = solar_bodies_at(0.0, day);
            let plan = Plan::build(day);
            let end = OPENING + viewing(9);
            let departure = plan.path.at(end);
            let heading = bodies[0].p.sub(departure).unit();
            let mut progress = 0.0;
            let mut smallest_limb_angle: f64 = 0.0;
            for n in 1..=600 {
                let t = end + n as f64 / 60.0;
                let c = plan.camera(t);
                let next = c.eye.sub(departure).dot(heading);
                assert!(
                    next >= progress - 1e-9,
                    "departure reverses at {t}, day {day}"
                );
                progress = next;
                let sun = bodies[9].p.sub(c.eye);
                let limb_angle = c.forward.dot(sun.unit()).clamp(-1.0, 1.0).acos()
                    - (bodies[9].radius / sun.length()).asin();
                assert!(
                    limb_angle >= smallest_limb_angle.min(0.85) - 0.025,
                    "Sun returns at {t}, day {day}: {limb_angle} < {smallest_limb_angle}"
                );
                smallest_limb_angle = limb_angle.max(smallest_limb_angle);
            }
        }
    }
    #[test]
    #[ignore = "manual native flight frames and warm CPU timing"]
    fn flight_review_frames_and_timing() {
        let output = std::env::var("OUTPOST_FLIGHT_FRAMES")
            .unwrap_or_else(|_| "/tmp/outpost-flight-review".into());
        std::fs::create_dir_all(&output).unwrap();
        let image = cairo::ImageSurface::create(cairo::Format::ARgb32, 1280, 800).unwrap();
        let context = cairo::Context::new(&image).unwrap();
        for t in [9, 0, 2, 8, 4, 5, 25]
            .map(encounter_time)
            .into_iter()
            .chain([FINALE + 40.0])
        {
            super::super::draw_solar(&context, 1280.0, 800.0, t).unwrap();
            let mut samples = Vec::new();
            for n in 0..30 {
                let begin = std::time::Instant::now();
                super::super::draw_solar(&context, 1280.0, 800.0, t + n as f64 / 60.0).unwrap();
                samples.push(begin.elapsed().as_micros());
            }
            samples.sort_unstable();
            println!(
                "flight {t}s median={}us p95={}us max={}us",
                samples[15], samples[28], samples[29]
            );
            let mut file = std::fs::File::create(format!("{output}/{t:.0}.png")).unwrap();
            image.write_to_png(&mut file).unwrap();
        }
    }
    #[test]
    fn flight_curve_matches_position_velocity_and_acceleration_at_every_join() {
        for day in DAYS {
            let plan = Plan::build(day);
            for curve in [&plan.path, &plan.attitude] {
                for knot in &curve.knots[1..curve.knots.len() - 1] {
                    let dt = 0.00001;
                    let left = curve.at(knot.t - dt);
                    let right = curve.at(knot.t + dt);
                    assert!(curve.at(knot.t).sub(knot.p).length() < 1e-10);
                    let lv = knot.p.sub(left).mul(1.0 / dt);
                    let rv = right.sub(knot.p).mul(1.0 / dt);
                    assert!(
                        lv.sub(rv).length() < 1e-4 * (1.0 + knot.v.length()),
                        "join {}",
                        knot.t
                    );
                    assert!(lv.sub(knot.v).length() < 1e-4 * (1.0 + knot.v.length()));
                }
            }
            let a = plan.camera(DURATION - 1e-5);
            let b = plan.camera(1e-5);
            assert!(a.eye.sub(b.eye).length() < 0.001);
            assert!(a.forward.sub(b.forward).length() < 0.001);
            assert!(a.up.sub(b.up).length() < 0.001);
        }
    }
    #[test]
    fn dated_flight_is_clear_of_every_body_and_saturns_rings() {
        for day in DAYS
            .into_iter()
            .chain((0..12).map(|n| 2461396.5 + n as f64 * 30.0))
        {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for tick in 0..(DURATION * 30.0) as usize {
                let t = tick as f64 / 30.0;
                let cam = plan.camera(t);
                assert!((cam.forward.length() - 1.0).abs() < 1e-8);
                assert!((cam.up.length() - 1.0).abs() < 1e-8);
                assert!(cam.forward.dot(cam.up).abs() < 1e-8);
                for (i, b) in bodies.iter().enumerate() {
                    let d = cam.eye.sub(b.p);
                    assert!(
                        d.length() > b.radius * 1.05,
                        "collision day {day} body {i} time {t} gap {} radii",
                        d.length() / b.radius
                    );
                    if i == 5 {
                        let axis = V::new(0.0, -b.tilt.sin(), b.tilt.cos());
                        let height = d.dot(axis).abs();
                        let radial = d.sub(axis.mul(d.dot(axis))).length();
                        assert!(
                            height > b.radius * 0.015
                                || radial > b.radius * 2.4
                                || radial < b.radius * 1.1,
                            "ring collision {day} {t}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn encounters_remain_moving_and_favor_daylight() {
        for day in DAYS {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for (i, body) in BODIES.iter().copied().enumerate() {
                if moon_parent(body).is_some() {
                    assert!(viewing(body) <= 80.0);
                }
                let mut lit = 0;
                for n in 1..100 {
                    let t = start(i) + viewing(body) * n as f64 / 100.0;
                    let cam = plan.camera(t);
                    let speed = plan.path.at(t + 0.01).sub(plan.path.at(t - 0.01)).length() / 0.02;
                    assert!(speed > bodies[body].radius * 0.001, "stationary {body} {t}");
                    if body != 9
                        && cam
                            .eye
                            .sub(bodies[body].p)
                            .unit()
                            .dot(bodies[body].p.mul(-1.0).unit())
                            > 0.4
                    {
                        lit += 1;
                    }
                }
                assert!(
                    body == 9 || lit >= 10,
                    "insufficient daylight body {body} day {day}: {lit}"
                );
            }
        }
    }
    #[test]
    fn solar_departure_faces_the_flight_tangent_when_leaving_orbit() {
        for day in DAYS {
            let plan = Plan::build(day);
            let end = start(0) + viewing(9);
            // Turning toward the flight tangent must not briefly counter-pan
            // against the orbit, which reads as a sideways slide then reversal.
            for n in 0..((SOLAR_REVIEW_LEAD - 2.0) * 60.0) as usize {
                let t = end - SOLAR_REVIEW_LEAD + n as f64 / 60.0;
                let a = plan.camera(t).forward;
                let b = plan.camera(t + 1.0 / 60.0).forward;
                let v0 = plan.path.at(t + 0.01).sub(plan.path.at(t - 0.01));
                let v1 = plan.path.at(t + 0.11).sub(plan.path.at(t + 0.09));
                assert!(
                    a.cross(b).z * v0.cross(v1).z >= -1e-20,
                    "solar camera reverses against orbit at {t}, day {day}"
                );
            }
            for n in 0..=120 {
                let t = end + n as f64 / 60.0;
                let velocity = plan.path.at(t + 0.001).sub(plan.path.at(t - 0.001)).unit();
                let angle = plan.camera(t).forward.dot(velocity).clamp(-1.0, 1.0).acos();
                assert!(
                    angle < 8.0_f64.to_radians(),
                    "sideways solar departure: {day} {t} {} degrees",
                    angle.to_degrees()
                );
            }
        }
    }
    #[test]
    fn camera_turns_are_gradual_and_no_single_frame_snaps() {
        for day in DAYS {
            let plan = Plan::build(day);
            let mut previous = plan.camera(0.0);
            let mut maximum: f64 = 0.0;
            let mut max_time = 0.0;
            let mut previous_velocity: Option<V> = None;
            for n in 1..(DURATION * 60.0) as usize {
                let cam = plan.camera(n as f64 / 60.0);
                let velocity = cam.forward.sub(previous.forward).mul(60.0);
                if let Some(v) = previous_velocity {
                    assert!(
                        velocity.sub(v).length() * 60.0 < 1.0,
                        "abrupt angular acceleration at {}",
                        n as f64 / 60.0
                    );
                }
                previous_velocity = Some(velocity);
                let angle = cam.forward.dot(previous.forward).clamp(-1.0, 1.0).acos();
                if angle * 60.0 > maximum {
                    maximum = angle * 60.0;
                    max_time = n as f64 / 60.0;
                }
                assert!(
                    angle < 0.0105,
                    "rotation {day} at {}: {angle}",
                    n as f64 / 60.0
                );
                assert!(cam.up.dot(previous.up) > 0.999);
                previous = cam;
            }
            println!(
                "maximum gaze rate {day}: {} degrees/s at {max_time}",
                maximum.to_degrees()
            );
        }
    }
    #[test]
    fn warp_departures_wait_until_the_old_body_is_out_of_view() {
        for day in DAYS
            .into_iter()
            .chain([2461398.5])
            .chain((0..12).map(|n| 2461396.5 + n as f64 * 30.0))
        {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for (i, body) in BODIES.iter().enumerate().take(BODIES.len() - 1) {
                let end = start(i) + viewing(*body);
                for n in 1..(transit(i) * 60.0) as usize {
                    let t = end + n as f64 / 60.0;
                    let speed = plan
                        .path
                        .at(t + 0.001)
                        .sub(plan.path.at(t - 0.001))
                        .length()
                        / 0.002;
                    let c = plan.camera(t);
                    let to = bodies[*body].p.sub(c.eye);
                    let limb = (bodies[*body].radius / to.length()).asin();
                    let angle = c.forward.dot(to.unit()).clamp(-1.0, 1.0).acos();
                    if angle - limb > 0.85 {
                        break;
                    }
                    assert!(
                        speed < super::super::LIGHT_KM_PER_SECOND / super::super::AU_KM,
                        "warp with {body} visible at {t} end {end}, day {day}: angle {angle} limb {limb}, speed {speed}"
                    );
                }
            }
        }
    }
    #[test]
    fn solar_handoff_keeps_the_sun_centered_until_mercury_is_visible() {
        for day in DAYS {
            let bodies = solar_bodies_at(0.0, day);
            let plan = Plan::build(day);
            let d = Departure::plan(&bodies, &plan.path, 0);
            assert!(d.visible);
            let camera = plan.camera(d.start);
            assert!(super::super::projected_label(0, &bodies, camera, 1600.0, 1000.0).is_some());
            for n in 0..((d.start - OPENING) * 60.0) as usize {
                let camera = plan.camera(OPENING + n as f64 / 60.0);
                assert!(camera.forward.dot(bodies[9].p.sub(camera.eye).unit()) > 0.999);
            }
            println!(
                "Sun visibility-triggered turn: {:.2}s before exit, day {day}",
                OPENING + viewing(9) - d.start
            );
        }
    }
    #[test]
    fn every_handoff_is_centered_before_release_and_on_arrival() {
        for day in DAYS {
            let bodies = solar_bodies_at(0.0, day);
            let plan = Plan::build(day);
            for i in 0..BODIES.len() - 1 {
                let departure = Departure::plan(&bodies, &plan.path, i);
                let end = start(i) + viewing(BODIES[i]);
                if !departure.visible {
                    assert!(end - departure.start <= 8.0);
                }
                for t in [departure.start - 2.0, start(i + 1)] {
                    let body = if t < end { BODIES[i] } else { BODIES[i + 1] };
                    let camera = plan.camera(t);
                    assert!(
                        camera.forward.dot(bodies[body].p.sub(camera.eye).unit()) > 0.999,
                        "off-center handoff body {body}, day {day}, time {t}"
                    );
                }
                let camera = plan.camera(end);
                assert!(
                    camera
                        .forward
                        .dot(bodies[BODIES[i + 1]].p.sub(camera.eye).unit())
                        > 0.99,
                    "destination not framed at departure body {}, day {day}",
                    BODIES[i]
                );
            }
        }
    }
    #[test]
    fn solar_departure_reaches_warp_promptly() {
        for day in DAYS {
            let plan = Plan::build(day);
            let end = start(0) + viewing(9);
            let c = super::super::LIGHT_KM_PER_SECOND / super::super::AU_KM;
            let warp = (0..=180)
                .find(|n| {
                    let t = end + *n as f64 / 60.0;
                    plan.path
                        .at(t + 0.001)
                        .sub(plan.path.at(t - 0.001))
                        .length()
                        / 0.002
                        > c
                })
                .expect("Sun departure must reach warp within three seconds");
            let bodies = solar_bodies_at(0.0, day);
            let turn_to_warp =
                end - Departure::plan(&bodies, &plan.path, 0).start + warp as f64 / 60.0;
            assert!(turn_to_warp <= 29.0);
            println!("Sun turn to warp: {turn_to_warp:.2}s, day {day}");
        }
    }
    #[test]
    fn departure_clears_locally_then_accelerates_and_slows_on_approach() {
        let plan = Plan::build(DAYS[1]);
        for (i, body) in BODIES.iter().enumerate().take(BODIES.len() - 1) {
            let t = start(i) + viewing(*body);
            let duration = transit(i);
            let speed = |t| plan.path.at(t + 0.01).sub(plan.path.at(t - 0.01)).length() / 0.02;
            if BODIES[i + 1] < 8 {
                assert!(speed(t + duration * 0.40) > speed(t) * 4.0);
            }
            assert!(
                speed(t + duration * 0.7) > speed(t + duration * 0.9),
                "body {body}: {} {}",
                speed(t + duration * 0.7),
                speed(t + duration * 0.9)
            );
            assert!(speed(t + duration) > 0.0);
        }
    }
    #[test]
    fn departures_remain_moving_through_clearance() {
        for day in DAYS {
            let plan = Plan::build(day);
            for (i, body) in BODIES.iter().enumerate().take(BODIES.len() - 1) {
                let end = start(i) + viewing(*body);
                let speed = |t| {
                    plan.path
                        .at(t + 0.002)
                        .sub(plan.path.at(t - 0.002))
                        .length()
                        / 0.004
                };
                let incoming = speed(end - 0.05);
                for n in 0..=300 {
                    let t = end + transit(i) * 0.30 * n as f64 / 300.0;
                    assert!(
                        speed(t) >= incoming * 0.01,
                        "departure speed dip for {} at {t} day {day}: {} < {incoming}",
                        BODIES[i],
                        speed(t)
                    );
                }
            }
        }
    }
    #[test]
    fn path_segments_do_not_reverse_progress_between_waypoints() {
        for day in DAYS {
            let plan = Plan::build(day);
            for pair in plan.path.knots.windows(2) {
                let a = pair[0];
                let b = pair[1];
                let direction = b.p.sub(a.p).unit();
                let mut previous = 0.0;
                for n in 1..=100 {
                    let p = plan.path.at(a.t + (b.t - a.t) * n as f64 / 100.0);
                    let progress = p.sub(a.p).dot(direction);
                    assert!(
                        progress >= previous - 1e-10,
                        "course reverses day {day} segment {}..{} sample {n}",
                        a.t,
                        b.t
                    );
                    previous = progress;
                }
            }
        }
    }
    #[test]
    fn arrivals_follow_the_encounter_tangent_without_a_last_minute_hook() {
        for day in DAYS {
            let bodies = solar_bodies_at(0.0, day);
            let plan = Plan::build(day);
            for (i, body) in BODIES.iter().enumerate().skip(1) {
                let arrival = start(i);
                let entry = tangent(&bodies, *body, 0.0);
                for offset in [0.6, 0.3, 0.1, 0.02] {
                    let t = arrival - offset;
                    let velocity = plan.path.at(t + 0.001).sub(plan.path.at(t - 0.001)).unit();
                    assert!(
                        velocity.dot(entry) > 0.95,
                        "arrival hook day {day} body {body} offset {offset}: {}",
                        velocity.dot(entry)
                    );
                }
            }
        }
    }
    #[test]
    fn visible_arrivals_are_steadily_framed_without_camera_hunting() {
        for day in DAYS {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for (i, body) in BODIES.iter().copied().enumerate().skip(1) {
                let approach = if moon_parent(body) == Some(BODIES[i - 1]) && transit(i - 1) <= 20.0
                {
                    7.0
                } else {
                    3.0
                };
                for n in 0..=((approach + 3.0) * 50.0) as usize {
                    let t = start(i) - approach + n as f64 / 50.0;
                    let cam = plan.camera(t);
                    if bodies[body].radius / cam.eye.sub(bodies[body].p).length() < 0.006 {
                        continue;
                    }
                    let (x, y, _) = cam
                        .view(bodies[body].p, 1280.0, 800.0)
                        .expect("arriving subject");
                    assert!(
                        (x - 640.0).abs() < 45.0 && (y - 400.0).abs() < 30.0,
                        "camera hunts at {t}, body {body}, day {day}: {x},{y}"
                    );
                }
            }
        }
    }
    #[test]
    fn final_braking_decreases_continuously_and_matches_the_flyby_speed() {
        for day in DAYS {
            let plan = Plan::build(day);
            for (i, body) in BODIES.iter().copied().enumerate().skip(1) {
                let arrival = start(i);
                let speed = |t| {
                    plan.path
                        .at(t + 0.001)
                        .sub(plan.path.at(t - 0.001))
                        .length()
                        / 0.002
                };
                let mut previous = speed(arrival - 3.0);
                for n in 1..=150 {
                    let now = speed(arrival - 3.0 + n as f64 / 50.0);
                    assert!(
                        now < previous * 1.015,
                        "speed surge at body {body} day {day}"
                    );
                    previous = now;
                }
                assert!(
                    (speed(arrival - 0.02) / speed(arrival + 0.02) - 1.0).abs() < 0.05,
                    "arrival speed reset at body {body} day {day}"
                );
            }
        }
    }
    #[test]
    fn resolved_planet_approaches_keep_the_destination_in_frame() {
        for day in DAYS {
            let plan = Plan::build(day);
            let bodies = solar_bodies_at(0.0, day);
            for i in 0..BODIES.len() - 1 {
                let next = BODIES[i + 1];
                if next >= 8 {
                    continue;
                }
                let departure = start(i) + viewing(BODIES[i]);
                for n in 65..=100 {
                    let t = departure + transit(i) * n as f64 / 100.0;
                    let cam = plan.camera(t);
                    let (x, y, _) = cam
                        .view(bodies[next].p, 1280.0, 800.0)
                        .expect("destination ahead");
                    assert!(
                        (80.0..1200.0).contains(&x) && (50.0..750.0).contains(&y),
                        "late aim correction {day} body {next} time {t}: {x},{y}"
                    );
                }
            }
        }
    }
    #[test]
    fn labels_enable_only_the_arrived_system() {
        for (i, body) in BODIES.iter().copied().enumerate() {
            assert_eq!(
                system(start(i) + 1.0),
                Some(moon_parent(body).unwrap_or(body))
            );
            if i > 0 && body < 8 {
                for n in 1..20 {
                    let t = start(i) - transit(i - 1) * n as f64 / 20.0;
                    assert_ne!(system(t), Some(body));
                }
            }
        }
    }
    #[test]
    fn all_bodies_remain_centered_and_resolved() {
        let day = DAYS[1];
        let plan = Plan::build(day);
        let bodies = solar_bodies_at(0.0, day);
        for (i, body) in BODIES.iter().copied().enumerate() {
            let t = start(i) + viewing(body) * 0.5;
            let cam = plan.camera(t);
            let (x, y, depth) = cam
                .view(bodies[body].p, 1280.0, 800.0)
                .expect("subject visible");
            assert!(
                (x - 640.0).abs()
                    < if body == 9 {
                        450.0
                    } else if moon_parent(body).is_some() {
                        320.0
                    } else {
                        200.0
                    },
                "framing body {body} x={x} y={y}"
            );
            {
                assert!((y - 400.0).abs() < 130.0);
                assert!(800.0 * 0.95 * bodies[body].radius / depth > 20.0);
            }
        }
    }
}
