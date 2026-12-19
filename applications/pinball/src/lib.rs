pub mod audio;
pub mod table;
pub mod view;
use audio::AudioCue;
use rapier3d::prelude::*;
use table::*;

pub const DT: f32 = 1. / 240.;
pub const RADIUS: f32 = 12.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Ready,
    Free,
    Spiral(u32),
    Queued(u32),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    launch: bool,
    exiting_vortex: bool,
    anchor: Vector<f32>,
    dwell: u32,
    sling_ready: u32,
    stroke: u32,
    // Keep one impulse through a multi-step tip contact.
    follow: Option<(usize, Vector<f32>)>,
}

#[derive(Default)]
pub struct Rules {
    pub score: u64,
    pub sounds: Vec<(AudioCue, f32)>,
    flash: [u32; JETS.len()],
    pads: [u32; PADS.len()],
    slings: [u32; 3],
    hits: u32,
    burst: u32,
    notice: u32,
    message: &'static str,
    launch_save: u32,
    saved: bool,
    searches: u32,
}
impl Rules {
    fn award(&mut self, n: u64, cue: AudioCue, message: &'static str) {
        self.score += n;
        self.sounds.push((cue, 0.));
        if !message.is_empty() {
            self.notice = 250;
            self.message = message;
        }
    }
    fn tick(&mut self) {
        for n in self
            .flash
            .iter_mut()
            .chain(&mut self.slings)
            .chain(&mut self.pads)
            .chain([&mut self.notice, &mut self.launch_save, &mut self.burst])
        {
            *n = n.saturating_sub(1);
        }
    }
}
pub struct Rig {
    pipeline: PhysicsPipeline,
    islands: IslandManager,
    broad: BroadPhaseMultiSap,
    narrow: NarrowPhase,
    bodies: RigidBodySet,
    shapes: ColliderSet,
    joints: ImpulseJointSet,
    multi: MultibodyJointSet,
    ccd: CCDSolver,

    bats: [RigidBodyHandle; 3],
    balls: Vec<Ball>,
    pub rules: Rules,
    pub turn: u8,
    pub ticks: u32,
    pub pressed: [bool; 2],
    pub pull: Option<f32>,
    last_nudge: u32,
}
impl Default for Rig {
    fn default() -> Self {
        let mut shapes = ColliderSet::new();
        table::build(&mut shapes);
        let mut bodies = RigidBodySet::new();
        let bats = std::array::from_fn(|i| {
            let id = bodies
                .insert(RigidBodyBuilder::kinematic_position_based().position(blade(i, REST)));
            shapes.insert_with_parent(
                shape(
                    ColliderBuilder::capsule_x(BAT / 2., 8.5)
                        .friction(0.62)
                        .restitution(0.52),
                    Part::Blade,
                ),
                id,
                &mut bodies,
            );
            id
        });

        let mut g = Self {
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad: BroadPhaseMultiSap::new(),
            narrow: NarrowPhase::new(),
            bodies,
            shapes,
            joints: ImpulseJointSet::new(),
            multi: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            bats,
            balls: vec![],
            rules: Rules::default(),
            ticks: 0,
            turn: 1,
            pressed: [false; 2],
            pull: None,
            last_nudge: 0,
        };
        g.serve();
        g
    }
}

const SPIN_TICKS: u32 = 180;
const RELEASE_DELAY: u32 = 72;
fn vortex_center() -> Vector<f32> {
    let (x, z) = VORTEX;
    vector![x, floor(x, z) + RADIUS, z]
}
const REST: f32 = 0.48;
// Both right-hand bats share one button.
fn control(i: usize) -> usize {
    usize::from(i != 0)
}
fn pivot(i: usize) -> (f32, f32) {
    if i == 2 {
        return (551., 424.5);
    }
    (mirror(160., i), HINGE)
}
fn blade(i: usize, a: f32) -> Isometry<f32> {
    let sign = if i == 0 { 1. } else { -1. };
    let (x, z) = pivot(i);
    Isometry::new(
        vector![
            x + sign * BAT * 0.5 * libm::cosf(a),
            floor(x, z) + 12.,
            z + BAT * 0.5 * libm::sinf(a)
        ],
        vector![0., -sign * a, 0.],
    )
}
fn horizontal(p: Vector<f32>, xz: (f32, f32)) -> f32 {
    libm::hypotf(p.x - xz.0, p.z - xz.1)
}
impl Rig {
    fn spawn(&mut self, pos: Vector<f32>, v: Vector<f32>, state: Hold) {
        let id = self.bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(pos)
                .linvel(v)
                .ccd_enabled(true)
                .angular_damping(0.68)
                .linear_damping(0.14)
                .can_sleep(false)
                .enabled(state == Hold::Free),
        );
        self.shapes.insert_with_parent(
            shape(
                ColliderBuilder::ball(RADIUS)
                    .density(0.00000785)
                    .restitution(0.28)
                    .friction(0.26),
                Part::Ball,
            ),
            id,
            &mut self.bodies,
        );
        self.balls.push(Ball {
            id,
            state,
            sling_ready: 0,
            stroke: 0,
            follow: None,
            anchor: pos,
            dwell: 0,
            launch: state == Hold::Ready,
            exiting_vortex: false,
        });
    }
    fn serve(&mut self) {
        self.rules.hits = 0;
        self.spawn(vector![SHOOTER, RADIUS, 980.], Vector::zeros(), Hold::Ready);
    }
    pub fn positions(&self) -> impl Iterator<Item = Vector<f32>> + '_ {
        self.balls.iter().map(|b| *self.bodies[b.id].translation())
    }
    pub fn at_rest(&self) -> bool {
        self.bats
            .iter()
            .all(|&id| (self.bodies[id].rotation().angle() - REST).abs() < 0.001)
    }
    pub fn ready(&self) -> bool {
        self.balls.iter().any(|b| b.state == Hold::Ready)
    }
    pub fn over(&self) -> bool {
        self.balls.is_empty()
    }
    pub fn flip(&mut self, side: usize) {
        self.pressed[side] = true;
    }
    pub fn charge(&mut self) {
        if self.ready() {
            self.pull.get_or_insert(0.);
        }
    }
    pub fn release(&mut self) {
        if let Some(power) = self.pull.take()
            && let Some(b) = self.balls.iter_mut().find(|b| b.state == Hold::Ready)
        {
            b.state = Hold::Free;
            let body = &mut self.bodies[b.id];
            body.set_enabled(true);
            body.set_linvel(vector![0., 0., -900. - 2700. * power.powf(0.38)], true);
            if !self.rules.saved {
                self.rules.launch_save = 240 * 7;
            }
            self.rules.sounds.push((AudioCue::Launch, 1.));
        }
    }
    pub fn nudge(&mut self) {
        if self.ticks - self.last_nudge < 120 {
            return;
        }
        self.last_nudge = self.ticks;
        for b in &self.balls {
            if b.state == Hold::Free {
                let body = &mut self.bodies[b.id];
                let sign = if body.translation().x < 280. { 1. } else { -1. };
                body.set_linvel(*body.linvel() + vector![sign * 240., 0., -290.], true);
            }
        }
    }
    fn actuate(&mut self) {
        for (i, &id) in self.bats.iter().enumerate() {
            let body = &mut self.bodies[id];
            let a = body.rotation().scaled_axis().y * if i == 0 { -1. } else { 1. };

            let next = if self.pressed[control(i)] {
                (a - 0.072).max(-0.55)
            } else {
                (a + 0.044).min(REST)
            };
            if i < 2 && a > REST - 0.001 && self.pressed[control(i)] {
                self.rules
                    .sounds
                    .push((AudioCue::Flipper, if i == 0 { -1. } else { 1. }));
            }

            body.set_next_kinematic_position(blade(i, next));
        }
    }
    // A capture replaces the single ball with two. Disarm until one drains.
    fn vortex(&mut self) {
        if self.balls.len() != 1 {
            return;
        }
        let b = &mut self.balls[0];
        let body = &mut self.bodies[b.id];
        match b.state {
            Hold::Free
                if !b.launch
                    && !b.exiting_vortex
                    && horizontal(*body.translation(), VORTEX) < 43. =>
            {
                b.anchor = *body.translation();
                b.state = Hold::Spiral(0);
                body.set_enabled(false);
                self.rules.sounds.push((AudioCue::Servo, 0.8));
            }
            Hold::Spiral(n) if n < SPIN_TICKS => {
                let t = (n + 1) as f32 / SPIN_TICKS as f32;
                let dx = b.anchor.x - VORTEX.0;
                let dz = b.anchor.z - VORTEX.1;
                let a = libm::atan2f(dz, dx) + std::f32::consts::TAU * (t + t * t);
                let radius = libm::hypotf(dx, dz) * (1. - t);
                let x = VORTEX.0 + radius * libm::cosf(a);
                let z = VORTEX.1 + radius * libm::sinf(a);
                body.set_translation(vector![x, floor(x, z) + RADIUS * (1. - t * t), z], true);
                b.state = Hold::Spiral(n + 1);
            }
            Hold::Spiral(_) => {
                b.state = Hold::Free;
                body.set_enabled(true);
                body.set_translation(vortex_center(), true);
                body.set_linvel(vector![-525., 0., -270.], true);
                body.set_angvel(Vector::zeros(), true);
                b.follow = None;
                b.stroke = 0;
                b.dwell = 0;
                b.sling_ready = 0;
                b.anchor = *body.translation();
                self.spawn(
                    vortex_center(),
                    Vector::zeros(),
                    Hold::Queued(RELEASE_DELAY),
                );
                self.rules.award(25000, AudioCue::Multiball, "MULTIBALL");
            }
            _ => (),
        }
    }
    pub fn step(&mut self) {
        if self.over() {
            return;
        }
        self.vortex();
        self.ticks += 1;
        if let Some(p) = self.pull.as_mut() {
            *p = (*p + DT).min(1.);
        }
        self.rules.tick();
        self.actuate();
        self.pipeline.step(
            &vector![0., -9740., 1030.],
            &IntegrationParameters {
                dt: DT,
                length_unit: 1000.,
                // Keep the deck seam below a quarter millimetre so slow
                // balls roll cleanly off the raised playfield.
                normalized_allowed_linear_error: 0.00025,
                normalized_prediction_distance: 0.0007,
                max_ccd_substeps: 4,
                ..Default::default()
            },
            &mut self.islands,
            &mut self.broad,
            &mut self.narrow,
            &mut self.bodies,
            &mut self.shapes,
            &mut self.joints,
            &mut self.multi,
            &mut self.ccd,
            None,
            &(),
            &(),
        );

        let r = &mut self.rules;
        for i in (0..self.balls.len()).rev() {
            let b = &mut self.balls[i];
            let body = &mut self.bodies[b.id];
            let pos = *body.translation();
            match b.state {
                Hold::Queued(0..=1) => {
                    b.state = Hold::Free;
                    b.exiting_vortex = true;
                    body.set_enabled(true);
                    body.set_linvel(vector![-180., 0., 0.], true);
                    r.sounds.push((AudioCue::Kicker, 0.8));
                    continue;
                }
                Hold::Queued(n) => {
                    b.state = Hold::Queued(n - 1);
                    continue;
                }
                Hold::Ready | Hold::Spiral(_) => continue,
                Hold::Free => (),
            }
            if b.exiting_vortex && horizontal(pos, VORTEX) > 43. {
                b.exiting_vortex = false;
            }
            if pos.z > APRON || pos.y < -30. {
                self.bodies.remove(
                    b.id,
                    &mut self.islands,
                    &mut self.shapes,
                    &mut self.joints,
                    &mut self.multi,
                    true,
                );
                self.balls.swap_remove(i);
                r.sounds.push((AudioCue::Drain, 0.));
                continue;
            }
            if b.launch && pos.z < GATE {
                b.launch = false;

                r.award(500, AudioCue::Switch, "IN PLAY");
            }
            if !b.launch && pos.x > WALL && pos.z >= GATE - RADIUS && body.linvel().z > 0. {
                body.set_linvel(vector![-850., 0., -140.], true);
                r.sounds.push((AudioCue::Switch, 1.));
            }
            if b.launch && pos.z > 980. && body.linvel().z > 0. {
                body.set_translation(vector![SHOOTER, RADIUS, 980.], true);
                body.set_enabled(false);
                body.set_angvel(Vector::zeros(), true);
                b.state = Hold::Ready;
                continue;
            }

            let cradle = (0..self.bats.len())
                .any(|i| self.pressed[control(i)] && horizontal(pos, pivot(i)) < BAT + 20.);
            if cradle || (pos - b.anchor).norm_squared() > 35. * 35. {
                b.dwell = 0;
                b.anchor = pos;
            } else {
                b.dwell += 1;
                if b.dwell >= 420 {
                    let side = if pos.x < 280. { 1. } else { -1. };
                    let dx = if r.searches.is_multiple_of(2) {
                        side * 410.
                    } else {
                        -side * 380.
                    };
                    body.set_linvel(vector![dx, 40., -630.], true);

                    #[cfg(test)]
                    eprintln!("stuck {pos:?}");
                    r.searches += 1;
                    b.dwell = 0;
                    r.sounds.push((AudioCue::Kicker, 0.));
                }
            }
            let h = body.colliders()[0];
            let mut follow = None;
            for pair in self
                .narrow
                .contact_pairs_with(h)
                .filter(|p| p.has_any_active_contact)
            {
                let collider = if pair.collider1 == h {
                    pair.collider2
                } else {
                    pair.collider1
                };
                let Some(hit) = self.shapes.get(collider) else {
                    continue;
                };
                let kind = part(hit);
                match kind {
                    Part::Pad(j) if r.pads[j] == 0 && !b.launch => {
                        let phase =
                            libm::sinf((self.ticks % 197) as f32 * std::f32::consts::TAU / 197.);
                        let (vx, vz) = match j {
                            0 => (1030., 70. + phase * 580.),
                            1 => (-780. + phase * 480., 920.),
                            2 => (740., -950.),
                            3 => (-720., -880.),
                            4 => (610., -970.),
                            _ => (-610., -970.),
                        };
                        body.set_linvel(vector![vx, 0., vz], true);
                        r.pads[j] = 65;
                        r.award(200, AudioCue::Kicker, "");
                    }
                    Part::Blade => {
                        let i = self
                            .bats
                            .iter()
                            .position(|id| Some(*id) == hit.parent())
                            .unwrap();
                        // A stationary raised rubber absorbs rolling energy during a catch.
                        if self.pressed[control(i)]
                            && hit.position().rotation.angle() > 0.549
                            && pos.z < pivot(i).1
                            && horizontal(pos, pivot(i)) < BAT
                        {
                            let v = *body.linvel();
                            if horizontal(pos, pivot(i)) < 30.
                                || mirror(pos.x, control(i)) > mirror(pivot(i).0, control(i))
                                    && v.x * (if i == 0 { 1. } else { -1. }) > 0.
                            {
                                body.set_linvel(v * 0.86, true);
                                body.set_angvel(*body.angvel() * 0.86, true);
                            }
                        }
                        if self.ticks < b.stroke {
                            if let Some((index, v)) = b.follow
                                && index == i
                                && self.pressed[control(i)]
                            {
                                body.set_linvel(v, true);
                                body.set_angvel(Vector::zeros(), true);
                                follow = b.follow;
                            }
                            continue;
                        }

                        if self.pressed[control(i)]
                            && -hit.position().rotation.scaled_axis().y
                                * (if i == 0 { 1. } else { -1. })
                                > -0.54
                        {
                            let sign = if i == 0 { 1. } else { -1. };
                            let reach = (horizontal(pos, pivot(i)) / BAT).clamp(0., 1.);
                            let angle = if i == 2 {
                                0.12 + 0.33 * reach
                            } else {
                                1.13 * reach - 0.70
                            };
                            body.set_angvel(Vector::zeros(), true);
                            let power = 1970. + 280. * reach;
                            body.set_linvel(
                                vector![
                                    sign * angle.sin() * power,
                                    body.linvel().y.clamp(-60., 60.),
                                    -power * angle.cos()
                                ],
                                true,
                            );
                            follow = Some((i, *body.linvel()));
                            b.stroke = self.ticks + 26;
                        }
                    }
                    Part::Jet(j) if r.flash[j] == 0 || (j == REBOUND_JET && r.flash[j] < 30) => {
                        let (x, z) = JETS[j];
                        let dir = vector![pos.x - x, 0., pos.z - z]
                            .try_normalize(0.01)
                            .unwrap_or(Vector::z());
                        let v = *body.linvel();
                        let kick = if j == REBOUND_JET {
                            1050.
                        } else if z < START {
                            540.
                        } else {
                            750.
                        } + (self.ticks.wrapping_mul(2654435761) >> 25) as f32;
                        // Break radial ping-pong against the concentric pocket wall.
                        let mut outgoing = v + dir * (kick - v.dot(&dir)).max(0.);
                        if j == REBOUND_JET {
                            let tangent = vector![-dir.z, 0., dir.x];
                            outgoing += tangent * (210. - outgoing.dot(&tangent)).max(0.);
                        }
                        body.set_linvel(outgoing, true);
                        r.hits += 1;
                        r.flash[j] = 42;
                        r.award(350, AudioCue::Bumper, "");
                        r.sounds.last_mut().unwrap().1 = x / 280. - 1.;
                        if r.hits.is_multiple_of(5) {
                            r.burst = 144;
                            r.award(5000, AudioCue::Shield, "5 POPS +5K");
                        }
                    }
                    Part::Sling(2)
                        if self.ticks >= b.sling_ready && pair.total_impulse_magnitude() > 1. =>
                    {
                        b.sling_ready = self.ticks + 60;
                        r.slings[2] = 48;
                        let v = body.linvel();
                        let speed = (v.norm() * 0.28 + 1100.).min(1650.);
                        let dir = vector![-0.80 + v.x * 0.00012, 0., -1.].normalize();
                        body.set_linvel(dir * speed, true);
                        r.award(200, AudioCue::Kicker, "");
                    }
                    Part::Sling(side @ 0..=1)
                        if self.ticks >= b.sling_ready && pair.total_impulse_magnitude() > 10. =>
                    {
                        b.sling_ready = self.ticks + 104;
                        r.slings[side] = 48;
                        let dx = if side == 0 { 390. } else { -390. };
                        body.set_linvel(*body.linvel() + vector![dx, 0., -250.], true);
                        r.award(150, AudioCue::Kicker, "");
                    }
                    _ => (),
                }
            }
            b.follow = follow;
            if !b.launch && body.linvel().norm() > 2430. {
                body.set_linvel(body.linvel().normalize() * 2430., true);
            }
        }

        if self.balls.is_empty() {
            let r = &mut self.rules;
            if r.launch_save > 0 {
                r.launch_save = 0;
                r.saved = true;
                r.award(0, AudioCue::Shield, "SHOOT AGAIN");
                self.serve();
            } else if self.turn < 3 {
                self.turn += 1;
                r.saved = false;
                self.serve();
            }
        }
    }
}
#[cfg(test)]
mod tests;
