pub mod audio;
pub mod table;
pub mod view;
use audio::AudioCue;
use rapier3d::prelude::*;
use table::*;

const BOWL_PULL: f32 = 0.65;
pub const DT: f32 = 1. / 240.;
pub const RADIUS: f32 = 12.;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Ready,
    Free,

    Vault(u32),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    launch: bool,
    anchor: Vector<f32>,
    dwell: u32,
    previous_z: f32,
    orbit: Option<usize>,
    cooldown: u32,
    sling_ready: u32,
    stroke: u32,
    // Keep one impulse through a multi-step tip contact.
    follow: Option<(usize, Vector<f32>)>,
}

// Half-width 30 mm. Rates are revolutions per second. Keep fractional
// travel across impacts so the rendered vane and its switch stay in sync.
#[derive(Default, Clone, Copy)]
struct Spinner {
    phase: f32,
    rate: f32,
    travel: f32,
}
impl Spinner {
    fn strike(&mut self, speed: f32) {
        self.rate = (self.rate - speed * 0.007).clamp(-15., 15.);
    }
    fn step(&mut self) -> bool {
        let delta = self.rate * DT;
        self.phase = (self.phase + delta).rem_euclid(1.);
        self.rate *= 0.993;
        if self.rate.abs() < 0.12 {
            self.rate = 0.;
        }
        self.travel += delta.abs();
        if self.travel >= 1. {
            self.travel -= 1.;
            true
        } else {
            false
        }
    }
}

#[derive(Default)]
pub struct Rules {
    pub score: u64,
    pub sounds: Vec<(AudioCue, f32)>,
    flash: [u32; JETS.len()],
    slings: [u32; 2],
    rotor: Spinner,
    turns: u32,
    hits: u32,
    bank: u8,
    boost: u32,
    combo: u32,
    last_loop: Option<usize>,
    divert: Option<usize>,
    diversions: u32,
    combos: u32,
    notice: u32,
    message: &'static str,
    routes: [u32; 2],
    wells: u32,
    collections: u32,
    launch_save: u32,
    saved: bool,
    searches: u32,
    reset: bool,
}
impl Rules {
    fn prize(&self) -> u64 {
        25000 << self.boost
    }
    fn award(&mut self, n: u64, cue: AudioCue, message: &'static str) {
        self.score += n;
        self.sounds.push((cue, 0.));
        if !message.is_empty() {
            self.notice = 250;
            self.message = message;
        }
    }
    fn link(&mut self) {
        self.last_loop = None;
        if self.combo > 0 {
            self.combo = 0;
            self.combos += 1;
            self.award(15000, AudioCue::Shield, "COMBO +15K");
        }
    }
    fn raise(&mut self) {
        self.boost = (self.boost + 1).min(3);
    }
    fn tick(&mut self) {
        for n in self.flash.iter_mut().chain(&mut self.slings).chain([
            &mut self.combo,
            &mut self.notice,
            &mut self.launch_save,
        ]) {
            *n = n.saturating_sub(1);
        }
        if self.rotor.step() {
            self.turns += 1;
            self.award(250, AudioCue::Ratchet, "");
            if self.turns.is_multiple_of(6) {
                self.raise();
                self.award(2500, AudioCue::PowerUp, "SPIN BONUS");
            }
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
    bats: [RigidBodyHandle; 2],
    gate: [ColliderHandle; 3],
    door: ColliderHandle,
    targets: [ColliderHandle; BANK.len()],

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

        let targets = std::array::from_fn(|i| {
            let (x, z) = BANK[i];
            shapes.insert(shape(
                ColliderBuilder::cuboid(20., 16., 5.)
                    .translation(vector![x, 16., z])
                    .restitution(0.6),
                Part::Target(i),
            ))
        });
        let door = shapes.insert(shape(
            ColliderBuilder::cuboid(66., 22., 4.)
                .translation(vector![280., 18., 500.])
                .restitution(0.7),
            Part::Wall,
        ));
        let gate = [None, Some(0), Some(1)].map(|side| {
            let mut c = rail(diverter(side), Part::Wall);
            c.set_enabled(side.is_none());
            shapes.insert(c)
        });
        let mut g = Self {
            gate,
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
            door,
            targets,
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

const REST: f32 = 0.48;
fn pivot(i: usize) -> (f32, f32) {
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
            cooldown: 0,
            sling_ready: 0,
            stroke: 0,
            follow: None,
            anchor: pos,
            dwell: 0,
            launch: state == Hold::Ready,
            previous_z: pos.z,
            orbit: None,
        });
    }
    fn serve(&mut self) {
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
            self.rules.divert = (power < BOWL_PULL).then_some(1);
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

            let next = if self.pressed[i] {
                (a - 0.072).max(-0.55)
            } else {
                (a + 0.044).min(REST)
            };
            if a > REST - 0.001 && self.pressed[i] {
                self.rules
                    .sounds
                    .push((AudioCue::Flipper, if i == 0 { -1. } else { 1. }));
            }

            body.set_next_kinematic_position(blade(i, next));
        }
        if self.rules.reset && self.positions().all(|p| p.z > 590.) {
            self.rules.bank = 0;
            self.rules.reset = false;
        }
        for (h, side) in self.gate.into_iter().zip([None, Some(0), Some(1)]) {
            self.shapes[h].set_enabled(self.rules.divert == side);
        }
        self.shapes[self.door].set_enabled(self.rules.bank != 7);
        for (i, h) in self.targets.iter().enumerate() {
            self.shapes[*h].set_enabled(self.rules.bank & (1 << i) == 0);
        }
    }
    pub fn step(&mut self) {
        if self.over() {
            return;
        }
        self.ticks += 1;
        if let Some(p) = self.pull.as_mut() {
            *p = (*p + DT).min(1.);
        }
        self.rules.tick();
        self.actuate();
        for b in &mut self.balls {
            b.previous_z = self.bodies[b.id].translation().z;
        }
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
                Hold::Ready => continue,
                Hold::Vault(n) => {
                    if n > 1 {
                        b.state = Hold::Vault(n - 1);
                        continue;
                    }
                    b.state = Hold::Free;
                    body.set_enabled(true);
                    let dx = if pos.x > 350. { -102. } else { -196. };
                    body.set_angvel(Vector::zeros(), true);
                    body.set_linvel(vector![dx, 0., 820.], true);
                    b.cooldown = self.ticks + 100;
                    r.sounds.push((AudioCue::Kicker, 0.));
                    continue;
                }
                Hold::Free => (),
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
                body.set_linvel(vector![-260., 0., -500.], true);
                r.sounds.push((AudioCue::Switch, 1.));
            }
            if b.launch && pos.z > 980. && body.linvel().z > 0. {
                body.set_translation(vector![SHOOTER, RADIUS, 980.], true);
                body.set_enabled(false);
                body.set_angvel(Vector::zeros(), true);
                b.state = Hold::Ready;
                r.divert = None;
                continue;
            }

            if !b.launch && pos.x < WALL {
                let up = |z| pos.z < z && b.previous_z >= z;
                let down = |z| pos.z >= z && b.previous_z < z;
                let side = usize::from(pos.x > 280.);
                let edge = mirror(pos.x, side);
                // Powered rollers at the crown keep a slow ball moving through the bend.
                if r.divert.is_none() && pos.z < 70. && body.linvel().x.abs() < 650. {
                    let sign = if b.orbit == Some(0) { 1. } else { -1. };
                    body.set_linvel(vector![sign * 1150., 0., 0.], true);
                }
                // Accelerator at the orbit entrance, after the divider.
                if up(420.) && edge < 90. {
                    b.orbit = Some(side);
                    if r.last_loop == Some(side) {
                        r.divert = Some(side);
                        r.last_loop = None;
                        r.combo = 0;
                        r.sounds.push((AudioCue::Servo, 0.));
                    }
                    // Retain the shot's angle and speed through the accelerator.
                    let v = *body.linvel();
                    body.set_linvel(
                        vector![
                            v.x * 0.35 + (mirror(24., side) - pos.x) * 3.,
                            v.y,
                            -(v.z.abs() + 720.).clamp(1710., 2380.)
                        ],
                        true,
                    );
                }
                if r.divert.is_some() && pos.z < 140. && pos.z > 100. && edge > 180. {
                    r.divert = None;
                    b.orbit = None;
                    r.diversions += 1;
                    r.award(500, AudioCue::Switch, "BUMPERS");
                }
                if down(425.) && edge < 90. {
                    let entry = b.orbit.take();
                    r.divert = None;
                    if entry == Some(1 - side) {
                        r.routes[1 - side] += 1;
                        r.raise();
                        r.award(5000, AudioCue::Skylink, "ORBIT");
                        r.link();
                        r.last_loop = entry;
                        r.combo = 240 * 8;
                    }
                    let v = *body.linvel();
                    let speed = if entry.is_some() {
                        (v.z * 0.6).clamp(440., 930.)
                    } else {
                        605.
                    };
                    let dx = (mirror(75., side) - pos.x) * 2.45;
                    let spin = if entry.is_some() { 0.22 } else { 0. };
                    body.set_angvel(*body.angvel() * spin, true);
                    body.set_linvel(vector![dx + v.x * spin * 0.22, 0., speed], true);
                }
                if up(SPINNER.1) && (pos.x - SPINNER.0).abs() < 51. {
                    r.rotor.strike(body.linvel().z);
                    r.link();
                }
                if self.ticks > b.cooldown && body.linvel().z < 0. {
                    let vault = r.bank == 7 && !r.reset && horizontal(pos, VAULT) < 34.;
                    if vault || horizontal(pos, WELL) < 35. {
                        if vault {
                            r.collections += 1;
                            r.award(r.prize(), AudioCue::Multiball, "VAULT PAID");
                            r.boost = 0;
                            r.reset = true;
                        } else {
                            r.wells += 1;
                            r.raise();
                            r.award(3500, AudioCue::Servo, "KICKOUT");
                        }
                        r.link();
                        body.set_enabled(false);
                        b.state = Hold::Vault(100);
                        continue;
                    }
                }
            }
            let cradle = (0..self.bats.len())
                .any(|i| self.pressed[i] && horizontal(pos, pivot(i)) < BAT + 20.);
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
                    Part::Blade => {
                        let i = self
                            .bats
                            .iter()
                            .position(|id| Some(*id) == hit.parent())
                            .unwrap();
                        // A stationary raised rubber absorbs rolling energy during a catch.
                        if self.pressed[i]
                            && hit.position().rotation.angle() > 0.549
                            && pos.z < HINGE
                            && horizontal(pos, pivot(i)) < BAT
                        {
                            let v = *body.linvel();
                            if horizontal(pos, pivot(i)) < 30.
                                || mirror(pos.x, i) > 160.
                                    && v.x * (if i == 0 { 1. } else { -1. }) > 0.
                            {
                                body.set_linvel(v * 0.86, true);
                                body.set_angvel(*body.angvel() * 0.86, true);
                            }
                        }
                        if self.ticks < b.stroke {
                            if let Some((index, v)) = b.follow
                                && index == i
                                && self.pressed[i]
                            {
                                body.set_linvel(v, true);
                                body.set_angvel(Vector::zeros(), true);
                                follow = b.follow;
                            }
                            continue;
                        }

                        if self.pressed[i]
                            && -hit.position().rotation.scaled_axis().y
                                * (if i == 0 { 1. } else { -1. })
                                > -0.54
                        {
                            let sign = if i == 0 { 1. } else { -1. };
                            let reach = (horizontal(pos, pivot(i)) / BAT).clamp(0., 1.);
                            let angle = 1.13 * reach - 0.70;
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
                    Part::Jet(j) if r.flash[j] == 0 => {
                        let (x, z) = JETS[j];
                        let dir = vector![pos.x - x, 0., pos.z - z]
                            .try_normalize(0.01)
                            .unwrap_or(Vector::z());
                        let v = *body.linvel();
                        let kick = if z < START { 540. } else { 750. }
                            + (self.ticks.wrapping_mul(2654435761) >> 25) as f32;
                        body.set_linvel(v + dir * (kick - v.dot(&dir)).max(0.), true);
                        r.hits += 1;
                        r.flash[j] = 42;
                        r.award(350, AudioCue::Bumper, "");
                        r.sounds.last_mut().unwrap().1 = x / 280. - 1.;
                    }
                    Part::Target(j)
                        if r.bank & (1 << j) == 0 && pos.z > 530. && self.ticks >= b.cooldown =>
                    {
                        b.cooldown = self.ticks + 24;
                        let dx = if j == 0 || (j == 1 && pos.x < 280.) {
                            -155.
                        } else {
                            155.
                        };
                        body.set_linvel(vector![dx, 0., 705.], true);
                        body.set_angvel(Vector::zeros(), true);
                        r.bank |= 1 << j;
                        r.award(
                            2500,
                            AudioCue::Switch,
                            if r.bank == 7 { "VAULT OPEN" } else { "DROP" },
                        );
                        r.link();
                    }
                    Part::Sling(side)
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
            r.combo = 0;
            r.last_loop = None;
            r.divert = None;
            if r.launch_save > 0 {
                r.launch_save = 0;
                r.saved = true;
                r.award(0, AudioCue::Shield, "SHOOT AGAIN");
                self.serve();
            } else if self.turn < 3 {
                self.turn += 1;
                r.saved = false;
                r.boost = 0;
                self.serve();
            }
        }
    }
}
#[cfg(test)]
mod tests;
