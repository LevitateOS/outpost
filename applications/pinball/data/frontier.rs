// Frontier device data. Positions are (x,z) in mm, angles in radians from downhill.
pub const ART: &[u8] = include_bytes!("frontier.png");
pub const MINE: (f32, f32) = (282., 403.);
pub const LIFT: (f32, f32) = (320., 100.);
pub const OIL_EXIT: (f32, f32) = (368., 258.);
pub const OIL_SPEED: (f32, f32) = (0., 525.);
pub const LIFT_TICKS: u32 = 360;
pub const TRANSFER: u32 = 60;
pub const TURRET: (f32, f32) = (140., 159.);
pub const BARREL: f32 = 31.;
pub const SWEEP: (f32, f32) = (0.04, 0.53);
pub const AIM_TICKS: u32 = 600;
pub const LOAD_TICKS: u32 = 72;
pub const SHOT_SPEED: f32 = 730.;
pub const UPPER: (f32, f32) = (392., 247.);
pub const UPPER_LENGTH: f32 = 61.;
pub const ROLLS: [(f32, f32); 3] = [(169., 347.), (208., 347.), (247., 347.)];
pub const CONTACTS: [(f32, f32); 3] = [(244., 440.), (274., 440.), (304., 440.)];
pub const SPINNERS: [(f32, f32); 2] = [(372., 185.), (153., 283.)];
pub const SWEEP_PERIOD: u32 = 360;

pub const ENAMEL: &[u8] = include_bytes!("enamel.png");
// Three approach switches and a flush bullseye beyond the center lanes.
pub const SIGNALS: [(f32, f32); 3] = [(270., 214.), (270., 250.), (270., 286.)];
pub const BULL: (f32, f32) = (306., 332.);

// Left and right limits of the machined channel from Mesa to the flared mouth.
pub const CHUTE: [(f32, f32, f32); 13] = [
    (138., 0., 74.),
    (157., 4., 74.),
    (175., 9., 74.),
    (193., 12., 74.),
    (211., 11., 72.),
    (229., 7., 69.),
    (247., 3., 66.),
    (265., 0., 65.),
    (283., 0., 67.),
    (301., 0., 70.),
    (320., 0., 74.),
    (346., 14., 96.),
    (374., 32., 128.),
];
pub const DRIVE_Z: f32 = 310.;
pub const DRIVE_SPEED: f32 = 1390.;
pub const MESA: f32 = 32.;
pub const JET_HEIGHT: f32 = 24.;
pub fn jet_radius(i: usize) -> f32 {
    if i < 3 { 12. } else { 17. }
}
pub const RETURNS: [(f32, f32); 2] = [(59., 502.), (341., 502.)];

pub const MESA_GATE: f32 = 374.;
pub const UPPER_REST: f32 = std::f32::consts::FRAC_PI_2;
pub const UPPER_FIRE: f32 = 0.56;
pub const SATELLITE: (f32, f32) = (144., 334.);
pub const DISH_EXIT: (f32, f32) = (179., -64.);
pub const REACTOR: (f32, f32) = (269., -29.);
pub const MESA_TURN: [(f32, f32); 7] = [
    (0., 112.),
    (16., 76.),
    (24., 15.),
    (32., -40.),
    (57., -76.),
    (94., -96.),
    (152., -103.),
];
pub const MESA_SPLIT: [(f32, f32); 3] = [(74., 139.), (74., 14.), (102., -31.)];
pub const ORBIT: [(f32, f32); 8] = [
    (400., 690.),
    (400., -49.),
    (393., -78.),
    (373., -94.),
    (345., -100.),
    (317., -96.),
    (290., -75.),
    (300., -63.),
];
pub const MINE_WALLS: [(f32, f32, f32, f32); 2] = [(325., 410., 3., 32.), (229., 409., 3., 31.)];

pub const GUIDE_TICKS: u32 = 76;
pub fn oil_guide(t: f32) -> (f32, f32) {
    let k = t * t * (3. - 2. * t);
    (
        LIFT.0 + (OIL_EXIT.0 - LIFT.0) * k,
        LIFT.1 + (OIL_EXIT.1 - LIFT.1) * t,
    )
}
pub const MINE_RIDGE: [(f32, f32); 3] = [(229., 378.), (287., 355.), (325., 378.)];
pub const TURBINE: (f32,f32)=(371.,69.);
