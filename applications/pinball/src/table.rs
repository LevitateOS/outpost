//! Cabinet dimensions in millimetres. The inclines share a level rear deck.
use super::*;

pub const HEIGHT: f32 = 42.;
pub const START: f32 = 300.;
pub const APRON: f32 = 1120.;
pub const WALL: f32 = 560.;
pub const SHOOTER: f32 = 584.;
pub const HINGE: f32 = 985.;
pub const BAT: f32 = 105.;
pub const UPPER: f32 = 240.;
pub const SIDE: f32 = 636.;
pub const VAULT: (f32, f32) = (504., 510.);
pub const MOUTH: f32 = 580.;
pub const SPINNERS: [(f32, f32); 5] = [
    (24., 561.),
    (341., 469.),
    (500., 553.),
    (179., 712.),
    (381., 712.),
];
pub const ROLLOVERS: [(f32, f32); 3] = [(134., 469.), (155., 486.), (176., 501.)];
pub const LOCK: (f32, f32) = (280., 556.);
pub const JETS: [(f32, f32); 16] = [
    (175., 94.),
    (505., 168.),
    (231., 107.),
    (403., 204.),
    (122., 342.),
    (109., 410.),
    (422., 338.),
    (481., 378.),
    (382., 514.),
    (416., 502.),
    (445., 484.),
    (178., 422.),
    (260., 438.),
    (189., 356.),
    (446., 429.),
    (103., 139.),
];
pub const BANK: [(f32, f32); 3] = [(73., 515.), (96., 535.), (119., 555.)];
pub const EYE: (f32, f32) = (485., 67.);
pub const SLING: [(f32, f32); 4] = [(120., 820.), (99., 891.), (183., 920.), (120., 820.)];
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
pub const GATE: f32 = 140.;
pub const WEDGE: [(f32, f32); 3] = [(238., 0.), (300., 58.), (362., 0.)];
pub const FALL_END: f32 = 422.;
pub const CHUTE_LEFT: &[(f32, f32)] = &[
    (235., START),
    (240., 330.),
    (257., 361.),
    (285., 392.),
    (305., FALL_END),
];
pub const CHUTE_RIGHT: &[(f32, f32)] = &[
    (305., START),
    (311., 323.),
    (328., 349.),
    (356., 382.),
    (375., FALL_END),
];
pub const BRICKS: [(f32, f32); 7] = [
    (291., 95.),
    (333., 95.),
    (375., 95.),
    (417., 95.),
    (312., 138.),
    (354., 138.),
    (396., 138.),
];
pub const DEFLECTOR: [[(f32, f32); 3]; 2] = [
    [(0., 680.), (54., 711.), (0., 752.)],
    [(0., 650.), (78., 695.), (0., 752.)],
];
pub const EXIT: &[(f32, f32)] = &[
    (0., 874.),
    (4., 915.),
    (15., 955.),
    (32., 992.),
    (56., 1024.),
    (90., 1054.),
    (140., 1092.),
];
pub const GUIDE: &[(f32, f32)] = &[
    (48., GATE),
    (48., 535.),
    (51., 569.),
    (64., 599.),
    (88., 613.),
    (130., 623.),
];
pub const OUTER: [(f32, f32); 12] = [
    (0., 1120.),
    (0., 138.),
    (9., 91.),
    (34., 49.),
    (79., 16.),
    (134., 0.),
    (462., 0.),
    (510., 8.),
    (556., 31.),
    (589., 69.),
    (608., 120.),
    (608., 1120.),
];
pub fn floor(x: f32, z: f32) -> f32 {
    if x > WALL {
        return HEIGHT * ((980. - z) / (980. - START)).clamp(0., 1.);
    }
    let end = if x < 48. { MOUTH } else { FALL_END };
    HEIGHT * ((end - z) / (end - START)).clamp(0., 1.)
}
pub fn mirror(x: f32, side: usize) -> f32 {
    if side == 0 { x } else { WALL - x }
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Deck,
    Active,
    Eye,
    Wall,
    Jet(usize),
    Sling(usize),
    Target(usize),
    Ball,
    Blade,
    Glass,
    Save,
}
pub fn shape(b: ColliderBuilder, t: Part) -> Collider {
    let id = match t {
        Part::Deck => 0,
        Part::Active => 6,
        Part::Eye => 7,
        Part::Wall => 1,
        Part::Blade => 2,
        Part::Ball => 3,
        Part::Glass => 4,
        Part::Save => 5,
        Part::Jet(i) => 10 + i,
        Part::Sling(i) => 30 + i,
        Part::Target(i) => 40 + i,
    };
    b.user_data(id as u128).build()
}
pub fn part(c: &Collider) -> Part {
    match c.user_data as usize {
        0 => Part::Deck,
        6 => Part::Active,
        7 => Part::Eye,
        1 => Part::Wall,
        2 => Part::Blade,
        3 => Part::Ball,
        4 => Part::Glass,
        5 => Part::Save,
        10..=29 => Part::Jet(c.user_data as usize - 10),
        30..=31 => Part::Sling(c.user_data as usize - 30),
        i => Part::Target(i - 40),
    }
}
// Both the rail tooling and the physical walls consume this list.
pub fn rails(mut line: impl FnMut(&[(f32, f32)], Part)) {
    line(&OUTER, Part::Wall);
    line(&WEDGE, Part::Wall);
    line(CHUTE_LEFT, Part::Wall);
    line(CHUTE_RIGHT, Part::Wall);
    line(&[(560., 1110.), (560., GATE)], Part::Wall);
    line(GUIDE, Part::Active);
    line(
        &[(48., GATE), (55., 186.), (75., 214.), (110., 240.)],
        Part::Active,
    );
    line(
        &[
            (560., GATE),
            (548., 215.),
            (514., 246.),
            (441., 262.),
            (378., 280.),
            CHUTE_RIGHT[0],
        ],
        Part::Active,
    );
    line(&[(89., 240.), (122., 285.), CHUTE_LEFT[0]], Part::Wall);
    line(
        &[
            (494., 503.),
            (496., 475.),
            (496., 453.),
            (532., 435.),
            (560., 419.),
        ],
        Part::Wall,
    );
    line(&[(48., 484.), (51., 517.), (134., 589.)], Part::Active);
    for (side, rubber) in DEFLECTOR.into_iter().enumerate() {
        for rail in [RETURN, EXIT, &SLING[..3]] {
            let path = rail
                .iter()
                .map(|&(x, z)| (mirror(x, side), z))
                .collect::<Vec<_>>();
            line(&path, Part::Wall);
        }
        line(&rubber.map(|(x, z)| (mirror(x, side), z)), Part::Active);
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
    for (lo, hi, end) in [(-5., 48., MOUTH), (48., 560., FALL_END)] {
        floor_piece(lo, hi, START, end, HEIGHT, 0.);
        floor_piece(lo, hi, end, APRON + 40., 0., 0.);
    }
    floor_piece(560., 612., START, 980., HEIGHT, 0.);
    floor_piece(560., 612., 980., APRON + 40., 0., 0.);
    rails(|pts, t| {
        for pair in pts.windows(2) {
            let [(x, z), (a, b)] = [pair[0], pair[1]];
            s.insert(shape(
                ColliderBuilder::cuboid(3., 53., (x - a).hypot(z - b) * 0.5 + 0.5)
                    .translation(vector![(x + a) * 0.5, 48., (z + b) * 0.5])
                    .rotation(vector![0., (a - x).atan2(b - z), 0.])
                    .friction(0.06)
                    .restitution(0.45),
                t,
            ));
        }
    });
    s.insert(shape(
        ColliderBuilder::cylinder(17., 13.)
            .translation(vector![EYE.0, HEIGHT + 14., EYE.1])
            .restitution(0.85),
        Part::Eye,
    ));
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
    match i {
        0 | 1 => 22.,
        2 | 3 => 14.,
        4..=7 | 11..=14 => 18.,
        15 => 16.,
        _ => 10.,
    }
}
pub fn spinner_width(i: usize) -> f32 {
    if i == 0 { 18. } else { 26. }
}
