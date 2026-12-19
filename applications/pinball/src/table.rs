//! Shared tooling in millimetres. Positive z runs towards the drain.
use super::*;
pub const HEIGHT: f32 = 32.;
pub const START: f32 = 278.;
pub const FOOT: f32 = 526.;
pub const APRON: f32 = 1054.;
pub const WALL: f32 = 560.;
pub const SHOOTER: f32 = 584.;
pub const HINGE: f32 = 985.;
pub const BAT: f32 = 105.;
pub const GATE: f32 = 220.;
pub const TURBINE: (f32, f32) = (62., 362.);
pub const ROTOR_RADIUS: f32 = 43.;
pub const LANES: [(f32, f32); 2] = [(211., 501.), (386., 501.)];
pub const LANE_HALF: f32 = 29.;
pub const UPKICK: usize = 5;
pub const MID: usize = 6;
pub const JETS: [(f32, f32); 7] = [
    (112., 160.),
    (453., 157.),
    (224., 113.),
    (337., 105.),
    (285., 222.),
    (245., 414.),
    (353., 705.),
];
pub const SPINNERS: [(f32, f32); 2] = [(177., 263.), (405., 263.)];
pub const HALF_GATE: f32 = 34.;
pub const POST: (f32, f32) = (280., 1021.);
pub const BANK: [(f32, f32); 4] = [(220., 598.), (260., 607.), (300., 616.), (340., 625.)];
pub const OUTER: &[(f32, f32)] = &[
    (0.00, 1054.00),
    (0.00, 166.00),
    (0.59, 152.76),
    (2.33, 140.16),
    (5.19, 128.18),
    (9.12, 116.80),
    (14.09, 106.03),
    (20.04, 95.85),
    (26.96, 86.25),
    (34.78, 77.21),
    (43.48, 68.74),
    (53.02, 60.82),
    (63.34, 53.43),
    (74.42, 46.57),
    (86.22, 40.23),
    (98.69, 34.40),
    (111.80, 29.06),
    (125.50, 24.21),
    (139.75, 19.83),
    (154.52, 15.93),
    (169.76, 12.47),
    (185.44, 9.46),
    (201.51, 6.89),
    (217.94, 4.74),
    (234.68, 3.01),
    (251.70, 1.68),
    (268.95, 0.74),
    (286.40, 0.18),
    (304.00, 0.00),
    (323.31, 0.19),
    (342.02, 0.78),
    (360.14, 1.76),
    (377.66, 3.16),
    (394.57, 4.98),
    (410.88, 7.23),
    (426.57, 9.93),
    (441.65, 13.09),
    (456.10, 16.71),
    (469.93, 20.82),
    (483.12, 25.41),
    (495.68, 30.50),
    (507.60, 36.10),
    (518.87, 42.22),
    (529.50, 48.88),
    (539.47, 56.07),
    (548.79, 63.83),
    (557.44, 72.14),
    (565.43, 81.04),
    (572.74, 90.52),
    (579.38, 100.60),
    (585.34, 111.28),
    (590.61, 122.59),
    (595.20, 134.53),
    (599.09, 147.11),
    (602.29, 160.34),
    (604.78, 174.23),
    (606.57, 188.80),
    (607.64, 204.05),
    (608.00, 220.00),
    (608.00, 1054.00),
];
pub const DIVIDER: &[(f32, f32)] = &[
    (0.00, 166.00),
    (0.95, 183.77),
    (3.74, 200.23),
    (8.26, 215.45),
    (14.42, 229.50),
    (22.11, 242.45),
    (31.25, 254.36),
    (41.72, 265.31),
    (53.44, 275.35),
    (66.30, 284.56),
    (80.20, 293.00),
    (95.04, 300.75),
    (110.73, 307.86),
];
pub const KICKER: [(f32, f32); 2] = [(558., 253.), (520., 314.)];
pub const REBOUND: &[(f32, f32)] = &[
    (29.83, 407.40),
    (25.08, 404.30),
    (20.67, 400.75),
    (16.65, 396.76),
    (13.04, 392.39),
    (9.90, 387.67),
    (7.25, 382.67),
    (5.11, 377.42),
    (3.52, 371.98),
    (2.49, 366.41),
    (2.03, 360.76),
    (2.14, 355.09),
    (2.82, 349.47),
    (4.06, 343.94),
    (5.86, 338.57),
    (8.19, 333.40),
    (11.03, 328.50),
    (14.36, 323.91),
    (18.13, 319.68),
    (22.30, 315.85),
    (26.85, 312.46),
    (31.71, 309.55),
    (36.84, 307.15),
    (42.19, 305.28),
    (47.70, 303.96),
    (53.31, 303.20),
    (58.98, 303.01),
    (64.63, 303.39),
    (70.22, 304.35),
    (75.68, 305.86),
    (80.96, 307.92),
    (86.00, 310.50),
    (90.76, 313.58),
];
// Powered faces follow the curved launch rail and guard the outside lanes.
pub const PADS: [&[(f32, f32)]; 6] = [
    &[(41., 70.), (21., 94.), (8., 123.), (3., 153.)],
    &[(355., 4.), (314., 3.), (273., 4.)],
    SPINNER_WALL,
    &[(560., 568.), (538., 612.), (560., 677.)],
    CHEEK,
    &[(560., 687.), (534., 733.), (560., 773.)],
];
// The turbine rim flows into a solid crescent. The underside is the target face.
pub const SPINNER_WALL: &[(f32, f32)] = &[
    REBOUND[0],
    (36., 413.),
    (39., 420.),
    (40., 429.),
    (41., 440.),
    (43., 451.),
    (47., 462.),
    (53., 472.),
    (61., 481.),
    (71., 489.),
];
pub const NOSE: &[(f32, f32)] = &[
    SPINNER_WALL[SPINNER_WALL.len() - 1],
    (82., 496.),
    (94., 503.),
    (106., 511.),
    (117., 521.),
    (126., 532.),
    (133., 544.),
    (137., 554.),
];
pub const BANK_WALL: &[(f32, f32)] = &[
    (0., 459.),
    (5., 470.),
    (12., 481.),
    (21., 490.),
    (31., 498.),
    (42., 505.),
    (54., 511.),
    (67., 516.),
    (80., 521.),
    (94., 527.),
    (109., 535.),
    (124., 545.),
    NOSE[NOSE.len() - 1],
];
pub const CHEEK: &[(f32, f32)] = &[
    (100., 635.),
    (106., 648.),
    (110., 665.),
    (113., 684.),
    (114., 704.),
];
pub const EXIT_WALL: &[(f32, f32)] = &[CHEEK[CHEEK.len() - 1], (115., 748.), (116., 763.)];
pub const SILL: &[(f32, f32)] = &[
    (0., 738.),
    (16., 743.),
    (32., 749.),
    (50., 757.),
    (66., 763.),
];
pub const VORTEX: (f32, f32) = (500., 520.);
pub fn floor(_x: f32, z: f32) -> f32 {
    HEIGHT * ((FOOT - z) / (FOOT - START)).clamp(0., 1.)
}
pub const SLING: [(f32, f32); 4] = [(120., 820.), (99., 891.), (183., 920.), (120., 820.)];
pub const LEFT_DIVIDER: (f32, f32) = (49., 851.);
pub const RETURN: &[(f32, f32)] = &[
    (47., 806.),
    (44., 868.),
    (46., 894.),
    (52., 916.),
    (62., 933.),
    (78., 947.),
    (99., 958.),
    (129., 969.),
    (160., 977.),
];
pub const EXIT: &[(f32, f32)] = &[
    (0., 874.),
    (4., 915.),
    (15., 955.),
    (32., 992.),
    (56., 1024.),
    (90., APRON),
];
pub fn mirror(x: f32, side: usize) -> f32 {
    if side == 0 { x } else { WALL - x }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Drop(usize),
    Post,
    Deck,
    Wall,
    Rebound,
    Pad(usize),
    Jet(usize),
    Sling(usize),
    Ball,
    Blade,
    Glass,
}
pub fn shape(b: ColliderBuilder, t: Part) -> Collider {
    let id = match t {
        Part::Drop(i) => 50 + i,
        Part::Post => 6,
        Part::Deck => 0,
        Part::Wall => 1,
        Part::Blade => 2,
        Part::Ball => 3,
        Part::Glass => 4,
        Part::Rebound => 5,
        Part::Pad(i) => 40 + i,
        Part::Jet(i) => 10 + i,
        Part::Sling(i) => 30 + i,
    };
    b.user_data(id as u128).build()
}
pub fn part(c: &Collider) -> Part {
    match c.user_data as usize {
        50..=52 => Part::Drop(c.user_data as usize - 50),
        6 => Part::Post,
        0 => Part::Deck,
        1 => Part::Wall,
        2 => Part::Blade,
        3 => Part::Ball,
        4 => Part::Glass,
        5 => Part::Rebound,
        40..=45 => Part::Pad(c.user_data as usize - 40),
        10..=29 => Part::Jet(c.user_data as usize - 10),
        30..=32 => Part::Sling(c.user_data as usize - 30),
        _ => unreachable!("unknown collider"),
    }
}
// Both the rail tooling and the physical walls consume this list.

pub fn rails(mut line: impl FnMut(&[(f32, f32)], Part)) {
    for (i, pad) in PADS.iter().enumerate() {
        line(pad, Part::Pad(i));
    }
    line(NOSE, Part::Wall);
    line(BANK_WALL, Part::Wall);
    line(EXIT_WALL, Part::Wall);
    line(SILL, Part::Wall);
    line(OUTER, Part::Wall);
    line(&[(560., APRON), (560., GATE)], Part::Wall);
    line(&KICKER, Part::Sling(2));
    line(&[(520., 314.), (557., 325.)], Part::Wall);
    line(DIVIDER, Part::Wall);
    line(REBOUND, Part::Rebound);
    for side in 0..2 {
        let divider = if side == 0 { &RETURN[1..] } else { RETURN };
        if side == 0 {
            line(&[LEFT_DIVIDER, RETURN[1]], Part::Wall);
        }
        for rail in [divider, EXIT, &SLING[..3]] {
            let path = rail
                .iter()
                .map(|&(x, z)| (mirror(x, side), z))
                .collect::<Vec<_>>();
            line(&path, Part::Wall);
        }
        line(
            &[SLING[0], SLING[2]].map(|(x, z)| (mirror(x, side), z)),
            Part::Sling(side),
        );
    }
}
pub fn build(s: &mut ColliderSet) {
    let mut floor_piece = |lo: f32, hi: f32, z: f32, end: f32, y: f32, h: f32| {
        let angle = (y - h).atan2(end - z);
        let d = (y - h).hypot(end - z);
        s.insert(shape(
            ColliderBuilder::cuboid((hi - lo) * 0.5, 5., d * 0.5)
                .translation(vector![
                    (lo + hi) * 0.5,
                    (y + h) * 0.5 - 5. * angle.cos(),
                    (z + end) * 0.5 - 5. * angle.sin()
                ])
                .rotation(vector![angle, 0., 0.])
                .friction(0.22),
            Part::Deck,
        ));
    };
    floor_piece(-5., 612., -5., START, HEIGHT, HEIGHT);

    floor_piece(-5., 612., START, FOOT, HEIGHT, 0.);
    floor_piece(-5., 612., FOOT, APRON + 40., 0., 0.);
    rails(|pts, t| {
        for pair in pts.windows(2) {
            s.insert(rail([pair[0], pair[1]], t));
        }
    });
    // Round the exposed ends so a slow ball cannot balance on the flat cut.
    let (x, z) = RETURN[0];
    for (x, z) in [LEFT_DIVIDER, (mirror(x, 1), z), (WALL, GATE)] {
        s.insert(shape(
            ColliderBuilder::cylinder(20., 4.)
                .friction(if z == GATE { 0.5 } else { 0.04 })
                .translation(vector![x, floor(x, z) + 12., z])
                .restitution(0.41),
            Part::Wall,
        ));
    }
    for (i, (x, z)) in JETS.into_iter().enumerate() {
        s.insert(shape(
            ColliderBuilder::cylinder(22., jet_radius(i))
                .translation(vector![x, floor(x, z) + 16., z])
                .restitution(0.55),
            Part::Jet(i),
        ));
    }
    s.insert(shape(
        ColliderBuilder::cuboid(308., 3., 570.).translation(vector![304., 82., 560.]),
        Part::Glass,
    ));
}

pub fn jet_radius(i: usize) -> f32 {
    [46., 46., 21., 20., 24., 42., 33.][i]
}

pub fn rail([(x, z), (a, b)]: [(f32, f32); 2], part: Part) -> Collider {
    shape(
        ColliderBuilder::cuboid(3., 53., (x - a).hypot(z - b) * 0.5 + 0.5)
            .translation(vector![(x + a) * 0.5, 48., (z + b) * 0.5])
            .rotation(vector![0., (a - x).atan2(b - z), 0.])
            .friction(0.06)
            .restitution(if part == Part::Rebound {
                0.84
            } else if z < GATE {
                0.09
            } else {
                0.41
            }),
        part,
    )
}
