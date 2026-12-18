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
pub const VAULT: (f32, f32) = (280., 402.);
pub const WELL: (f32, f32) = (430., 375.);
pub const SPINNER: (f32, f32) = (157., 450.);
pub const JETS: [(f32, f32); 5] = [
    (157., 231.),
    (201., 153.),
    (236., 275.),
    (313., 178.),
    (348., 286.),
];
pub const BANK: [(f32, f32); 3] = [(237., 530.), (280., 530.), (323., 530.)];
pub const OUTER: &[(f32, f32)] = &[
    (0., APRON),
    (0., 190.),
    (3., 156.),
    (12., 123.),
    (26., 92.),
    (45., 65.),
    (70., 42.),
    (99., 24.),
    (131., 11.),
    (165., 3.),
    (199., 0.),
    (380., 0.),
    (425., 4.),
    (462., 13.),
    (499., 30.),
    (530., 52.),
    (558., 79.),
    (580., 111.),
    (596., 146.),
    (605., 182.),
    (608., 220.),
    (608., APRON),
];
pub const BOWL: &[(f32, f32)] = &[
    (104., 510.),
    (78., 390.),
    (66., 233.),
    (72., 178.),
    (91., 136.),
    (125., 102.),
    (167., 82.),
    (220., 74.),
    (350., 74.),
    (400., 81.),
    (445., 106.),
    (479., 146.),
    (494., 202.),
    (486., 370.),
    (456., 486.),
];
pub const POCKET: &[(f32, f32)] = &[
    (212., 537.),
    (215., 396.),
    (280., 346.),
    (345., 396.),
    (348., 537.),
];
pub fn floor(_x: f32, z: f32) -> f32 {
    HEIGHT * ((FOOT - z) / (FOOT - START)).clamp(0., 1.)
}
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
    Deck,
    Wall,
    Jet(usize),
    Sling(usize),
    Target(usize),
    Ball,
    Blade,
    Glass,
}
pub fn shape(b: ColliderBuilder, t: Part) -> Collider {
    let id = match t {
        Part::Deck => 0,
        Part::Wall => 1,
        Part::Blade => 2,
        Part::Ball => 3,
        Part::Glass => 4,
        Part::Jet(i) => 10 + i,
        Part::Sling(i) => 30 + i,
        Part::Target(i) => 40 + i,
    };
    b.user_data(id as u128).build()
}
pub fn part(c: &Collider) -> Part {
    match c.user_data as usize {
        0 => Part::Deck,
        1 => Part::Wall,
        2 => Part::Blade,
        3 => Part::Ball,
        4 => Part::Glass,
        10..=29 => Part::Jet(c.user_data as usize - 10),
        30..=31 => Part::Sling(c.user_data as usize - 30),
        i => Part::Target(i - 40),
    }
}
// Both the rail tooling and the physical walls consume this list.

pub fn rails(mut line: impl FnMut(&[(f32, f32)], Part)) {
    line(OUTER, Part::Wall);
    line(&[(560., APRON), (560., GATE)], Part::Wall);
    line(&BOWL[..=7], Part::Wall);
    line(&BOWL[8..], Part::Wall);
    line(POCKET, Part::Wall);
    for side in 0..2 {
        for rail in [RETURN, EXIT, &SLING[..3]] {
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
    [23., 19., 21., 23., 16.][i]
}

// Hinged rail forms the inner wall of the orbit when closed.
pub fn diverter(from: Option<usize>) -> [(f32, f32); 2] {
    match from {
        Some(0) => [(260., 0.), BOWL[8]],
        Some(_) => [BOWL[7], (310., 0.)],
        None => [BOWL[7], BOWL[8]],
    }
}
pub fn rail([(x, z), (a, b)]: [(f32, f32); 2], part: Part) -> Collider {
    shape(
        ColliderBuilder::cuboid(3., 53., (x - a).hypot(z - b) * 0.5 + 0.5)
            .translation(vector![(x + a) * 0.5, 48., (z + b) * 0.5])
            .rotation(vector![0., (a - x).atan2(b - z), 0.])
            .friction(0.06)
            .restitution(if z < 220. { 0.09 } else { 0.41 }),
        part,
    )
}
