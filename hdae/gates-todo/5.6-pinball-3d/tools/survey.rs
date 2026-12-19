#[test]
fn frontier_survey() {
    for right in [true, false] {
        for speed in [180, 240, 300, 360, 420, 480] {
            for delay in 1..=65 {
                let mut g = shot(right, 128., 578., speed as f32, 210.);
                if std::env::var_os("HOOD").is_some() {
                    for (x, z, w, d) in [
                        (325., 410., 3., 32.),
                        (277., 378., 49., 3.),
                        (229., 409., 3., 31.),
                    ] {
                        g.shapes.insert(shape(
                            ColliderBuilder::cuboid(w, 35., d).translation(vector![x, 35., z]),
                            Part::Wall,
                        ));
                    }
                }
                if std::env::var_os("BANKS").is_some() {
                    for (j, x) in [50., 80., 110., 244., 274., 304.].into_iter().enumerate() {
                        let z = if j < 3 { 374. } else { 440. };
                        g.shapes.insert(shape(
                            ColliderBuilder::cuboid(14.9, 12., 3.).translation(vector![x, 12., z]),
                            Part::Contact(j % 3),
                        ));
                    }
                }
                let mut prev = g.positions().next().unwrap();
                let mut xs = [-1.; 4];
                let mut drive = false;
                for t in 0..500 {
                    g.pressed[usize::from(right)] = (delay..delay + 30).contains(&t);
                    g.step();
                    drive |= g.rules.drive > 0;
                    if g.rules.contacts != 0 && std::env::var_os("BANKS").is_some() {
                        let p = g.positions().next().unwrap();
                        println!(
                            "HIT {} {speed} {delay} {} {:.1} {:.1}",
                            if right { "R" } else { "L" },
                            g.rules.contacts,
                            p.x,
                            p.z
                        );
                        break;
                    }
                    if matches!(g.balls[0].state, Hold::Mine(_)) {
                        println!("MINE {} {speed} {delay}", if right { "R" } else { "L" });
                    }
                    if g.ready() || g.balls[0].on_mesa || !matches!(g.balls[0].state, Hold::Free) {
                        break;
                    }
                    let p = g.positions().next().unwrap();
                    for (i, z) in [440., 410., 374., 346.].into_iter().enumerate() {
                        if xs[i] < 0. && prev.z > z && p.z <= z {
                            xs[i] = prev.x + (p.x - prev.x) * (prev.z - z) / (prev.z - p.z);
                        }
                    }
                    prev = p;
                }
                println!(
                    "PATH {} {speed} {delay} {:.1} {:.1} {:.1} {:.1} {}",
                    if right { "R" } else { "L" },
                    xs[0],
                    xs[1],
                    xs[2],
                    xs[3],
                    u8::from(drive && g.balls[0].on_mesa)
                );
            }
        }
    }
}

#[test]
fn cross_feed() {
    for delay in 0..=100 {
        let mut g = shot(false, MINE.0, MINE.1, 0., 0.);
        for _ in 0..TRANSFER + LIFT_TICKS + 2 {
            g.step();
        }
        for t in 0..180 {
            g.pressed[1] = (delay..delay + 18).contains(&t);
            g.step();
            let p = g.positions().next().unwrap();
            if p.x < 144. || p.z > 380. || g.ready() {
                println!("FEED {delay} {t} {:.1} {:.1}", p.x, p.z);
                break;
            }
        }
    }
}
