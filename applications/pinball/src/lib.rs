pub mod audio;
pub mod table;
pub mod view;
use audio::AudioCue;
use rapier3d::prelude::*;
use table::*;

pub const DT: f32 = 1. / 240.;
pub const RADIUS: f32 = 12.;
const COUNT: u32 = 432;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Ready,
    Free,
    Mine(u32),
    Satellite(u32),
    Turret(u32),
    Coil(u32, bool),
}
enum Switch {
    Roll(usize),
    Signal(usize),
    Bull,
    Return(usize),
    Spinner(usize),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    cooldown: u32,
    sling_ready: u32,
    anchor: Vector<f32>,
    dwell: u32,
    launch: bool,
    on_mesa: bool,
    switches: u16,
    previous_z: f32,
}
#[derive(Default)]
pub struct Rules {
    pub score: u64,
    pub rolls: u8,
    pub signals: u8,
    pub bull_flash: u32,
    pub contacts: u8,
    pub satellite: bool,
    pub reactor: bool,
    reserves: u32,
    pub drive: u32,
    pub turbine: u32,
    pub returns: u8,
    pub spinner: [u32; 2],
    pub oil: u32,
    pub stars: u8,
    pub pads: u8,
    pub captures: u32,
    pub shield: u32,
    pub overdrive: u32,
    pub linked: bool,
    pub jackpot: bool,
    pub flash: [u32; 6],
    pub message: &'static str,
    pub notice: u32,
    pub sounds: Vec<AudioCue>,
}
impl Rules {
    pub fn multiplier(&self) -> u64 {
        (if self.pads == 3 { 2 } else { 1 }) * (if self.overdrive > 0 { 2 } else { 1 })
    }
    fn award(&mut self, n: u64, cue: AudioCue, msg: &'static str) {
        self.score += n * self.multiplier();
        self.sounds.push(cue);
        if !msg.is_empty() {
            self.message = msg;
            self.notice = 360;
        }
    }
    pub fn armed(&self) -> bool {
        self.satellite && self.pads == 3 && self.oil > 0 && !self.reactor
    }
    fn link(&mut self) {
        if self.linked && self.pads == 3 && !self.jackpot {
            self.overdrive = 20 * 240;
            self.jackpot = true;
            self.award(0, AudioCue::PowerUp, "BEACON OVERDRIVE");
        }
    }
    fn tick(&mut self) {
        for n in self.flash.iter_mut().chain([
            &mut self.notice,
            &mut self.overdrive,
            &mut self.bull_flash,
            &mut self.drive,
            &mut self.turbine,
        ]) {
            *n = n.saturating_sub(1);
        }
        self.shield = self.shield.saturating_sub(1);
    }
    fn star(&mut self, i: usize) {
        if self.stars & (1 << i) != 0 {
            return;
        }
        self.stars |= 1 << i;
        self.award(750, AudioCue::Switch, "BEACON");
        if self.stars == 7 {
            self.shield = 8 * 240;
            self.award(5000, AudioCue::Shield, "MESA OPEN + SAVE");
        }
    }
    fn pad(&mut self, i: usize) {
        if self.pads & (1 << i) != 0 {
            return;
        }
        self.pads |= 1 << i;
        self.award(1500, AudioCue::Switch, "MESA SWITCH");
        if self.pads == 3 {
            self.award(2500, AudioCue::Skylink, "HIGH MESA  2×");
            self.link();
        }
    }
    fn capture(&mut self) {
        self.captures += 1;
        self.linked = true;
        self.award(5000, AudioCue::Servo, "ACCELERATOR");
        self.link();
    }
    fn mine(&mut self) {
        self.oil += 1;
        self.sounds.push(AudioCue::Servo);
        if self.overdrive > 0 && self.reactor {
            self.award(50000, AudioCue::Multiball, "MINE JACKPOT");
            self.overdrive = 0;
        } else {
            self.award(2500, AudioCue::Kicker, "OIL STRIKE");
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
    left_down: bool,
    rollback: bool,
    targets: [ColliderHandle; 6],
    locks: [ColliderHandle; 2],
    post: ColliderHandle,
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
                .insert(RigidBodyBuilder::kinematic_position_based().position(blade(i, rest(i))));
            shapes.insert_with_parent(
                shape(
                    ColliderBuilder::capsule_x(length(i) / 2., 8.5)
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
            let (x, z, tag) = if i < 3 {
                (STARS[i], MESA_GATE, Part::Star(i))
            } else {
                let (x, z) = CONTACTS[i - 3];
                (x, z, Part::Contact(i - 3))
            };
            shapes.insert(shape(
                ColliderBuilder::cuboid(14.9, 12., 3.)
                    .translation(vector![x, 12., z])
                    .restitution(0.65),
                tag,
            ))
        });
        // A backing shutter keeps a partial bank from admitting the ball.
        let locks = [(80., MESA_GATE), (274., CONTACTS[0].1)].map(|(x, z)| {
            shapes.insert(shape(
                ColliderBuilder::cuboid(45., 10., 2.).translation(vector![x, 10., z - 6.]),
                Part::Post,
            ))
        });
        let post = shapes.insert(shape(
            ColliderBuilder::cylinder(16., 11.)
                .translation(vector![200., 16., 665.])
                .enabled(false)
                .restitution(0.8),
            Part::Post,
        ));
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
            left_down: false,
            rollback: false,
            targets,
            locks,
            post,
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
fn length(i: usize) -> f32 {
    if i == 2 { UPPER_LENGTH } else { BAT }
}
fn rest(i: usize) -> f32 {
    if i == 2 { UPPER_REST } else { REST }
}
fn blade(i: usize, a: f32) -> Isometry<f32> {
    let sign = if i == 0 { 1. } else { -1. };
    let (x, z) = if i == 2 { UPPER } else { (PIVOTS[i], HINGE) };
    Isometry::new(
        vector![
            x + sign * length(i) * 0.5 * libm::cosf(a),
            12.,
            z + length(i) * 0.5 * libm::sinf(a)
        ],
        vector![0., -sign * a, 0.],
    )
}
fn horizontal(p: Vector<f32>, xz: (f32, f32)) -> f32 {
    libm::hypotf(p.x - xz.0, p.z - xz.1)
}
// The sweep used by the barrel and the actual release is the same fixed-tick function.
fn aim(tick: u32) -> Vector<f32> {
    let t = 0.5
        - 0.5
            * libm::cosf(
                (tick % SWEEP_PERIOD) as f32 * std::f32::consts::TAU / SWEEP_PERIOD as f32,
            );
    let a = SWEEP.0 + (SWEEP.1 - SWEEP.0) * t;
    vector![libm::sinf(a), 0., libm::cosf(a)]
}
fn roll_out(body: &mut RigidBody, origin: Vector<f32>, v: Vector<f32>) {
    body.set_translation(origin, true);
    body.set_linvel(v, true);
    body.set_angvel(Vector::y().cross(&v) / RADIUS, true);
    body.set_enabled(true);
}
impl Rig {
    fn aiming(&self) -> bool {
        self.balls
            .iter()
            .any(|b| matches!(b.state,Hold::Turret(t) if t>=LOAD_TICKS))
    }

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
            anchor: pos,
            dwell: 0,
            launch: state == Hold::Ready,
            on_mesa: pos.y > MESA,
            switches: 0,
            previous_z: pos.z,
        });
    }
    fn serve(&mut self) {
        self.spawn(vector![SHOOTER, RADIUS, 565.], Vector::zeros(), Hold::Ready);
    }
    pub fn positions(&self) -> impl Iterator<Item = Vector<f32>> + '_ {
        self.balls.iter().map(|b| *self.bodies[b.id].translation())
    }
    pub fn at_rest(&self) -> bool {
        self.bats
            .iter()
            .enumerate()
            .all(|(i, &id)| (self.bodies[id].rotation().angle() - rest(i)).abs() < 0.001)
    }
    pub fn ready(&self) -> bool {
        self.balls.iter().any(|b| b.state == Hold::Ready)
    }
    pub fn countdown(&self) -> Option<u32> {
        self.balls.iter().find_map(|b| {
            if let Hold::Coil(n, _) = b.state {
                Some(n.div_ceil(144))
            } else {
                None
            }
        })
    }
    pub fn over(&self) -> bool {
        self.balls.is_empty() && self.rules.reserves == 0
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
            body.set_linvel(vector![0., 0., -720. - 1940. * power], true);
            self.rules.sounds.push(AudioCue::Launch);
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
                let sign = if body.translation().x < 200. { 1. } else { -1. };
                body.set_linvel(*body.linvel() + vector![sign * 240., 0., -290.], true);
            }
        }
    }
    fn actuate(&mut self) {
        for (i, &id) in self.bats.iter().enumerate() {
            let body = &mut self.bodies[id];
            let a = body.rotation().scaled_axis().y * if i == 0 { -1. } else { 1. };
            let next = if self.pressed[i.min(1)] {
                (a - 0.098).max(if i == 2 { UPPER_FIRE } else { RAISED })
            } else {
                (a + 0.044).min(rest(i))
            };
            if i < 2 && a > REST - 0.001 && self.pressed[i.min(1)] {
                self.rules.sounds.push(AudioCue::Flipper);
            }
            body.set_next_kinematic_position(blade(i, next));
        }
        // The Satellite return can send a ball downhill behind the still
        // locked Mesa bank. Retract it until the whole ball has cleared.
        let returning = self.balls.iter().any(|ball| {
            let body = &self.bodies[ball.id];
            let p = body.translation();
            ball.state == Hold::Free
                && p.x > 20.
                && p.x < 82.
                && (320.0..354.0).contains(&p.z)
                && body.linvel().z > 0.
        });
        let occupied = self
            .positions()
            .any(|p| p.x < 146. && (318.0..396.).contains(&p.z));
        self.rollback = self.rules.stars != 7 && (returning || self.rollback && occupied);
        for (i, &h) in self.targets.iter().enumerate() {
            let bits = if i < 3 {
                self.rules.stars
            } else {
                self.rules.contacts
            };
            self.shapes[h].set_enabled(!(i < 3 && self.rollback) && bits & (1 << (i % 3)) == 0);
        }
        self.shapes[self.locks[0]].set_enabled(self.rules.stars != 7 && !self.rollback);
        self.shapes[self.locks[1]].set_enabled(self.rules.contacts != 7);
        self.shapes[self.post].set_enabled(self.rules.shield > 0);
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
            &vector![0., -9740., 1170.],
            &IntegrationParameters {
                dt: DT,
                length_unit: 1000.,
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
        let fire = self.pressed[0] && !self.left_down;
        self.left_down = self.pressed[0];
        let mut bonus = false;
        let mut ports = 0;
        for b in &self.balls {
            if b.state == Hold::Free {
                let p = *self.bodies[b.id].translation();
                if horizontal(p, DISH_EXIT) < 26. {
                    ports |= 4;
                }
                if p.y < 40. {
                    if horizontal(p, OIL_EXIT) < 2. * RADIUS + 2. {
                        ports |= 1;
                    }
                    if (p - (vector![TURRET.0, RADIUS, TURRET.1] + aim(self.ticks) * BARREL)).norm()
                        < 2. * RADIUS + 2.
                    {
                        ports |= 2;
                    }
                }
            }
        }
        for i in (0..self.balls.len()).rev() {
            let b = &mut self.balls[i];
            let body = &mut self.bodies[b.id];
            let pos = *body.translation();
            match b.state {
                Hold::Ready => continue,
                Hold::Turret(t) => {
                    let pivot = vector![TURRET.0, RADIUS, TURRET.1];
                    let dir = aim(self.ticks);
                    if t < LOAD_TICKS {
                        body.set_translation(
                            pivot + Vector::y() * MESA * (1. - t as f32 / LOAD_TICKS as f32),
                            false,
                        );
                    } else if (fire || t >= AIM_TICKS) && ports & 2 == 0 {
                        ports |= 2;
                        roll_out(body, pivot + dir * BARREL, dir * SHOT_SPEED);
                        b.state = Hold::Free;
                        b.dwell = 0;
                        self.rules.sounds.push(AudioCue::Kicker);
                        continue;
                    }
                    b.state = Hold::Turret(t + 1);
                    continue;
                }
                Hold::Satellite(t) => {
                    if t < 144 || ports & 4 != 0 {
                        let k = (t as f32 / 144.).min(1.);
                        body.set_translation(
                            vector![
                                SATELLITE.0 + (DISH_EXIT.0 - SATELLITE.0) * k,
                                -35.,
                                SATELLITE.1 + (DISH_EXIT.1 - SATELLITE.1) * k
                            ],
                            false,
                        );
                        b.state = Hold::Satellite(t + 1);
                    } else {
                        ports |= 4;
                        roll_out(
                            body,
                            vector![DISH_EXIT.0, MESA + RADIUS, DISH_EXIT.1],
                            vector![120., 0., 420.],
                        );
                        b.state = Hold::Free;
                        b.on_mesa = true;
                        b.dwell = 0;
                        self.rules.sounds.push(AudioCue::Skylink);
                    }
                    continue;
                }
                Hold::Mine(t) => {
                    if t < TRANSFER {
                        body.set_translation(vector![MINE.0, -35., MINE.1], false);
                    } else if t < TRANSFER + LIFT_TICKS {
                        let phase = (t - TRANSFER) as f32 / LIFT_TICKS as f32;
                        let height = RADIUS + 60. * libm::sinf(phase * std::f32::consts::PI);
                        body.set_translation(vector![LIFT.0, height, LIFT.1], false);
                    } else if t < TRANSFER + LIFT_TICKS + GUIDE_TICKS {
                        let (x, z) =
                            oil_guide((t - TRANSFER - LIFT_TICKS) as f32 / GUIDE_TICKS as f32);
                        body.set_translation(vector![x, RADIUS, z], false);
                    } else if ports & 1 == 0 {
                        ports |= 1;
                        roll_out(
                            body,
                            vector![OIL_EXIT.0, RADIUS, OIL_EXIT.1],
                            vector![OIL_SPEED.0, 0., OIL_SPEED.1],
                        );
                        b.state = Hold::Free;
                        b.dwell = 0;
                        self.rules.sounds.push(AudioCue::Kicker);
                        continue;
                    }
                    b.state = Hold::Mine(t + 1);
                    continue;
                }
                Hold::Coil(n, extra) => {
                    if n > 1 {
                        if extra && pos.z > REACTOR.1 {
                            let k = ((COUNT - n) as f32 / 90.).min(1.);
                            body.set_translation(
                                vector![
                                    COIL.0 + (REACTOR.0 - COIL.0) * k,
                                    RADIUS,
                                    COIL.1 + (REACTOR.1 - COIL.1) * k
                                ],
                                false,
                            );
                        }
                        match n {
                            420 => self.rules.sounds.push(AudioCue::Three),
                            276 => self.rules.sounds.push(AudioCue::Two),
                            132 => self.rules.sounds.push(AudioCue::One),
                            _ => (),
                        }
                        b.state = Hold::Coil(n - 1, extra);
                        continue;
                    }
                    bonus |= extra;
                    b.state = Hold::Free;
                    b.cooldown = 96;
                    body.set_enabled(true);
                    if extra {
                        body.set_linvel(vector![0., 0., 860.], true);
                        self.rules.overdrive = 4800;
                    } else {
                        body.set_linvel(vector![-1040., 0., 930.], true);
                    }
                    self.rules.sounds.push(AudioCue::Kicker);
                    continue;
                }
                Hold::Free => (),
            }
            if b.launch && pos.x < 398. {
                if pos.z < -100. {
                    self.rules.award(750, AudioCue::Switch, "ORBIT");
                }
                b.launch = false;
            }
            if b.launch && pos.z > 565. && body.linvel().z > 0. {
                body.set_translation(vector![SHOOTER, RADIUS, 565.], true);
                body.set_angvel(Vector::zeros(), true);
                body.set_linvel(Vector::zeros(), true);
                body.set_enabled(false);
                b.state = Hold::Ready;
                continue;
            }
            if pos.z > 703. || pos.y < -30. {
                self.bodies.remove(
                    b.id,
                    &mut self.islands,
                    &mut self.shapes,
                    &mut self.joints,
                    &mut self.multi,
                    true,
                );
                self.balls.swap_remove(i);
                continue;
            }
            b.cooldown = b.cooldown.saturating_sub(1);
            // A driven roller only grips a ball crossing into the incline.
            // Damp sideways slip and let the guides steer the shot.
            let velocity = *body.linvel();
            if pos.x < 74.
                && pos.z <= DRIVE_Z
                && b.previous_z > DRIVE_Z
                && velocity.z < -90.
                && pos.y < 27.
            {
                let speed = (-velocity.z).max(DRIVE_SPEED);
                body.set_linvel(
                    vector![velocity.x * 0.45, speed * MESA / 162., -speed],
                    true,
                );
                self.rules.drive = 72;
                self.rules.award(250, AudioCue::Servo, "MESA EXPRESS");
            }
            if pos.y > MESA && pos.x < 236. && pos.z < 154. {
                b.on_mesa = true;
            }
            if b.on_mesa && pos.z >= 154. {
                b.on_mesa = false;
                if pos.x > 74. && pos.x < 236. {
                    body.set_enabled(false);
                    body.set_linvel(Vector::zeros(), false);
                    body.set_angvel(Vector::zeros(), false);
                    b.state = Hold::Turret(0);
                    self.rules.award(1000, AudioCue::Servo, "MESA CANNON");
                    continue;
                }
            }
            let mut switches = 0;
            let sensors = ROLLS
                .into_iter()
                .enumerate()
                .map(|(j, p)| (Switch::Roll(j), p))
                .chain(
                    SIGNALS
                        .into_iter()
                        .enumerate()
                        .map(|(j, p)| (Switch::Signal(j), p)),
                )
                .chain([(Switch::Bull, BULL)])
                .chain(
                    RETURNS
                        .into_iter()
                        .enumerate()
                        .map(|(j, p)| (Switch::Return(j), p)),
                )
                .chain(
                    SPINNERS
                        .into_iter()
                        .enumerate()
                        .map(|(j, p)| (Switch::Spinner(j), p)),
                );
            for (i, (device, pad)) in sensors.enumerate() {
                let reach = if matches!(device, Switch::Spinner(_)) {
                    23.
                } else {
                    14.
                };
                if pos.y >= 28. || horizontal(pos, pad) >= reach {
                    continue;
                }
                switches |= 1 << i;
                if b.switches & (1 << i) != 0 {
                    continue;
                }
                match device {
                    Switch::Spinner(j) => {
                        self.rules.spinner[j] = self.ticks;
                        self.rules.award(750, AudioCue::Switch, "SPINNER");
                    }
                    Switch::Return(j) => {
                        self.rules.returns |= 1 << j;
                        if self.rules.returns == 3 {
                            self.rules.returns = 0;
                            self.rules.award(4000, AudioCue::PowerUp, "ROUND TRIP");
                        }
                    }
                    Switch::Bull => {
                        let lit = self.rules.signals == 7;
                        self.rules.bull_flash = 84;
                        if lit {
                            self.rules.signals = 0;
                        }
                        self.rules.award(
                            if lit { 15000 } else { 500 },
                            if lit {
                                AudioCue::PowerUp
                            } else {
                                AudioCue::Switch
                            },
                            if lit { "DEAD CENTER" } else { "BULLSEYE" },
                        );
                    }
                    Switch::Signal(j) => {
                        let bit = 1 << j;
                        if self.rules.signals & bit == 0 {
                            self.rules.signals |= bit;
                            self.rules.award(
                                500,
                                AudioCue::Switch,
                                if self.rules.signals == 7 {
                                    "BULLSEYE LIT"
                                } else {
                                    ""
                                },
                            );
                        }
                    }
                    Switch::Roll(j) => {
                        self.rules.rolls |= 1 << j;
                        self.rules.award(250, AudioCue::Switch, "");
                        if self.rules.rolls == 7 {
                            self.rules.rolls = 0;
                            self.rules.award(5000, AudioCue::PowerUp, "LANE SWEEP");
                        }
                    }
                }
            }
            b.switches = switches;
            if pos.y > MESA - 2. {
                for (j, pad) in PADS.into_iter().enumerate() {
                    if horizontal(pos, pad) < 23. {
                        self.rules.pad(j);
                    }
                }
            }
            if b.cooldown == 0 && pos.y < 28. {
                // The downhill side of the orbit curls into a blind pocket.
                // A tangential kicker sends the ball back over the curved lip.
                if horizontal(pos, TURBINE) < 34. && self.rules.turbine == 0 {
                    body.set_linvel(vector![-840., 0., -445.], true);
                    self.rules.turbine = 54;
                    self.rules.award(1250, AudioCue::Kicker, "TURBINE");
                }
                if (SATELLITE.0 - 12.0..=SATELLITE.0).contains(&pos.x)
                    && (pos.z - SATELLITE.1).abs() <= 13.
                    && velocity.x < -410.
                    && velocity.x.abs() > velocity.z.abs() * 2.
                {
                    self.rules.satellite = true;
                    self.rules.award(12500, AudioCue::Skylink, "SATELLITE LINK");
                    b.state = Hold::Satellite(0);
                    body.set_enabled(false);
                    continue;
                }
                let reactor_shot = self.rules.armed()
                    && (249.0..=289.0).contains(&pos.x)
                    && pos.z < 0.
                    && velocity.z < 0.;
                let coil = horizontal(pos, COIL) < 26. || reactor_shot;
                if coil || (self.rules.contacts == 7 && horizontal(pos, MINE) < 21.) {
                    if coil {
                        self.rules.capture();
                        let extra = self.rules.armed();
                        if extra {
                            self.rules.reactor = true;
                            self.rules.award(10000, AudioCue::PowerUp, "REACTOR ONLINE");
                        }
                        b.state = Hold::Coil(COUNT, extra);
                    } else {
                        self.rules.mine();
                        b.state = Hold::Mine(0);
                    }
                    let (x, z) = if reactor_shot {
                        REACTOR
                    } else if coil {
                        COIL
                    } else {
                        MINE
                    };
                    body.set_translation(vector![x, RADIUS, z], true);
                    body.set_angvel(Vector::zeros(), true);
                    body.set_linvel(Vector::zeros(), true);
                    body.set_enabled(false);
                    continue;
                }
            }
            // Ball search only nudges unclaimed balls. Leave a held catch,
            // timed save or device lock entirely under its normal rules.
            let cradle = pos.z > 525. && self.pressed[usize::from(pos.x > 200.)];
            let protected = self.rules.shield > 0 && pos.z > 600.;
            if cradle || protected || (pos - b.anchor).norm_squared() > 32. * 32. {
                b.anchor = pos;
                b.dwell = 0;
            } else {
                b.dwell += 1;
                if b.dwell >= 600 {
                    b.dwell = 0;
                    let dx = if pos.x < 200. { 215. } else { -215. };
                    let dz = if pos.z < 100. { 135. } else { -190. };
                    body.set_linvel(*body.linvel() + vector![dx, 0., dz], true);
                    self.rules.award(0, AudioCue::Switch, "BALL SEARCH");
                }
            }
            let ball = body.colliders()[0];
            for pair in self
                .narrow
                .contact_pairs_with(ball)
                .filter(|p| p.has_any_active_contact)
            {
                let h = if pair.collider1 == ball {
                    pair.collider2
                } else {
                    pair.collider1
                };
                // Rapier retains contacts until the next step, even if a second ball just drained.
                let Some(other) = self.shapes.get(h) else {
                    continue;
                };
                match part(other) {
                    Part::Contact(j)
                        if pair.total_impulse_magnitude() > 1.
                            && self.rules.contacts & (1 << j) == 0 =>
                    {
                        self.rules.contacts |= 1 << j;
                        self.rules.award(1000, AudioCue::Switch, "RELAY");
                        if self.rules.contacts == 7 {
                            self.rules.award(7500, AudioCue::PowerUp, "MINE OPEN");
                        }
                    }
                    Part::Star(j) if pair.total_impulse_magnitude() > 1. => self.rules.star(j),
                    Part::Jet(j) if self.rules.flash[j] == 0 => {
                        let (x, _, z) = JETS[j];
                        let dir = vector![pos.x - x, 0., pos.z - z]
                            .try_normalize(0.001)
                            .unwrap_or(Vector::z());
                        // Deterministic coil spread keeps input replays reproducible.
                        let spread = (self.ticks.wrapping_mul(2654435761) >> 24) as f32 / 255.;
                        let power = (if j < 3 { 545. } else { 860. }) * (0.94 + 0.12 * spread);
                        let v = *body.linvel();
                        body.set_linvel(v + dir * (power - v.dot(&dir)).max(0.), true);
                        self.rules.flash[j] = 48;
                        self.rules.award(1000, AudioCue::Bumper, "");
                    }
                    Part::Sling
                        if self.ticks >= b.sling_ready
                            && pos.z < 537.
                            && pair.total_impulse_magnitude() > 12. =>
                    {
                        b.sling_ready = self.ticks + 48;
                        let dx = if pos.x < 200. { 380. } else { -380. };
                        body.set_linvel(*body.linvel() + vector![dx, 0., -270.], true);
                        self.rules.award(250, AudioCue::Switch, "");
                    }
                    _ => (),
                }
            }
        }
        if bonus {
            self.rules.reserves = 73;
            self.rules.award(10000, AudioCue::Multiball, "MULTIBALL");
        }
        if self.rules.reserves > 0 {
            if matches!(self.rules.reserves, 73 | 1) && self.balls.len() < 3 {
                let x = if self.rules.reserves == 73 {
                    115.
                } else {
                    183.
                };
                if self.positions().any(|p| horizontal(p, (x, -62.)) < 27.) {
                    return;
                }
                self.spawn(
                    vector![x, MESA + RADIUS, -62.],
                    vector![0., 0., 430.],
                    Hold::Free,
                );
            }
            self.rules.reserves -= 1;
        }
        if self.balls.is_empty() && self.rules.reserves == 0 {
            let r = &mut self.rules;
            *r = Rules {
                score: r.score,
                // Station keys belong to the game. A drain only clears timed awards.
                captures: r.captures,
                contacts: r.contacts,
                stars: r.stars,
                pads: r.pads,
                satellite: r.satellite,
                oil: r.oil,
                reactor: r.reactor,
                linked: r.linked,
                jackpot: r.jackpot,
                ..Default::default()
            };
            r.sounds.push(AudioCue::Drain);
            if self.turn < 3 {
                self.turn += 1;
                self.serve();
            }
        }
    }
}
#[cfg(test)]
mod tests;
