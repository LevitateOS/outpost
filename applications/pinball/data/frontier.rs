// Frontier device data. Positions are (x,z) in mm, angles in radians from downhill.
pub const ART: &[u8] = include_bytes!("frontier.png");
pub const MINE: (f32, f32) = (312., 403.);
pub const LIFT: (f32, f32) = (320., 100.);
pub const OIL_EXIT: (f32, f32) = (294., 159.);
pub const OIL_SPEED: (f32, f32) = (187., 525.);
pub const LIFT_TICKS: u32 = 360;
pub const TRANSFER: u32 = 60;
pub const TURRET: (f32, f32) = (140., 159.);
pub const BARREL: f32 = 36.;
pub const SWEEP: (f32, f32) = (0.04, 0.53);
pub const AIM_TICKS: u32 = 600;
pub const LOAD_TICKS: u32 = 72;
pub const SHOT_SPEED: f32 = 730.;
pub const UPPER: (f32, f32) = (380., 282.);
pub const UPPER_LENGTH: f32 = 67.;
pub const ROLLS: [(f32, f32); 3] = [(169., 347.), (208., 347.), (247., 347.)];
pub const CONTACTS: [(f32, f32); 3] = [(351., 342.), (370., 365.), (389., 388.)];
pub const SPINNER: (f32, f32) = (372., 185.);
pub const SWEEP_PERIOD: u32 = 360;

pub const ENAMEL: &[u8] = include_bytes!("enamel.png");
// Three approach switches and a flush bullseye beyond the center lanes.
pub const SIGNALS: [(f32, f32); 3] = [(270., 214.), (270., 250.), (270., 286.)];
pub const BULL: (f32, f32) = (306., 332.);

// Left and right limits of the machined channel from Mesa to the flared mouth.
pub const CHUTE: [(f32, f32, f32); 11] = [
    (138., 0., 74.),
    (157., 8., 74.),
    (175., 17., 74.),
    (193., 21., 73.),
    (211., 18., 67.),
    (229., 10., 60.),
    (247., 3., 54.),
    (265., 0., 52.),
    (283., 0., 56.),
    (301., 3., 65.),
    (320., 0., 74.),
];
