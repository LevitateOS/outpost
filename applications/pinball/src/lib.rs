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
    Locked(u32),
    Vault(u32),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    launch: bool,
    anchor: Vector<f32>,
    dwell: u32,
    previous_z: f32,
    descending: bool,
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
#[derive(Default, Clone, Copy, Debug, PartialEq)]
enum Mission {
    #[default]
    Breach,
    Rescue,
    FinishBreach,
    FinishRescue,
    Super,
}
#[derive(Default)]
pub struct Rules {
    rotors: [Spinner; SPINNERS.len()],
    turns: u32,
    rush: u32,
    pub score: u64,
    pub sounds: Vec<(AudioCue, f32)>,
    flash: [u32; JETS.len()],
    kick_spent: [bool; 2],
    kick_flash: [u32; 2],
    slings: [u32; 2],
    bank: u8,
    mission: Mission,
    rescue_hits: u8,
    extra: bool,
    extra_earned: bool,
    finals: u32,
    bricks: u8,
    rebuild: bool,
    collections: u32,
    rails: [u32; 2],
    rollover: [u32; 3],
    gate: u32,
    eye: u32,
    eye_hits: u32,
    falls: u32,
    charge: u8,
    level: u8,
    combo: u32,
    shield: u32,
    notice: u32,
    message: &'static str,
    party: u32,
    queued: u32,
    launch_save: u32,
    saved: bool,
    locks: u32,
    jackpots: u32,
    multis: u32,
    routes: [u32; 2],
    hits: u32,
    searches: u32,
    last_route: usize,
    route_lamps: [u32; 2],
    upper_hits: [u32; 2],
    returns: [u32; 2],
    reset: u32,
}
impl Rules {
    fn multiplier(&self) -> u64 {
        (1 + u64::from(self.level.min(4))) * if self.rush > 0 { 2 } else { 1 }
    }
    fn award(&mut self, n: u64, cue: AudioCue, message: &'static str) {
        self.score += n * self.multiplier();
        self.sounds.push((cue, 0.));
        if !message.is_empty() {
            self.notice = 230;
            self.message = message;
        }
    }
    fn energy(&mut self, n: u8) {
        let old = self.charge;
        self.charge = (old + n).min(6);
        if old < 6 && self.charge == 6 {
            self.award(2000, AudioCue::PowerUp, "LOCK READY");
            self.party = 160;
        }
    }
    fn boost(&mut self) {
        self.level = (self.level + 1).min(4);
        self.party = 192;
        self.award(3000, AudioCue::Shield, "BOOST + SAVE");
        self.shield = 240 * 10;
    }
    fn breach(&self) -> bool {
        matches!(self.mission, Mission::Breach | Mission::FinishBreach)
    }
    fn rescue_lit(&self) -> bool {
        matches!(self.mission, Mission::Rescue | Mission::FinishRescue)
            && self.rescue_hits.count_ones() >= 2
    }
    fn prize(&self) -> u64 {
        if !self.breach() || self.rebuild {
            return 0;
        }
        match self.bricks.count_ones() {
            0..=2 => 0,
            3 => 25000,
            4 => 50000,
            5 => 80000,
            6 => 120000,
            _ => 200000,
        }
    }
    fn route(&mut self, side: usize, multi: bool) {
        self.routes[side] += 1;
        if multi {
            self.jackpots += 1;
            self.award(25000, AudioCue::Shield, "JACKPOT");
            self.party = 192;
        } else if self.combo > 0 && self.last_route != side {
            self.award(10000, AudioCue::Skylink, "CROSS COMBO");
            self.level = (self.level + 1).min(4);
        } else {
            self.award(
                2500,
                AudioCue::Servo,
                if side == 0 { "RAMP" } else { "VAULT" },
            );
        }
        self.last_route = side;
        self.combo = 240 * 12;
        self.energy(3);
        if side == 1 && self.prize() > 0 && !self.rebuild {
            self.award(self.prize(), AudioCue::Skylink, "VAULT COLLECTED");
            self.mission = if self.mission == Mission::Breach {
                Mission::FinishRescue
            } else {
                Mission::Super
            };
            self.collections += 1;
            self.rebuild = true;
            self.party = 240;
            self.shield = 2400;
            self.level = (self.level + 1).min(4);
        } else if side == 0 && self.rescue_lit() {
            self.rescue_hits = 0;
            self.mission = if self.mission == Mission::Rescue {
                Mission::FinishBreach
            } else {
                Mission::Super
            };
            if self.extra_earned {
                self.award(100000, AudioCue::PowerUp, "RESCUE BONUS");
            } else {
                self.extra = true;
                self.extra_earned = true;
                self.award(25000, AudioCue::PowerUp, "EXTRA BALL");
            }
            self.party = 240;
        }
    }
    fn side_drop(&mut self, j: usize) {
        if matches!(self.mission, Mission::Rescue | Mission::FinishRescue) && !self.rescue_lit() {
            self.rescue_hits |= 1 << j;
            if self.rescue_lit() {
                self.award(0, AudioCue::PowerUp, "LEFT RAMP LIT");
            }
        }
    }
    fn super_shot(&mut self) {
        if self.mission == Mission::Super {
            self.award(500000, AudioCue::Skylink, "SUPER JACKPOT");
            self.finals += 1;
            self.party = 480;
            self.shield = 2400;
            self.mission = Mission::Breach;
            self.rebuild = true;
        }
    }
    fn tick(&mut self) {
        self.rush = self.rush.saturating_sub(1);
        for (i, (x, _)) in SPINNERS.into_iter().enumerate() {
            if self.rotors[i].step() {
                self.turns += 1;
                self.score += 150 * self.multiplier();
                self.sounds.push((AudioCue::Ratchet, x / 280. - 1.));
                if self.turns.is_multiple_of(8) {
                    self.rush = 12 * 240;
                    self.party = 240;
                    self.award(1000, AudioCue::Signal, "SPIN RUSH");
                }
            }
        }
        for t in self
            .flash
            .iter_mut()
            .chain(&mut self.kick_flash)
            .chain(&mut self.rails)
            .chain(&mut self.rollover)
            .chain([&mut self.eye, &mut self.gate])
            .chain(&mut self.slings)
            .chain(&mut self.returns)
            .chain(&mut self.route_lamps)
            .chain([
                &mut self.combo,
                &mut self.shield,
                &mut self.notice,
                &mut self.party,
                &mut self.launch_save,
            ])
        {
            *t = t.saturating_sub(1);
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
    bats: [RigidBodyHandle; 5],
    targets: [ColliderHandle; BANK.len() + BRICKS.len()],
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
                        .friction(if i >= 2 { 0.09 } else { 0.62 })
                        .restitution(if upper(i) { 0.05 } else { 0.52 }),
                    Part::Blade,
                ),
                id,
                &mut bodies,
            );
            id
        });

        let targets = std::array::from_fn(|i| {
            if i >= BANK.len() {
                let (x, z) = BRICKS[i - BANK.len()];
                return shapes.insert(shape(
                    ColliderBuilder::cuboid(19., 15., 6.)
                        .translation(vector![x, HEIGHT + 15., z])
                        .restitution(0.92),
                    Part::Target(i),
                ));
            }
            shapes.insert(shape(
                ColliderBuilder::cuboid(14.5, 15., 4.)
                    .translation(vector![BANK[i].0, 15., BANK[i].1])
                    .rotation(vector![0., -0.715, 0.])
                    .restitution(0.65),
                Part::Target(i),
            ))
        });
        let post = shapes.insert(shape(
            ColliderBuilder::cylinder(16., 11.)
                .translation(vector![280., 16., 1055.])
                .enabled(false)
                .restitution(0.8),
            Part::Save,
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
            targets,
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

// Bottom pair, raised left, mid-right, raised right.
const CONTROLS: [usize; 5] = [0, 1, 0, 1, 1];
fn upper(i: usize) -> bool {
    matches!(i, 2 | 4)
}
fn length(i: usize) -> f32 {
    if i >= 2 { 91. } else { BAT }
}
fn rest(i: usize) -> f32 {
    match i {
        2 | 4 => 0.31,
        3 => 0.57,
        _ => 0.48,
    }
}
fn pivot(i: usize) -> (f32, f32) {
    [
        (160., HINGE),
        (400., HINGE),
        (135., UPPER),
        (548., SIDE),
        (425., UPPER),
    ][i]
}
fn blade(i: usize, a: f32) -> Isometry<f32> {
    let sign = if CONTROLS[i] == 0 { 1. } else { -1. };
    let (x, z) = pivot(i);
    Isometry::new(
        vector![
            x + sign * length(i) * 0.5 * libm::cosf(a),
            floor(x, z) + 12.,
            z + length(i) * 0.5 * libm::sinf(a)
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
            descending: false,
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
            .enumerate()
            .all(|(i, &id)| (self.bodies[id].rotation().angle() - rest(i)).abs() < 0.001)
    }
    pub fn ready(&self) -> bool {
        self.balls.iter().any(|b| b.state == Hold::Ready)
    }
    pub fn over(&self) -> bool {
        self.balls.is_empty() && self.rules.queued == 0
    }
    pub fn flip(&mut self, side: usize) {
        if self.ready() && matches!(self.rules.mission, Mission::Breach | Mission::Rescue) {
            self.rules.mission = if side == 0 {
                Mission::Breach
            } else {
                Mission::Rescue
            };
        }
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
            let a = body.rotation().scaled_axis().y * if CONTROLS[i] == 0 { -1. } else { 1. };
            // The raised and side bats have a backing wall. Let their
            // return springs yield if a ball rolls underneath an open bat.
            let mut next = if self.pressed[CONTROLS[i]] {
                (a - if upper(i) { 0.068 } else { 0.125 }).max(if i >= 2 { -0.22 } else { -0.55 })
            } else {
                (a + 0.044).min(rest(i))
            };
            if i < 2 && a > rest(i) - 0.001 && self.pressed[CONTROLS[i]] {
                self.rules
                    .sounds
                    .push((AudioCue::Flipper, if CONTROLS[i] == 0 { -1. } else { 1. }));
            }
            if i >= 2 && next > a {
                let (x, z) = pivot(i);
                let sign = if i == 2 { 1. } else { -1. };
                for ball in &self.balls {
                    let p = self.bodies[ball.id].translation();
                    let dx = (p.x - x) * sign;
                    let dz = p.z - z;
                    if dx > 0.
                        && dx.hypot(dz) < length(i) + 18.
                        && dz > a.tan() * dx
                        && dz * next.cos() - dx * next.sin() < 21.
                    {
                        next = a;
                    }
                }
            }
            self.bodies[id].set_next_kinematic_position(blade(i, next));
        }

        if self.rules.rebuild
            && self
                .positions()
                .all(|p| BRICKS.iter().all(|&a| horizontal(p, a) > 36.))
        {
            self.rules.bricks = 0;
            self.rules.rebuild = false;
        }
        let down = u16::from(self.rules.bank) | (u16::from(self.rules.bricks) << BANK.len());
        for (i, h) in self.targets.iter().enumerate() {
            self.shapes[*h].set_enabled(down & (1 << i) == 0);
        }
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
            &vector![0., -9740., 1290.],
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
        let mut locked = self
            .balls
            .iter()
            .any(|b| matches!(b.state, Hold::Locked(_)));
        let multi = self.balls.len() > 1 || self.rules.queued > 0;
        let r = &mut self.rules;
        if r.reset > 0
            && (r.reset > 1
                || self.balls.iter().all(|b| {
                    BANK.iter()
                        .all(|&center| horizontal(*self.bodies[b.id].translation(), center) > 34.)
                }))
        {
            r.reset -= 1;
            if r.reset == 0 {
                r.bank = 0;
            }
        }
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
                    body.set_linvel(vector![-720., 0., 870.], true);
                    b.cooldown = self.ticks + 96;
                    r.sounds.push((AudioCue::Kicker, 0.8));
                    continue;
                }
                Hold::Locked(t) => {
                    if t > 1 {
                        b.state = Hold::Locked(t - 1);
                        continue;
                    }
                    body.set_enabled(true);
                    let dir = if self.ticks.is_multiple_of(2) {
                        1.
                    } else {
                        -1.
                    };
                    body.set_linvel(vector![dir * 530., 0., -1260.], true);
                    b.state = Hold::Free;
                    b.cooldown = self.ticks + 144;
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
            // One-way shooter flap. Each ball crossing from below is
            // admitted independently, including during multiball.
            if b.launch && pos.z < GATE {
                b.launch = false;
                r.gate = 40;
                r.award(500, AudioCue::Switch, "ORBIT");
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
                continue;
            }
            if pos.x < WALL && !b.launch {
                let side = usize::from(pos.x > 280.);
                let edge = mirror(pos.x, side);
                let crossing = |z: f32| pos.z < z && b.previous_z >= z;
                for (i, (x, z)) in SPINNERS.into_iter().enumerate() {
                    if (pos.x - x).abs() <= spinner_width(i) && (pos.z < z) != (b.previous_z < z) {
                        r.rotors[i].strike(body.linvel().z);
                    }
                }
                if edge < 45. && pos.z >= 859. && b.previous_z < 859. && !r.kick_spent[side] {
                    r.kick_spent[side] = true;
                    r.kick_flash[side] = 84;
                    let sign = if side == 0 { 1. } else { -1. };
                    body.set_linvel(vector![sign * 95., 0., -1320.], true);
                    body.set_angvel(vector![-110., 0., -sign * 8.], true);
                    r.award(750, AudioCue::Kicker, "KICKBACK");
                }
                // Powered inlane rollers keep the ball moving around the
                // tight bend, ending before the cradle on each blade.
                if (57.0..132.).contains(&edge)
                    && (901.0..952.).contains(&pos.z)
                    && body.linvel().norm() < 290.
                    && pos.z > 890. + (edge - 80.) * 0.45
                {
                    let x = if side == 0 { 1. } else { -1. };
                    body.set_linvel(vector![x * 278., 0., 168.], true);
                    body.set_angvel(vector![14., 0., -x * 23.2], true);
                    r.returns[side] = 60;
                }
                // Powered entrance rollers turn a shot inside the funnel
                // onto the left incline. Balls below the rubber stay in play.
                if pos.x < ENTRY.0 && crossing(ENTRY.1) && body.linvel().z < -270. {
                    let dx = (24. - pos.x) * 11.7;
                    body.set_linvel(vector![dx, 0., -960.], true);
                    body.set_angvel(vector![-80., 0., -dx / RADIUS], true);
                }
                if pos.x < 48. && crossing(561.) {
                    let mut v = *body.linvel();
                    v.z = v.z.min(-1460.);
                    v.x *= 0.22;
                    body.set_linvel(v, true);
                    r.sounds.push((AudioCue::Servo, pos.x / 280. - 1.));
                    r.route_lamps[side] = 156;
                }
                if pos.x < 48. && crossing(290.) {
                    r.route(side, multi);
                }
                // Recessed saucer opposite the ramp. A switch inside
                // the arch fires the ball back towards the center jets.
                if self.ticks > b.cooldown && horizontal(pos, VAULT) < 26. && body.linvel().z < 0. {
                    b.state = Hold::Vault(48);
                    body.set_translation(
                        vector![VAULT.0, RADIUS + vault_floor(VAULT.1), VAULT.1],
                        true,
                    );
                    body.set_enabled(false);
                    r.route(1, multi);
                    r.route_lamps[1] = 156;
                    continue;
                }
                if (48.0..99.).contains(&edge) && pos.z >= 877. && b.previous_z < 877. {
                    r.returns[side] = 120;
                    r.award(300, AudioCue::Switch, "");
                    r.energy(1);
                }
                // Two balls can arch across the outlane entrance. Pulse the
                // outside ball uphill to let the one against the post through.
                if multi
                    && b.dwell >= 60
                    && edge < 22.
                    && (RETURN[0].1 - 36.0..RETURN[0].1).contains(&pos.z)
                    && body.linvel().norm() < 120.
                {
                    let dx = if side == 0 { 135. } else { -135. };
                    body.set_linvel(vector![dx, 0., -465.], true);
                    body.set_angvel(vector![-39., 0., -dx / RADIUS], true);
                    r.kick_flash[side] = 48;
                    r.sounds.push((AudioCue::Kicker, pos.x / 280. - 1.));
                }
                // Powered side rubbers and rounded post caps shed slow
                // balls into the neighboring lane before they can balance.
                if body.linvel().norm() < 90. && !self.pressed[side] {
                    let sign = if side == 0 { 1. } else { -1. };
                    // A slow ball can balance on the round end of the side
                    // blade against the cabinet. Feed it along the resting bat.
                    if side == 1
                        && edge < 22.
                        && (SIDE - 26.0..SIDE - 16.).contains(&pos.z)
                        && b.dwell > 40
                    {
                        body.set_linvel(vector![-180., 0., 50.], true);
                        body.set_angvel(vector![50. / RADIUS, 0., 15.], true);
                    }
                    let [(_, top), (tip, end), _] = DEFLECTOR[side];
                    if edge < tip + RADIUS
                        && (pos.z - (end - top) / tip * edge - (top - 17.)).abs() < 5.
                    {
                        body.set_linvel(vector![sign * 280., 0., 105.], true);
                        r.rails[side] = 64;
                    }
                    for (x, z) in [RETURN[0], SLING[0]] {
                        if (edge - x).abs() < 7. && (z - pos.z - 14.).abs() < 4. {
                            body.set_linvel(vector![sign * 160., 0., -60.], true);
                        }
                    }
                }
                for (i, pad) in ROLLOVERS.into_iter().enumerate() {
                    if horizontal(pos, pad) < 15. && r.rollover[i] == 0 {
                        r.rollover[i] = 180;
                        r.award(400, AudioCue::Switch, "");
                    }
                }
                if pos.z >= START && b.previous_z < START {
                    b.descending = (GAP.0..GAP.1).contains(&pos.x);
                }
                if b.descending && pos.z >= FALL_END && b.previous_z < FALL_END {
                    b.descending = false;
                    r.falls += 1;
                    r.award(1000, AudioCue::Signal, "");
                    r.energy(1);
                }
                if self.ticks > b.cooldown
                    && horizontal(pos, LOCK) < 24.
                    && pos.y < 28.
                    && body.linvel().z < 0.
                    && !locked
                {
                    locked = true;
                    body.set_translation(vector![LOCK.0, RADIUS, LOCK.1], true);
                    body.set_enabled(false);
                    r.locks += 1;
                    b.state = Hold::Locked(104);
                    if r.mission == Mission::Super {
                        r.super_shot();
                        continue;
                    }
                    if multi {
                        r.jackpots += 1;
                        r.award(25000, AudioCue::Shield, "JACKPOT");
                        r.party = 180;
                    } else if r.charge == 6 {
                        r.charge = 0;
                        r.multis += 1;
                        r.queued = 68;
                        r.party = 480;
                        r.award(10000, AudioCue::Multiball, "MULTIBALL");
                    } else {
                        r.award(1500, AudioCue::Kicker, "LOCK");
                        r.energy(2);
                    }
                    continue;
                }
            }
            let cradle = (0..self.bats.len())
                .any(|i| self.pressed[CONTROLS[i]] && horizontal(pos, pivot(i)) < length(i) + 20.);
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
                        if self.ticks < b.stroke {
                            if let Some((index, v)) = b.follow
                                && index == i
                                && self.pressed[CONTROLS[i]]
                            {
                                body.set_linvel(v, true);
                                follow = b.follow;
                            }
                            continue;
                        }
                        let side = CONTROLS[i];
                        let angle_now = hit.position().rotation.scaled_axis().y;
                        if self.pressed[side]
                            && (if side == 0 { -angle_now } else { angle_now })
                                > if i >= 2 { -0.219 } else { -0.549 }
                        {
                            let sign = if side == 0 { 1. } else { -1. };
                            let reach = (horizontal(pos, pivot(i)) / length(i)).clamp(0., 1.);
                            let angle = if i >= 2 {
                                r.upper_hits[side] += 1;
                                r.award(250, AudioCue::Switch, "");
                                if i == 3 {
                                    0.69 + 0.55 * reach
                                } else {
                                    0.31 + reach * 1.22
                                }
                            } else {
                                // A progressive rubber face gives the middle
                                // third a fine aim range and keeps the tip hot.
                                let linear = 1.36 * reach - 0.66;
                                if side == 0 && linear > 0.26 {
                                    0.362 + (linear - 0.47) * 0.04
                                } else if side == 1 && linear > 0.26 {
                                    0.365 + (linear - 0.47) * 0.09
                                } else {
                                    let d = linear - 0.095;
                                    linear - 0.68 * d * (-(d / 0.115).powi(2)).exp()
                                }
                            };
                            let power = if i >= 2 {
                                1510. + 220. * reach
                            } else {
                                1420. + 520. * reach
                            };
                            body.set_linvel(
                                vector![
                                    sign * angle.sin() * power,
                                    body.linvel().y.clamp(-60., 60.),
                                    -power * angle.cos()
                                ],
                                true,
                            );
                            if i < 2 && reach > 0.955 {
                                follow = Some((i, *body.linvel()));
                            }
                            b.stroke = self.ticks + 26;
                        }
                    }

                    Part::Eye if r.eye == 0 => {
                        r.eye = 108;
                        r.eye_hits += 1;
                        r.award(4000, AudioCue::PowerUp, "BULLSEYE");
                        r.kick_spent[1] = false;
                        r.energy(3);
                    }
                    Part::Active | Part::Wall
                        if kind == Part::Active
                            || pos.z < 95. && !(224.0..382.).contains(&pos.x) =>
                    {
                        let side = usize::from(pos.x > 280.);
                        // The active divider's square end can balance a slow ball.
                        // Its live rubber sends that contact onto the upper deck.
                        if kind == Part::Active
                            && pos.z < GATE
                            && horizontal(pos, GUIDE[0]) < RADIUS + 5.
                            && body.linvel().norm_squared() < 90. * 90.
                        {
                            body.set_linvel(vector![335., 0., -465.], true);
                            r.rails[side] = 64;
                            r.sounds.push((AudioCue::Switch, -0.8));
                        } else if r.rails[side] == 0 && pair.total_impulse_magnitude() > 5. {
                            r.rails[side] = 64;
                            let dx = if side == 0 { 110. } else { -110. };
                            let mut v = *body.linvel();
                            if (60.0..535.).contains(&pos.x) {
                                v.x += dx;
                            }
                            body.set_linvel(v, true);
                            r.award(125, AudioCue::Switch, "");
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
                        r.flash[j] = if z < START { 78 } else { 42 };
                        r.award(350, AudioCue::Bumper, "");
                        r.sounds.last_mut().unwrap().1 = x / 280. - 1.;
                        if r.hits.is_multiple_of(2) {
                            r.energy(1);
                        }
                    }
                    Part::Target(j) if j >= BANK.len() => {
                        let bit = 1 << (j - BANK.len());
                        if r.bricks & bit == 0 && !r.rebuild {
                            r.bricks |= bit;
                            r.award(1500, AudioCue::Switch, "");
                            if r.breach() && r.bricks.count_ones() == 3 {
                                r.award(0, AudioCue::PowerUp, "VAULT LIT");
                                r.party = 150;
                            }
                        }
                    }
                    Part::Target(j) if r.bank & (1 << j) == 0 => {
                        r.bank |= 1 << j;
                        r.side_drop(j);
                        r.award(1000, AudioCue::Switch, "TARGET");
                        r.sounds.last_mut().unwrap().1 = pos.x / 280. - 1.;
                        r.energy(2);
                        if r.bank == 7 {
                            r.kick_spent[0] = false;
                            r.boost();
                            r.reset = 480;
                            r.award(5000, AudioCue::PowerUp, "SWEEP");
                        }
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
                    Part::Save if r.shield > 0 => {
                        r.shield = 0;
                        body.set_linvel(vector![400., 0., -1430.], true);
                        r.award(500, AudioCue::Kicker, "SAVED");
                    }
                    _ => (),
                }
            }
            b.follow = follow;
            if !b.launch && body.linvel().norm() > 2050. {
                body.set_linvel(body.linvel().normalize() * 2050., true);
            }
        }
        if self.rules.queued > 0 {
            if matches!(self.rules.queued, 68 | 1) {
                let x = if self.rules.queued == 68 { 24. } else { 388. };
                if self.positions().any(|p| horizontal(p, (x, 318.)) < 29.) {
                    return;
                }
                self.spawn(
                    vector![x, HEIGHT + RADIUS, 318.],
                    vector![0., 0., 520.],
                    Hold::Free,
                );
            }
            self.rules.queued -= 1;
        }
        if self.balls.is_empty() && self.rules.queued == 0 {
            let r = &mut self.rules;
            if r.launch_save > 0 {
                r.launch_save = 0;
                r.saved = true;
                r.award(0, AudioCue::Shield, "SHOOT AGAIN");
                self.serve();
            } else if r.extra || self.turn < 3 {
                if r.extra {
                    r.extra = false;
                    r.award(0, AudioCue::PowerUp, "EXTRA BALL");
                } else {
                    self.turn += 1;
                }
                r.kick_spent = [false; 2];
                r.saved = false;
                r.launch_save = 0;
                r.combo = 0;
                r.shield = 0;
                r.notice = 0;
                self.serve();
            }
        }
    }
}
#[cfg(test)]
mod tests;
