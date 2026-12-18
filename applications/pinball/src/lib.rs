pub mod audio;
pub mod table;
pub mod view;
use audio::AudioCue;
use rapier3d::prelude::*;
use table::*;

pub const DT: f32 = 1. / 240.;
pub const RADIUS: f32 = 13.5;
const COUNT: u32 = 432;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold {
    Ready,
    Free,
    Mine(u32),
    Coil(u32, bool),
}
struct Ball {
    id: RigidBodyHandle,
    state: Hold,
    cooldown: u32,
    sling_ready: u32,
    anchor: Vector<f32>,
    dwell: u32,
    launch: bool,
}
#[derive(Default)]
pub struct Rules {
    pub score: u64,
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
    fn link(&mut self) {
        if self.linked && self.pads == 3 && !self.jackpot {
            self.overdrive = 20 * 240;
            self.jackpot = true;
            self.award(0, AudioCue::PowerUp, "BEACON OVERDRIVE");
        }
    }
    fn tick(&mut self) {
        for n in self
            .flash
            .iter_mut()
            .chain([&mut self.notice, &mut self.overdrive])
        {
            *n = n.saturating_sub(1);
        }
        if self.shield > 0 {
            self.shield -= 1;
            if self.shield == 0 {
                self.stars = 0;
            }
        }
    }
    fn star(&mut self, i: usize) {
        if self.stars & (1 << i) != 0 {
            return;
        }
        self.stars |= 1 << i;
        self.award(750, AudioCue::Switch, "SHERIFF STAR");
        if self.stars == 7 {
            self.shield = 8 * 240;
            self.award(5000, AudioCue::Shield, "CENTER POST UP");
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
        if self.overdrive > 0 {
            self.award(50000, AudioCue::Multiball, "MINE JACKPOT");
            self.overdrive = 0;
        } else {
            self.award(2500, AudioCue::Kicker, "MINE KICKOUT");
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
    targets: [ColliderHandle; 3],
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
                .insert(RigidBodyBuilder::kinematic_position_based().position(blade(i, REST)));
            shapes.insert_with_parent(
                shape(
                    ColliderBuilder::capsule_x(BAT / 2., 10.)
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
            shapes.insert(shape(
                ColliderBuilder::cuboid(13., 16., 4.)
                    .translation(vector![STARS[i], 16., 268.])
                    .restitution(0.65),
                Part::Star(i),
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
fn blade(i: usize, a: f32) -> Isometry<f32> {
    let sign = if i == 0 { 1. } else { -1. };
    Isometry::new(
        vector![
            PIVOTS[i] + sign * BAT * 0.5 * libm::cosf(a),
            12.,
            HINGE + BAT * 0.5 * libm::sinf(a)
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
            anchor: pos,
            dwell: 0,
            launch: state == Hold::Ready,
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
            .all(|&id| (self.bodies[id].rotation().angle() - REST).abs() < 0.001)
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
        self.balls.is_empty()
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
            body.set_linvel(vector![0., 0., -720. - 1700. * power], true);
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
            let next = if self.pressed[i] {
                (a - 0.098).max(RAISED)
            } else {
                (a + 0.044).min(REST)
            };
            if a > REST - 0.001 && self.pressed[i] {
                self.rules.sounds.push(AudioCue::Flipper);
            }
            body.set_next_kinematic_position(blade(i, next));
        }
        for (i, &h) in self.targets.iter().enumerate() {
            self.shapes[h].set_enabled(self.rules.stars & (1 << i) == 0);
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
        let mut bonus = false;
        for i in (0..self.balls.len()).rev() {
            let b = &mut self.balls[i];
            let body = &mut self.bodies[b.id];
            let pos = *body.translation();
            match b.state {
                Hold::Ready => continue,
                Hold::Coil(n, _) | Hold::Mine(n) => {
                    let coil = matches!(b.state, Hold::Coil(..));
                    if n > 1 {
                        if coil {
                            match n {
                                420 => self.rules.sounds.push(AudioCue::Three),
                                276 => self.rules.sounds.push(AudioCue::Two),
                                132 => self.rules.sounds.push(AudioCue::One),
                                _ => (),
                            }
                        }
                        b.state = if coil {
                            Hold::Coil(n - 1, matches!(b.state, Hold::Coil(_, true)))
                        } else {
                            Hold::Mine(n - 1)
                        };
                        continue;
                    }
                    bonus |= matches!(b.state, Hold::Coil(_, true));
                    b.state = Hold::Free;
                    b.cooldown = 96;
                    body.set_enabled(true);
                    body.set_linvel(
                        if coil {
                            vector![-500., 150., 1050.]
                        } else {
                            vector![-560., 180., -1260.]
                        },
                        true,
                    );
                    self.rules.sounds.push(AudioCue::Kicker);

                    continue;
                }
                Hold::Free => (),
            }
            if b.launch && pos.x < 398. {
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
            if pos.y > MESA - 2. {
                for (j, pad) in PADS.into_iter().enumerate() {
                    if horizontal(pos, pad) < 23. {
                        self.rules.pad(j);
                    }
                }
            }
            if b.cooldown == 0 && pos.y < 28. {
                let coil = horizontal(pos, COIL) < 26.;
                if coil || horizontal(pos, MINE) < 21. {
                    if coil {
                        self.rules.capture();
                        b.state = Hold::Coil(COUNT, self.rules.captures.is_multiple_of(3));
                    } else {
                        self.rules.mine();
                        b.state = Hold::Mine(86);
                    }
                    let (x, z) = if coil { COIL } else { MINE };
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
                    Part::Star(j) => self.rules.star(j),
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
            for (x, dx) in [(125., 420.), (182., -210.)] {
                if self.balls.len() < 3 {
                    self.spawn(vector![x, 80., 104.], vector![dx, 0., 430.], Hold::Free);
                }
            }
            self.rules.award(10000, AudioCue::Multiball, "MULTIBALL");
        }
        if self.balls.is_empty() {
            let r = &mut self.rules;
            *r = Rules {
                score: r.score,
                captures: r.captures,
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
