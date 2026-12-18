use super::*;

// A repeatable feed from the inlane. Stop when this same ball returns.
fn feed(side: usize, delay: u32, open: bool) -> Rig {
    let mut g = Rig::default();
    if open {
        g.rules.bank = 7;
        g.rules.boost = 2;
    }
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![mirror(72., side), 12., 878.], true);
    body.set_linvel(vector![0., 0., 400.], true);
    let mut entered = false;
    for tick in 0..1150 {
        g.pressed[side] = (delay..delay + 24).contains(&tick);
        g.step();
        if g.ready() {
            break;
        }
        let p = g.positions().next().unwrap();
        if !entered && g.balls[0].stroke > 0 {
            let h = g.bodies[g.balls[0].id].colliders()[0];
            for pair in g
                .narrow
                .contact_pairs_with(h)
                .filter(|p| p.has_any_active_contact)
            {
                let other = if pair.collider1 == h {
                    pair.collider2
                } else {
                    pair.collider1
                };
                let c = &g.shapes[other];
                assert!(
                    part(c) == Part::Deck || c.parent() == Some(g.bats[side]),
                    "banked shot {side} {delay} {:?}",
                    part(c)
                );
            }
            entered = p.z < 555.;
        }
        if entered && p.z >= 875. {
            break;
        }
    }
    assert!(entered, "{side} {delay}");
    assert_eq!(g.rules.searches, 0);
    g
}

#[test]
fn seven_shots() {
    for side in 0..2 {
        for delay in 202..=210 {
            let g = feed(side, delay, false);
            assert_eq!(g.rules.routes[1 - side], 1);
            let p = g.positions().next().unwrap();
            assert!((58.0..91.).contains(&mirror(p.x, side)));
        }
    }
    for delay in 162..=165 {
        assert!(feed(0, delay, false).rules.turns > 0);
        assert_eq!(feed(1, delay, false).rules.wells, 1);
    }
    for (side, delay, bit) in [(1, 185, 1), (0, 180, 2), (0, 185, 4)] {
        let g = feed(side, delay, false);
        assert_eq!(g.rules.bank, bit);
        assert!(g.shapes[g.door].is_enabled());
        assert_eq!(g.rules.collections, 0);
    }
}
#[test]
fn vault_pays_once_then_closes() {
    let g = feed(0, 180, true);
    assert_eq!(g.rules.collections, 1);
    assert_eq!(g.rules.score, 100000);
    assert_eq!(g.rules.prize(), 25000);
    assert_eq!(g.rules.bank, 0);
    assert!(g.shapes[g.door].is_enabled());
}
#[test]
fn loop_to_loop() {
    for side in 0..2 {
        let mut g = feed(side, 206, false);
        for _ in 0..1000 {
            let p = g.positions().next().unwrap();
            if p.z > 940. && mirror(p.x, side) > 258. {
                g.flip(side);
            }
            g.step();
            if g.ready() || g.rules.routes[1 - side] == 2 {
                break;
            }
        }
        assert_eq!(g.rules.routes[1 - side], 2);
        assert_eq!(g.rules.prize(), 100000);
        assert_eq!(g.rules.message, "LOOP COMBO");
    }
}
#[test]
fn cradle_and_release() {
    for side in 0..2 {
        let mut g = feed(side, 206, false);
        g.flip(side);
        for _ in 0..900 {
            g.step();
        }
        assert!(horizontal(g.positions().next().unwrap(), pivot(side)) < 28.);
        g.pressed[side] = false;
        for _ in 0..400 {
            g.step();
        }
        assert!(g.ready());
        assert_eq!(g.rules.searches, 0);
    }
}
#[test]
fn ball_save_and_game_over() {
    let mut g = Rig::default();
    for turn in 1..=3 {
        for saved in [false, true] {
            assert!(g.ready());
            assert_eq!(g.turn, turn);
            assert_eq!(g.rules.saved, saved);
            g.charge();
            for _ in 0..200 {
                g.step();
            }
            g.release();
            for _ in 0..2200 {
                g.step();
                if g.ready() || g.over() {
                    break;
                }
            }
        }
    }
    assert!(g.over());
}
#[test]
fn weak_launch_can_retry() {
    let mut g = Rig::default();
    g.charge();
    g.release();
    for _ in 0..600 {
        g.step();
    }
    assert!(g.ready());
    assert_eq!(g.turn, 1);
    assert_eq!(g.rules.score, 0);
}
fn play(pull: usize, auto: bool) -> Rig {
    let mut g = Rig::default();
    g.charge();
    for _ in 0..pull {
        g.step();
    }
    g.release();
    let mut trigger = 0;
    let mut n = 0;
    for tick in 0..7200 {
        if auto && tick >= trigger {
            g.pressed = [false; 2];
            let p = g.positions().next().unwrap();
            if p.z > 940.
                && p.z < 1010.
                && (130.0..430.).contains(&p.x)
                && g.bodies[g.balls[0].id].linvel().z > 0.
            {
                let side = usize::from(p.x > 280.);
                if mirror(p.x, side) > 195. + ((pull + 7 * n) % 70) as f32 {
                    g.pressed[side] = true;
                    trigger = tick + 23;
                    n += 1;
                }
            }
        }
        g.step();
        if g.ready() || g.over() {
            break;
        }
    }
    g
}
#[test]
#[ignore]
fn audit() {
    for auto in [false, true] {
        let mut totals = [0; 8];
        for pull in 72..=240 {
            let g = play(pull, auto);
            if !auto {
                assert!(g.ready(), "idle pull {pull}");
            }
            let r = &g.rules;
            if r.searches > 0 || (!auto && !g.ready()) {
                println!("bad {pull} {:?}", g.positions().next());
            }
            for (n, k) in totals.iter_mut().zip([
                r.searches,
                r.hits,
                r.routes[0],
                r.routes[1],
                r.wells,
                r.turns,
                r.bank.count_ones(),
                r.collections,
            ]) {
                *n += k
            }
        }
        println!("auto={auto} {totals:?}");
        assert_eq!(totals[0], 0);
        if auto {
            assert!(totals[1..].iter().all(|&n| n > 0));
        }
    }
}

#[test]
fn upper_left_passage() {
    for (x, z) in [(108.41, 202.13), (91.39, 173.02)] {
        let mut g = Rig::default();
        let p = vector![x, HEIGHT + RADIUS, z];
        g.spawn(p, Vector::zeros(), Hold::Free);
        for _ in 0..360 {
            g.step();
        }
        assert!((g.positions().last().unwrap() - p).norm() > 35.);
        assert_eq!(g.rules.searches, 0);
    }
}

#[test]
fn first_launch_can_be_caught_and_aimed() {
    let mut g = Rig::default();
    g.charge();
    for _ in 0..200 {
        g.step();
    }
    g.release();
    g.flip(0);
    for _ in 0..990 {
        g.step();
    }
    assert!(horizontal(g.positions().next().unwrap(), pivot(0)) < 28.);
    for tick in 0..480 {
        g.pressed[0] = (228..252).contains(&tick);
        g.step();
    }
    assert_eq!(g.rules.bank, 2);
}
