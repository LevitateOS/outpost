pub mod audio;
mod loft;
mod reactor_theme;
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
    Loft(loft::Ride),
    Queued(u32),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    launch: bool,
    exiting_vortex: bool,
    previous_z: f32,
    in_rotor: bool,
    anchor: Vector<f32>,
    dwell: u32,
    sling_ready: u32,
    upkicks: u8,
    stroke: u32,
    // Keep one impulse through a multi-step tip contact.
    follow: Option<(usize, Vector<f32>)>,
}

#[derive(Default, Clone, Copy)]
struct Spinner {
    turns: f32,
    speed: f32,
    credited: bool,
}
impl Spinner {
    fn advance(&mut self) -> bool {
        self.turns += self.speed * DT;
        self.speed = (self.speed - 4. * DT).max(0.);
        if self.turns >= 1. {
            self.turns -= 1.;
            true
        } else {
            false
        }
    }
}
#[derive(Default)]
pub struct Rules {
    rotor: Spinner,
    reverse: bool,
    loft: loft::State,
    lanes: u8,
    wheels: [Spinner; 2],
    spun: u8,
    guard: u32,
    down: u8,
    combo: u32,
    jackpot: bool,
    bank_show: u32,
    bank_award: u64,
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
    fn points(&mut self, n: u64) {
        self.score += if self.loft.remaining > 0 { 2 * n } else { n };
    }
    fn award(&mut self, n: u64, cue: AudioCue, message: &'static str) {
        self.points(n);
        self.sounds.push((cue, 0.));
        if !message.is_empty() {
            self.notice = 250;
            self.message = message;
        }
    }
    fn lit_target(&self, tick: u32) -> usize {
        let start = (tick / 360) as usize;
        (start..start + 3)
            .map(|n| n % 3)
            .find(|i| self.down & (1 << i) == 0)
            .unwrap_or(3)
    }
    fn drop_target(&mut self, j: usize, tick: u32) {
        let lit = j == self.lit_target(tick);
        self.down |= 1 << j;
        let combo = self.combo > 0;
        self.combo = 6 * 240;
        self.award(
            if lit { 3000 } else { 1000 },
            AudioCue::Switch,
            if lit { "LIT +3K" } else { "DROP +1K" },
        );
        if combo {
            self.award(5000, AudioCue::Signal, "COMBO +5K");
        }
        if self.down == 7 {
            self.jackpot = true;
            self.burst = 240;
            self.bank_show = 480;
            let before = self.score;
            self.award(25000, AudioCue::PowerUp, "VORTEX LIT");
            self.bank_award = self.score - before;
        }
    }
    fn turbine(&mut self, speed: f32) {
        self.rotor.speed = (self.rotor.speed + speed / 300.).clamp(3.5, 7.);
        if self.lanes == 3 {
            self.lanes = 0;
            self.burst = 240;
            self.award(15000, AudioCue::PowerUp, "TURBINE +15K");
        } else {
            self.award(1500, AudioCue::Servo, "TURBINE");
        }
    }
    fn tick(&mut self) {
        if self.rotor.advance() {
            self.points(500);
            self.sounds.push((AudioCue::Ratchet, -0.8));
        }
        for j in 0..2 {
            if self.wheels[j].advance() {
                self.points(250);
                self.sounds
                    .push((AudioCue::Ratchet, if j == 0 { -0.7 } else { 0.7 }));
                if self.wheels[j].credited {
                    continue;
                }
                self.wheels[j].credited = true;
                self.spun |= 1 << j;
                if self.spun == 3 {
                    self.spun = 0;
                    self.guard = 10 * 240;
                    self.award(2500, AudioCue::Shield, "POST 10s");
                }
            }
        }
        for n in self
            .flash
            .iter_mut()
            .chain(&mut self.slings)
            .chain(&mut self.pads)
            .chain([
                &mut self.combo,
                &mut self.guard,
                &mut self.notice,
                &mut self.launch_save,
                &mut self.burst,
                &mut self.bank_show,
            ])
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

    drops: [ColliderHandle; 3],
    post: ColliderHandle,
    bats: [RigidBodyHandle; 3],
    balls: Vec<Ball>,
    pub rules: Rules,
    pub turn: u8,
    pub ticks: u32,
    pub pressed: [bool; 2],
    pub pull: Option<f32>,
    last_nudge: u32,
    outlet: u32,
}
impl Default for Rig {
    fn default() -> Self {
        let mut shapes = ColliderSet::new();
        table::build(&mut shapes);
        let drops =
            std::array::from_fn(|i| shapes.insert(rail([BANK[i], BANK[i + 1]], Part::Drop(i))));
        let post = shapes.insert(shape(
            ColliderBuilder::cylinder(20., 9.)
                .translation(vector![POST.0, 12., POST.1])
                .enabled(false),
            Part::Post,
        ));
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
            drops,
            post,
            balls: vec![],
            rules: Rules::default(),
            ticks: 0,
            turn: 1,
            pressed: [false; 2],
            pull: None,
            last_nudge: 0,
            outlet: 0,
        };
        g.serve();
        g
    }
}

const BALL_LIMIT: usize = 4;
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
            upkicks: 0,
            stroke: 0,
            follow: None,
            anchor: pos,
            dwell: 0,
            launch: state == Hold::Ready,
            exiting_vortex: false,
            previous_z: pos.z,
            in_rotor: false,
        });
    }
    fn serve(&mut self) {
        self.outlet = 0;
        self.rules.loft = Default::default();
        self.rules.rotor = Default::default();
        self.rules.lanes = 0;
        self.rules.hits = 0;
        self.rules.down = 0;
        self.rules.combo = 0;
        self.rules.bank_show = 0;
        self.rules.jackpot = false;
        self.rules.spun = 0;
        self.rules.wheels = Default::default();
        self.rules.guard = 0;
        for id in self.drops {
            self.shapes[id].set_enabled(true);
        }
        self.shapes[self.post].set_enabled(false);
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
    // All balls may enter together. Reserve the common outlet for a full pair.
    fn vortex(&mut self) {
        self.outlet = self.outlet.saturating_sub(1);
        for i in 0..self.balls.len() {
            let grow = self.balls.len() < BALL_LIMIT;
            let b = &mut self.balls[i];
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
                Hold::Spiral(_) if self.outlet == 0 => {
                    self.outlet = if grow {
                        2 * RELEASE_DELAY
                    } else {
                        RELEASE_DELAY
                    };
                    b.exiting_vortex = true;
                    b.state = Hold::Free;
                    body.set_enabled(true);
                    body.set_translation(vortex_center(), true);
                    body.set_linvel(vector![-210., 0., -270.], true);
                    body.set_angvel(Vector::zeros(), true);
                    b.follow = None;
                    b.stroke = 0;
                    b.dwell = 0;
                    b.sling_ready = 0;
                    b.anchor = *body.translation();
                    if grow {
                        self.spawn(
                            vortex_center(),
                            Vector::zeros(),
                            Hold::Queued(RELEASE_DELAY),
                        );
                    }
                    if self.rules.jackpot {
                        self.rules.bank_show = 0;
                        self.rules.jackpot = false;
                        self.rules.burst = 360;
                        self.rules
                            .award(100000, AudioCue::Multiball, "JACKPOT 100K");
                    } else if !grow {
                        self.rules.award(25000, AudioCue::Signal, "VORTEX +25K");
                    } else {
                        self.rules.award(25000, AudioCue::Multiball, "MULTIBALL");
                    }
                }
                _ => (),
            }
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
        self.rules.loft.tick(self.pressed[0]);
        let raise = self.rules.guard > 0
            && (self.shapes[self.post].is_enabled()
                || self.positions().all(|p| horizontal(p, POST) > RADIUS + 10.));
        self.shapes[self.post].set_enabled(raise);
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
                Hold::Queued(0..=1) => {
                    b.state = Hold::Free;
                    b.exiting_vortex = true;
                    body.set_enabled(true);
                    body.set_linvel(vector![-165., 0., 0.], true);
                    r.sounds.push((AudioCue::Kicker, 0.8));
                    continue;
                }
                Hold::Queued(n) => {
                    b.state = Hold::Queued(n - 1);
                    continue;
                }
                Hold::Loft(ref mut ride) => {
                    if ride.advance(body, r) {
                        b.state = Hold::Free;
                        b.anchor = *body.translation();
                        b.dwell = 0;
                    }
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

            if pos.z > 590. {
                b.upkicks = 0;
            }
            if let Some(ride) = loft::Ride::crossing(b.previous_z, pos, *body.linvel()) {
                b.state = Hold::Loft(ride);
                b.follow = None;
                body.set_enabled(false);
                if pos.z < loft::OPEN_END {
                    r.award(1500, AudioCue::Switch, "LOFT");
                }
                continue;
            }
            // Free-swinging vanes count crossings in either direction.
            for (j, (x, z)) in SPINNERS.into_iter().enumerate() {
                if (b.previous_z < z) != (pos.z < z) && (pos.x - x).abs() < HALF_GATE {
                    r.wheels[j].credited = false;
                    r.wheels[j].speed =
                        (r.wheels[j].speed + (body.linvel().z.abs() / 155.).max(3.1)).min(9.);
                    r.sounds.push((AudioCue::Switch, x / 280. - 1.));
                }
            }
            // The wheel is flush with the deck. A crossing spins the blades
            // and the powered wheel sends the ball out the opposite opening.
            let inside = horizontal(pos, TURBINE) < ROTOR_RADIUS;
            if inside && !b.in_rotor {
                let speed = body.linvel().norm();
                r.turbine(speed);
                let power = (speed * 0.85).clamp(800., 1400.);
                let reverse = body.linvel().x < -body.linvel().z.abs() && pos.x > TURBINE.0;
                if r.reverse != reverse {
                    r.rotor.turns = (1. - r.rotor.turns) % 1.;
                }
                r.reverse = reverse;
                let exit = if r.reverse {
                    (177., 492.)
                } else {
                    (156., 312.)
                };
                let direction = vector![exit.0 - pos.x, 0., exit.1 - pos.z].normalize();
                body.set_linvel(direction * power, true);
                b.follow = None;
            }
            b.in_rotor = inside;
            for (j, (x, z)) in LANES.into_iter().enumerate() {
                if (b.previous_z < z) != (pos.z < z)
                    && (pos.x - x).abs() < LANE_HALF
                    && r.lanes & (1 << j) == 0
                {
                    r.lanes |= 1 << j;
                    r.award(
                        1000,
                        AudioCue::Signal,
                        if r.lanes == 3 {
                            "SHOOT TURBINE"
                        } else {
                            "LANES 1/2"
                        },
                    );
                }
            }
            let cradle = (0..self.bats.len())
                .any(|i| self.pressed[control(i)] && horizontal(pos, pivot(i)) < BAT + 20.);
            // A ball can roll slowly off an inlane divider or along a resting bat.
            // Count downhill progress even while still inside the search radius.
            let rolling = pos.z > RETURN[0].1 - 2. * RADIUS && pos.z > b.anchor.z + RADIUS;
            if cradle || rolling || (pos - b.anchor).norm_squared() > 35. * 35. {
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
                    Part::Drop(j) if r.down & (1 << j) == 0 => {
                        r.drop_target(j, self.ticks);
                        self.shapes[collider].set_enabled(false);
                    }
                    Part::Post if r.guard > 0 => {
                        r.guard = 0;
                        body.set_linvel(
                            vector![if pos.x < POST.0 { -350. } else { 350. }, 0., -1250.],
                            true,
                        );
                        r.award(1000, AudioCue::Kicker, "POST SAVE");
                    }
                    Part::Pad(j) if r.pads[j] == 0 && !b.launch => {
                        let phase =
                            libm::sinf((self.ticks % 197) as f32 * std::f32::consts::TAU / 197.);
                        let (vx, vz) = match j {
                            0 => (1030., 70. + phase * 580.),
                            1 if r.jackpot => (phase * 720., 1330.),
                            1 => (-780. + phase * 480., 920.),
                            // The top rubber banks shots into the turbine. The
                            // underside stays passive for shots into the pocket.
                            2 if pos.z >= bank_z(pos.x) => continue,
                            2 => (-630., -1220.),
                            3 => (-720., -880.),
                            4 => (610., -970.),
                            _ => (-610., -970.),
                        };
                        body.set_linvel(vector![vx, 0., vz], true);
                        r.pads[j] = 65;
                        r.award(
                            if j == 1 && r.jackpot { 2500 } else { 200 },
                            AudioCue::Kicker,
                            "",
                        );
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
                            b.upkicks = 0;
                            b.stroke = self.ticks + 26;
                        }
                    }
                    Part::Jet(j) if r.flash[j] == 0 => {
                        let (x, z) = JETS[j];
                        let dir = vector![pos.x - x, 0., pos.z - z]
                            .try_normalize(0.01)
                            .unwrap_or(Vector::z());
                        let v = *body.linvel();
                        let kick = if j < 2 {
                            940.
                        } else if z < START {
                            540.
                        } else {
                            750.
                        } + (self.ticks.wrapping_mul(2654435761) >> 25) as f32;
                        // Three powered returns are enough per visit. Further
                        // hits glance off the rubber until the next flipper shot.
                        let outgoing = if UPKICKS.contains(&j) && b.upkicks >= 3 {
                            let side = if dir.x < 0. { -1. } else { 1. };
                            let tangent = vector![side * (-dir.z), 0., side * dir.x];
                            tangent * 650. + dir * 180. + vector![0., v.y, 0.]
                        } else if UPKICKS.contains(&j) {
                            b.upkicks += 1;
                            // Drive uphill along the face, retaining enough normal
                            // speed to clear the rubber even on the underside.
                            // Let descending feeds break out of the pair.
                            let kick = if dir.z < -0.5 { kick * 0.56 } else { kick };
                            let mut aim = vector![0.28 * v.x + 480. * dir.x, v.y, -1.22 * kick];
                            if dir.z > 0.85 {
                                let side = if dir.x.abs() < 0.05 {
                                    v.x.signum()
                                } else {
                                    dir.x.signum()
                                };
                                aim.x = side * kick;
                            }
                            aim + dir * (300. - aim.dot(&dir)).max(0.)
                        } else {
                            v + dir * (kick - v.dot(&dir)).max(0.)
                        };
                        body.set_linvel(outgoing, true);
                        r.hits += 1;
                        r.flash[j] = 42;
                        if j < 2 || j == MID {
                            r.award(750, AudioCue::PowerBumper, "");
                        } else {
                            r.award(350, AudioCue::Bumper, "");
                        }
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
