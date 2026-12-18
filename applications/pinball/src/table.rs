//! Cabinet dimensions in millimetres. The inclines share a level rear deck.
use super::*;

pub const HEIGHT: f32 = 42.;
pub const START: f32 = 300.;
pub const APRON: f32 = 1120.;
pub const WALL: f32 = 560.;
pub const SHOOTER: f32 = 584.;
pub const HINGE: f32 = 985.;
pub const BAT: f32 = 105.;
pub const PIVOTS: [f32; 2] = [160., 400.];
pub const UPPER: f32 = 270.;
pub const VAULT: (f32, f32) = (504., 510.);
pub const MOUTH: f32 = 580.;
pub const SPINNERS: [(f32, f32); 3] = [(43., 561.), (280., 473.), (505., 589.)];
pub const LOCK: (f32, f32) = (280., 556.);
pub const JETS: [(f32, f32); 13] = [
    (139., 132.),
    (215., 145.),
    (185., 179.),
    (435., 128.),
    (351., 145.),
    (375., 179.),
    (153., 530.),
    (391., 529.),
    (201., 423.),
    (361., 421.),
    (147., 352.),
    (477., 361.),
    (266., 384.),
];
pub const BANK: [f32; 6] = [153., 189., 225., 335., 371., 407.];
pub const LINE: f32 = 648.;
pub const SLING: [(f32, f32); 4] = [(106., 812.), (99., 891.), (179., 926.), (106., 812.)];
pub const RETURN: [(f32, f32); 5] = [
    (47., 806.),
    (44., 892.),
    (58., 932.),
    (100., 956.),
    (160., 977.),
];
pub const CHUTE: [(f32, f32); 8] = [
    (560., 1110.),
    (560., 159.),
    (554., 121.),
    (535., 86.),
    (504., 62.),
    (466., 50.),
    (364., 50.),
    (320., 73.),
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
pub const LANES: [f32; 3] = [245., 280., 315.];
pub const SPLIT: [(f32, f32); 6] = [
    (88., 580.),
    (88., 302.),
    (80., 254.),
    (67., 202.),
    (74., 157.),
    (94., 116.),
];
pub const DEFLECTOR: [(f32, f32); 3] = [(0., 650.), (53., 737.), (0., 785.)];
pub const EXIT: [(f32, f32); 4] = [(0., 874.), (10., 933.), (46., 1000.), (140., 1092.)];
pub const GUIDE: [(f32, f32); 4] = [(88., 580.), (108., 608.), (133., 628.), (133., 648.)];
pub fn floor(x: f32, z: f32) -> f32 {
    if x > WALL {
        return HEIGHT * ((980. - z) / (980. - START)).clamp(0., 1.);
    }
    let end = if x < 88. { MOUTH } else { 470. };
    HEIGHT * ((end - z) / (end - START)).clamp(0., 1.)
}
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
    Save,
}
pub fn shape(b: ColliderBuilder, t: Part) -> Collider {
    let id = match t {
        Part::Deck => 0,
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
        1 => Part::Wall,
        2 => Part::Blade,
        3 => Part::Ball,
        4 => Part::Glass,
        5 => Part::Save,
        10..=22 => Part::Jet(c.user_data as usize - 10),
        30..=31 => Part::Sling(c.user_data as usize - 30),
        i => Part::Target(i - 40),
    }
}
// Both the rail tooling and the physical walls consume this list.
pub fn rails(mut line: impl FnMut(&[(f32, f32)], Part)) {
    line(&OUTER, Part::Wall);
    line(&CHUTE, Part::Wall);
    line(&SPLIT, Part::Wall);
    line(&GUIDE, Part::Wall);
    line(&[(68., 202.), (107., 239.), (160., 262.)], Part::Wall);
    line(
        &[(560., 161.), (515., 205.), (453., 243.), (400., 262.)],
        Part::Wall,
    );
    line(
        &[
            (478., 508.),
            (481., 475.),
            (496., 453.),
            (532., 435.),
            (560., 410.),
        ],
        Part::Wall,
    );
    for side in 0..2 {
        for rail in [
            &RETURN[..],
            &DEFLECTOR,
            &EXIT,
            &SLING[1..3],
            &[(226., 82.), (226., 109.)],
            &[(265., 86.), (265., 113.)],
        ] {
            let path = rail
                .iter()
                .map(|&(x, z)| (mirror(x, side), z))
                .collect::<Vec<_>>();
            line(&path, Part::Wall);
        }
        line(
            &SLING[..2]
                .iter()
                .map(|&(x, z)| (mirror(x, side), z))
                .collect::<Vec<_>>(),
            Part::Wall,
        );
        line(
            &[(mirror(106., side), 812.), (mirror(179., side), 926.)],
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
    for (lo, hi, end) in [(-5., 88., MOUTH), (88., 560., 470.)] {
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
    if i < 6 {
        15.
    } else if i >= 10 {
        17.
    } else {
        21.
    }
}
