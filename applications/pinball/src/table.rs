//! Physical layout in millimetres. X runs across the cabinet, Z towards the player.
use super::*;

pub const SLING: [(f32, f32); 5] = [
    (80., 465.),
    (75., 502.),
    (79., 519.),
    (91., 531.),
    (115., 538.),
];
pub const MESA: f32 = 41.;
pub const JETS: [(f32, f32, f32); 6] = [
    (107., MESA, 23.),
    (154., MESA, 46.),
    (209., MESA, 72.),
    (103., 0., 210.),
    (204., 0., 196.),
    (227., 0., 260.),
];
pub const PADS: [(f32, f32); 2] = [(81., 90.), (177., 122.)];
include!("../data/frontier.rs");
pub const COIL: (f32, f32) = LIFT;
pub const STARS: [f32; 3] = [111., 141., 171.];
pub const BAT: f32 = 95.;
pub const PIVOTS: [f32; 2] = [86., 314.];
pub const HINGE: f32 = 610.;
pub const SHOOTER: f32 = 422.;
pub const REST: f32 = 0.48;
pub const RAISED: f32 = -0.54;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Deck,
    Wall,
    Teal,
    Amber,
    Jet(usize),
    Star(usize),
    Sling,
    Blade,
    Post,
    Ball,
    Glass,
    Contact(usize),
    Housing,
}
pub fn shape(builder: ColliderBuilder, part: Part) -> Collider {
    let tag = match part {
        Part::Deck => 0,
        Part::Wall => 1,
        Part::Teal => 2,
        Part::Amber => 3,
        Part::Jet(i) => 10 + i,
        Part::Star(i) => 20 + i,
        Part::Sling => 4,
        Part::Blade => 5,
        Part::Post => 6,
        Part::Ball => 7,
        Part::Glass => 8,
        Part::Housing => 9,
        Part::Contact(i) => 30 + i,
    };
    builder.user_data(tag as u128).build()
}
pub fn part(c: &Collider) -> Part {
    match c.user_data as usize {
        0 => Part::Deck,
        1 => Part::Wall,
        2 => Part::Teal,
        3 => Part::Amber,
        4 => Part::Sling,
        5 => Part::Blade,
        6 => Part::Post,
        7 => Part::Ball,
        8 => Part::Glass,
        9 => Part::Housing,
        i @ 30..=32 => Part::Contact(i - 30),
        i @ 10..=15 => Part::Jet(i - 10),
        i @ 20..=22 => Part::Star(i - 20),
        _ => unreachable!(),
    }
}
fn fence(s: &mut ColliderSet, points: &[(f32, f32)], base: f32, h: f32, kind: Part) {
    for pair in points.windows(2) {
        let [(x, z), (u, v)] = [pair[0], pair[1]];
        let d = libm::hypotf(u - x, v - z);
        s.insert(shape(
            ColliderBuilder::cuboid(2.5, h / 2., d / 2. + 0.65)
                .translation(vector![(x + u) / 2., base + h / 2., (z + v) / 2.])
                .rotation(vector![0., libm::atan2f(u - x, v - z), 0.])
                .friction(0.09)
                .restitution(if kind == Part::Sling { 0.88 } else { 0.43 }),
            kind,
        ));
    }
}
pub fn build(s: &mut ColliderSet) {
    use Part::*;
    s.insert(shape(
        ColliderBuilder::cuboid(225., 6., 356.)
            .translation(vector![220., -6., 350.])
            .friction(0.22),
        Deck,
    ));
    fence(
        s,
        &[
            (0., 705.),
            (0., 0.),
            (348., 0.),
            (381., 6.),
            (412., 23.),
            (434., 52.),
            (444., 92.),
            (444., 690.),
        ],
        0.,
        85.,
        Wall,
    );
    fence(
        s,
        &[
            (400., 690.),
            (400., 91.),
            (393., 62.),
            (373., 46.),
            (345., 40.),
            (317., 44.),
            (290., 65.),
            (300., 77.),
        ],
        0.,
        49.,
        Wall,
    );
    // Top of the shooter sweeps around to the rear of the main jets.
    fence(s, &[(236., 0.), (236., 95.), (225., 127.)], 0., 95., Wall);
    // The raised floor rests on a solid plinth with a sloped front edge.
    s.insert(shape(
        ColliderBuilder::cuboid(118., MESA / 2., 79.)
            .translation(vector![118., MESA / 2., 79.])
            .friction(0.28),
        Teal,
    ));
    let lift = libm::hypotf(320. - 158., MESA);
    let pitch = libm::atan2f(MESA, 162.);
    let center = vector![
        37.,
        MESA / 2. - 4. * libm::cosf(pitch),
        239. - 4. * libm::sinf(pitch)
    ];
    s.insert(shape(
        ColliderBuilder::cuboid(37., 4., lift / 2.)
            .rotation(vector![pitch, 0., 0.])
            .translation(center)
            .friction(0.22),
        Teal,
    ));
    for pair in CHUTE.windows(2) {
        let [(z, l, r), (z2, l2, r2)] = [pair[0], pair[1]];
        let h = (320. - z).min(162.) * MESA / 162.;
        for (x, x2) in [(l, l2), (r, r2)] {
            fence(s, &[(x, z), (x2, z2)], 0., h + 11., Teal);
        }
    }
    fence(s, &[(74., 151.), (74., 298.), (87., 325.)], 0., 38., Teal);
    fence(
        s,
        &[(0., 124.), (18., 92.), (51., 65.), (86., 54.), (86., 0.)],
        MESA,
        34.,
        Teal,
    );
    // Both mouths drain into the same low launcher.
    fence(
        s,
        &[(121., 158.), (146., 139.), (165., 158.)],
        MESA,
        28.,
        Teal,
    );
    fence(s, &[(215., 158.), (236., 118.)], MESA, 31., Teal);
    // Accelerator entrance and outside bank. The capture is at the end
    // of the bend, with a clear diagonal shot back towards the main jets.
    fence(
        s,
        &[
            (344., 252.),
            (351., 240.),
            (354., 183.),
            (346., 151.),
            (319., 131.),
        ],
        0.,
        34.,
        Amber,
    );
    fence(
        s,
        &[
            (400., 174.),
            (393., 138.),
            (366., 103.),
            (332., 83.),
            (303., 79.),
        ],
        0.,
        38.,
        Amber,
    );
    for (i, (x, y, z)) in JETS.into_iter().enumerate() {
        s.insert(shape(
            ColliderBuilder::cylinder(15., if i < 3 { 15. } else { 21. })
                .translation(vector![x, y + 15., z])
                .restitution(0.65),
            Jet(i),
        ));
    }
    for (i, (x, z)) in CONTACTS.into_iter().enumerate() {
        s.insert(shape(
            ColliderBuilder::cuboid(9., 12., 4.)
                .translation(vector![x, 12., z])
                .restitution(0.76),
            Contact(i),
        ));
    }
    {
        let (x, z) = TURRET;
        s.insert(shape(
            ColliderBuilder::cylinder(17., 18.)
                .translation(vector![x, 17., z])
                .restitution(0.52),
            Housing,
        ));
    }
    for sign in [1., -1.] {
        let mirror = |x| 200. + sign * (x - 200.);
        let path =
            |pts: &[(f32, f32)]| pts.iter().map(|&(x, z)| (mirror(x), z)).collect::<Vec<_>>();
        fence(
            s,
            &path(&[
                (41., 468.),
                (41., 535.),
                (45., 559.),
                (62., 589.),
                (86., 601.),
            ]),
            0.,
            29.,
            Wall,
        );
        fence(s, &path(&SLING), 0., 27., Wall);
        fence(s, &path(&[SLING[0], SLING[4]]), 0., 28., Sling);
        fence(
            s,
            &path(&[(0., 554.), (9., 596.), (77., 673.)]),
            0.,
            32.,
            Wall,
        );
    }
    // The cabinet glass contains airborne ramp shots above the banked corner.
    s.insert(shape(
        ColliderBuilder::cuboid(227., 3., 356.)
            .translation(vector![222., 98., 350.])
            .restitution(0.15),
        Glass,
    ));
}
