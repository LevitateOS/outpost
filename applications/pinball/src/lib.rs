pub mod audio;
pub mod view;
use rapier3d::prelude::*;

pub const DT: f32 = 1. / 240.;
pub const RADIUS: f32 = 0.0135;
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
    ball: RigidBodyHandle,
    pub ticks: u32,
}

impl Default for Rig {
    fn default() -> Self {
        let mut shapes = ColliderSet::new();
        // Metres, Y up. Positive Z runs down the table towards the player.
        let mut block = |half: Vector<f32>, pos: Vector<f32>, pitch: f32| {
            shapes.insert(
                ColliderBuilder::cuboid(half.x, half.y, half.z)
                    .translation(pos)
                    .rotation(vector![pitch, 0., 0.])
                    .friction(0.35)
                    .restitution(0.32),
            );
        };
        block(vector![0.14, 0.012, 0.5], vector![0., -0.012, 0.], 0.);
        block(
            vector![0.095, 0.012, 0.224],
            vector![0., 0.138, -0.25],
            0.34,
        );
        block(vector![0.085, 0.095, 0.018], vector![0., 0.095, -0.415], 0.);
        block(vector![0.085, 0.045, 0.018], vector![0., 0.045, -0.13], 0.);
        block(vector![0.14, 0.028, 0.014], vector![0., 0.028, 0.48], 0.);
        let mut bodies = RigidBodySet::new();
        let ball = bodies.insert(
            RigidBodyBuilder::dynamic()
                .translation(vector![0., 0.255, -0.417])
                .ccd_enabled(true)
                .angular_damping(0.55),
        );
        shapes.insert_with_parent(
            ColliderBuilder::ball(RADIUS)
                .density(7850.)
                .restitution(0.38)
                .friction(0.38),
            ball,
            &mut bodies,
        );
        Self {
            pipeline: PhysicsPipeline::new(),
            islands: IslandManager::new(),
            broad: BroadPhaseMultiSap::new(),
            narrow: NarrowPhase::new(),
            bodies,
            shapes,
            joints: ImpulseJointSet::new(),
            multi: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            ball,
            ticks: 0,
        }
    }
}
impl Rig {
    pub fn position(&self) -> Vector<f32> {
        *self.bodies[self.ball].translation()
    }
    pub fn step(&mut self) -> bool {
        let before = *self.bodies[self.ball].linvel();
        self.pipeline.step(
            &vector![0., -9.81, 0.],
            &IntegrationParameters {
                dt: DT,
                length_unit: 0.1,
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
        self.ticks += 1;
        (self.bodies[self.ball].linvel() - before).norm() > 0.55
    }
}

#[test]
fn ramp_flight_landing_and_rebound() {
    let mut rig = Rig::default();
    let mut other = Rig::default();
    let mut phase = 0;
    for _ in 0..480 {
        rig.step();
        other.step();
        let p = rig.position();
        assert_eq!(p, other.position());
        assert!(p.y > RADIUS - 0.002 && p.z < 0.456, "{p:?}");
        phase = match phase {
            0 if p.z > -0.23 && p.y > 0.12 => 1,
            1 if p.z > 0. && p.y > 0.035 => 2,
            2 if p.y < RADIUS + 0.001 => 3,
            3 if p.z > 0.44 => 4,
            4 if p.z < 0.41 => 5,
            _ => phase,
        };
    }
    assert_eq!(phase, 5);
}
