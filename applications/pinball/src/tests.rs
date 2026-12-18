use super::*;
fn shot(right: bool, x: f32, z: f32, dx: f32, dz: f32) -> Rig {
    let mut g = Rig::default();
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![if right { 400. - x } else { x }, RADIUS, z], true);
    body.set_linvel(vector![if right { -dx } else { dx }, 0., dz], true);
    g
}
// A rolling feed just above a blade. After release, only button inputs
// change. All transfers, including the elevated exits, use normal physics.
#[derive(Default, Debug)]
struct Trace {
    stars: u8,
    pads: u8,
    exits: u8,
    top: bool,
    coil: bool,
    mine: bool,
    post: bool,
}
fn replay(right: bool, speed: f32, delay: u32) -> Trace {
    let mut t = Trace::default();
    let mut g = shot(right, 128., 578., speed, 210.);
    g.rules.stars = 7;
    g.rules.contacts = 7;
    for tick in 0..1000 {
        g.pressed[usize::from(right)] = (delay..delay + 30).contains(&tick);
        g.step();
        if g.ready() {
            break;
        }
        let p = g.positions().next().unwrap();
        t.stars |= g.rules.stars;
        t.pads |= g.rules.pads;
        t.top |= g.rules.flash[..3].iter().any(|&n| n > 0);
        t.coil |= g.countdown().is_some();
        t.mine |= matches!(g.balls[0].state, Hold::Mine(_));
        t.post |= g.shapes[g.post].is_enabled();
        if matches!(g.balls[0].state, Hold::Turret(0)) {
            t.exits |= if p.x < 145. { 1 } else { 2 };
        }
    }
    t
}
#[test]
fn both_mesa_mouths_feed_the_turret() {
    let left = replay(true, 300., 56);
    let right = replay(true, 360., 48);
    assert!(
        left.exits & 1 != 0 && right.exits & 2 != 0,
        "{left:?} {right:?}"
    );
    assert!(right.top && right.pads == 3, "{right:?}");
}
#[test]
fn cross_shots() {
    assert!(replay(true, 480., 34).coil);
    assert!(replay(false, 180., 45).mine);
    // All six faces can be struck individually from a rolling opposite feed.
    for (right, shots) in [
        (true, [(300, 56), (180, 55), (180, 45)]),
        (false, [(180, 48), (180, 55), (240, 3)]),
    ] {
        for (j, (speed, delay)) in shots.into_iter().enumerate() {
            let mut g = shot(right, 128., 578., speed as f32, 210.);
            for t in 0..500 {
                g.pressed[usize::from(right)] = (delay..delay + 30).contains(&t);
                g.step();
                if g.rules.stars | g.rules.contacts != 0 || g.ready() {
                    break;
                }
            }
            assert_eq!(
                if right {
                    g.rules.stars
                } else {
                    g.rules.contacts
                },
                1 << j,
                "{right} {speed}/{delay}"
            );
        }
    }
}
#[test]
fn timed_post_and_reset() {
    let mut g = shot(false, 200., 607., 0., 300.);
    for i in 0..3 {
        g.rules.star(i);
    }
    for _ in 0..34 {
        g.step();
    }
    assert!(g.bodies[g.balls[0].id].linvel().z < 0.);
    g.rules.shield = 1;
    g.step();
    assert!(!g.shapes[g.post].is_enabled());
    assert_eq!(g.rules.stars, 7);
}
#[test]
fn capture_countdown_and_bonus() {
    for count in 0..3 {
        let mut g = shot(false, COIL.0, COIL.1, 0., 0.);
        g.rules.captures = count;
        if count == 2 {
            g.rules.pads = 3;
            g.rules.oil = 1;
            g.rules.satellite = true;
        }
        g.step();
        for n in [3, 2, 1] {
            assert_eq!(g.countdown(), Some(n));
            for _ in 0..144 {
                g.step();
            }
        }
        assert_eq!(g.countdown(), None);
        if count == 2 {
            for _ in 0..72 {
                g.step();
            }
        }
        assert_eq!(g.balls.len(), if count == 2 { 3 } else { 1 });
        for _ in 0..40 {
            g.step();
        }
        if count != 2 {
            assert!(g.rules.flash[3..].iter().any(|&t| t > 0));
        }
        if count == 2 {
            let id = g.balls[1].id;
            g.bodies[id].set_translation(vector![200., 14., 704.], true);
            g.step();
            assert_eq!(g.turn, 1);
            assert_eq!(g.balls.len(), 2);
        }
    }
}
#[test]
fn overdrive_orders_and_expiry() {
    for first in [true, false] {
        let mut r = Rules {
            reactor: true,
            ..Rules::default()
        };
        if first {
            r.capture();
        }
        r.pad(0);
        r.pad(1);
        if !first {
            r.capture();
        }
        assert_eq!(r.overdrive, 4800);
        assert_eq!(r.multiplier(), 4);
        if first {
            let before = r.score;
            r.mine();
            assert_eq!(r.score - before, 200000);
        } else {
            for _ in 0..4800 {
                r.tick();
            }
            let before = r.score;
            r.mine();
            assert_eq!(r.score - before, 5000);
        }
        assert_eq!(r.overdrive, 0);
    }
}
#[test]
fn launch_sweep() {
    let pulls = if cfg!(debug_assertions) {
        vec![0, 80, 120, 240]
    } else {
        (0..=240).step_by(3).collect()
    };
    for pull in pulls {
        let mut g = Rig::default();
        g.charge();
        for _ in 0..pull {
            g.step();
        }
        g.release();
        for _ in 0..4800 {
            g.step();
            if g.ready() {
                break;
            }
        }
        assert!(
            g.ready(),
            "stalled at {pull} ticks {:?}",
            g.positions().next()
        );
        if pull <= 80 {
            assert_eq!(g.turn, 1);
        } else if pull >= 120 {
            assert_eq!(g.turn, 2);
        }
    }
}
#[test]
fn game_ends_after_three_drains() {
    let mut g = Rig::default();
    for _ in 0..3 {
        g.charge();
        g.release();
        let id = g.balls[0].id;
        g.balls[0].launch = false;
        g.bodies[id].set_linvel(Vector::zeros(), true);
        g.bodies[id].set_translation(vector![200., 14., 704.], true);
        g.step();
    }
    assert!(g.over());
}
#[test]
fn cradle() {
    let mut g = shot(false, 114., 489., 0., 0.);
    g.pressed[0] = true;
    for _ in 0..900 {
        g.step();
    }
    assert!(g.bodies[g.balls[0].id].linvel().norm() < 2.);
    assert_ne!(g.rules.message, "BALL SEARCH");
    assert!(!g.ready());
    g.pressed[0] = false;
    for _ in 0..120 {
        g.step();
    }
    assert!(g.ready() || g.positions().next().unwrap().z > 590.);
}
#[test]
fn repeated_flips_release_without_a_reset() {
    let pulls = if cfg!(debug_assertions) {
        vec![168]
    } else {
        (96..=240).step_by(4).collect()
    };
    for pull in pulls {
        check_free_play(pull, 565 + (pull % 11) * 5);
    }
}

fn check_free_play(pull: u32, threshold: u32) {
    let mut g = Rig::default();
    g.charge();
    for _ in 0..pull {
        g.step();
    }
    g.release();
    let mut flip = [0; 2];
    let mut origin = Vector::zeros();
    let mut dwell = 0;
    for _ in 0..7200 {
        let p = g.positions().next().unwrap();
        if (p - origin).norm() > 35. {
            origin = p;
            dwell = 0;
        }
        dwell += 1;
        if dwell > 720 {
            g.pressed = [false; 2];
            for _ in 0..(g.rules.shield + 720) {
                g.step();
                if g.ready() || (g.positions().next().unwrap() - origin).norm() >= 35. {
                    return;
                }
            }
            panic!("stalled after {pull} ticks at threshold {threshold} near {origin:?}");
        }
        press_on_feed(&mut g, &mut flip, threshold as f32);
        g.step();
        if g.ready() {
            return;
        }
    }
}
#[test]
fn nudge_has_a_cooldown() {
    let mut g = shot(false, 130., 380., 0., 0.);
    g.ticks = 240;
    g.nudge();
    g.nudge();
    let v = g.bodies[g.balls[0].id].linvel();
    assert_eq!((v.x, v.z), (240., -290.));
}
// The replay controller observes the lead ball and presses one key. It
// cannot reposition a ball, change velocities or award points.
fn press_on_feed(g: &mut Rig, flip: &mut [u32; 2], threshold: f32) {
    let p = g.positions().next().unwrap();
    let v = g.bodies[g.balls[0].id].linvel();
    if p.z > threshold && p.z < 635. && p.x > 85. && p.x < 315. && v.z > 0. {
        let k = usize::from(p.x > 200.);
        if flip[k] == 0 {
            flip[k] = 55;
        }
    }
    for (i, t) in flip.iter_mut().enumerate() {
        g.pressed[i] = *t > 28;
        if *t > 0 {
            *t -= 1;
        }
    }
}
#[test]
fn full_game_routes_from_the_plunger() {
    for (pull, threshold) in [(130, 605.), (117, 584.), (143, 598.)] {
        let mut g = Rig::default();
        g.charge();
        for _ in 0..pull {
            g.step();
        }
        g.release();
        let mut flip = [0; 2];
        let mut shield = false;
        for _ in 0..7200 {
            press_on_feed(&mut g, &mut flip, threshold);
            g.step();
            shield |= g.rules.shield > 0;
            if g.ready() {
                break;
            }
        }
        if pull == 130 {
            assert!(shield && g.rules.stars == 7);
        } else if pull == 117 {
            assert!(g.rules.contacts == 7 && g.rules.oil > 0);
        } else {
            assert!(g.rules.satellite && g.rules.pads != 0);
        }
    }
}
#[test]
fn contact_with_draining_ball() {
    let mut g = shot(false, 200., 679., 0., 80.);
    g.spawn(vector![200., RADIUS, 704.], Vector::zeros(), Hold::Free);
    g.step();
    assert_eq!(g.balls.len(), 1);
    assert_ne!(g.rules.message, "BALL SEARCH");
    assert!(!g.ready());
    assert_eq!(g.turn, 1);
}

// Opt in to the longer release sweep with FRONTIER_SOAK=1. Every run
// starts at the plunger. Stop all inputs after a suspected stall and
// allow any deliberate lock, catch or center post to expire.
#[test]
fn launch_and_flip_matrix() {
    if std::env::var_os("FRONTIER_SOAK").is_none() {
        // Regressions from the original hinge and rear corner.
        for (pull, threshold) in [(115, 593), (117, 621), (124, 623), (141, 612), (177, 611)] {
            check_free_play(pull, threshold);
        }
        return;
    }
    std::thread::scope(|scope| {
        for worker in 0..4 {
            scope.spawn(move || {
                for pull in (108..=240).skip(worker).step_by(4) {
                    for threshold in 554..=626 {
                        check_free_play(pull, threshold);
                    }
                }
            });
        }
    });
}
#[test]
fn search_unseats_a_balanced_ball_without_resetting() {
    let mut g = shot(false, 41., 456., 0., 0.);
    for _ in 0..640 {
        g.step();
    }
    assert_eq!(g.rules.message, "BALL SEARCH");
    assert!(!g.ready());
    assert_eq!(g.turn, 1);
    assert!(g.positions().next().unwrap().x < 200.);
}
#[test]
fn turret_rolling() {
    for tick in 0..SWEEP_PERIOD {
        let mut g = shot(false, 125., 151., 0., 0.);
        g.balls[0].state = Hold::Turret(LOAD_TICKS);
        g.bodies[g.balls[0].id].set_enabled(false);
        g.ticks = tick;
        g.pressed[0] = true;
        g.step();
        assert_eq!(g.balls[0].state, Hold::Free);
        let b = &g.bodies[g.balls[0].id];
        assert!((b.linvel() - aim(g.ticks) * SHOT_SPEED).norm() < 0.01);
        assert!((b.linvel() + b.angvel().cross(&vector![0., -RADIUS, 0.])).norm() < 0.01);
        for _ in 0..12 {
            g.step();
            let b = &g.bodies[g.balls[0].id];
            assert!(
                b.translation().y <= RADIUS + 0.1 && b.linvel().y < 3.,
                "{tick} {:?} {:?}",
                b.translation(),
                b.linvel()
            );
        }
    }
}

#[test]
fn mine_cycles_once_then_feeds_upper_blade() {
    let mut g = shot(false, MINE.0, MINE.1, 0., 0.);
    g.rules.contacts = 7;
    g.step();
    assert_eq!(g.rules.oil, 1);
    let mut prev = 0.;
    for tick in 0..TRANSFER + LIFT_TICKS {
        g.step();
        let p = g.positions().next().unwrap();
        if tick < TRANSFER {
            assert!(p.y < 0.);
            continue;
        }
        assert_eq!((p.x, p.z), LIFT);
        if tick <= TRANSFER + LIFT_TICKS / 2 {
            assert!(p.y >= prev);
        } else {
            assert!(p.y < prev);
        }
        prev = p.y;
    }
    for _ in 0..=GUIDE_TICKS {
        g.step();
    }
    assert_eq!(g.balls[0].state, Hold::Free);
    for _ in 0..16 {
        g.step();
    }
    g.pressed[1] = true;
    for _ in 0..18 {
        g.step();
    }
    g.pressed[1] = false;
    for _ in 0..35 {
        g.step();
    }
    assert!(g.rules.satellite);
}

#[test]
fn held_button_does_not_skip_aim_and_timeout_returns_to_deck() {
    let mut g = shot(false, 101., 150., 0., 440.);
    let id = g.balls[0].id;
    g.bodies[id].set_translation(vector![101., MESA + RADIUS, 150.], true);
    g.pressed[0] = true;
    for _ in 0..10 {
        g.step();
    }
    assert!(matches!(g.balls[0].state, Hold::Turret(_)));
    for _ in 0..AIM_TICKS - 10 {
        g.step();
    }
    assert!(g.aiming());
    for _ in 0..10 {
        g.step();
    }
    assert_eq!(g.balls[0].state, Hold::Free);
    assert!(g.bodies[id].translation().y <= RADIUS + 0.1);
}

#[test]
fn rollovers_score_once_per_crossing() {
    let mut g = shot(false, ROLLS[0].0, ROLLS[0].1, 0., 0.);
    for (x, z) in ROLLS {
        g.bodies[g.balls[0].id].set_translation(vector![x, RADIUS, z], true);
        for _ in 0..4 {
            g.step();
        }
    }
    assert_eq!(g.rules.score, 5750);
    assert_eq!(g.rules.rolls, 0);
}

#[test]
fn occupied_turret_exit_delays_the_release() {
    let mut g = shot(false, 140., 160., 0., 0.);
    let id = g.balls[0].id;
    g.balls[0].state = Hold::Turret(AIM_TICKS);
    g.bodies[id].set_enabled(false);
    g.spawn(
        vector![TURRET.0, RADIUS, TURRET.1] + aim(1) * BARREL,
        Vector::zeros(),
        Hold::Free,
    );
    g.step();
    assert!(g.aiming());
    g.bodies[g.balls[1].id].set_translation(vector![201., RADIUS, 450.], true);
    g.step();
    assert_eq!(g.balls[0].state, Hold::Free);
}

#[test]
fn relay_bank_and_spinner() {
    let mut g = shot(false, SPINNERS[0].0, SPINNERS[0].1, 0., 0.);
    for _ in 0..10 {
        g.step();
    }
    assert_eq!(g.rules.score, 750);
    for (x, z) in CONTACTS {
        let b = &mut g.bodies[g.balls[0].id];
        b.set_translation(vector![x, RADIUS, z + 20.], true);
        b.set_linvel(vector![0., 0., -400.], true);
        for _ in 0..5 {
            g.step();
        }
    }
    assert_eq!(g.rules.message, "MINE OPEN");
}

#[test]
fn three_approaches_light_one_bullseye() {
    let mut g = shot(false, SIGNALS[0].0, SIGNALS[0].1, 0., 0.);
    let id = g.balls[0].id;
    for (x, z) in SIGNALS {
        g.bodies[id].set_translation(vector![x, RADIUS, z], true);
        for _ in 0..4 {
            g.step();
        }
    }
    assert_eq!(g.rules.signals, 7);
    assert_eq!(g.rules.score, 1500);
    g.bodies[id].set_translation(vector![BULL.0, RADIUS, BULL.1], true);
    for _ in 0..4 {
        g.step();
    }
    assert_eq!(g.rules.signals, 0);
    assert_eq!(g.rules.score, 16500);
}
#[test]
fn ramp_has_ball_clearance_and_open_ends() {
    for pair in CHUTE.windows(2) {
        let [(a, l, r), (b, ll, rr)] = [pair[0], pair[1]];
        assert!(a < b);
        assert!(r.min(rr) - l.max(ll) > 2. * RADIUS + 5.);
    }
}
#[test]
fn ramp_window() {
    // Release sweeps six feeds x 65 timing offsets. Debug covers a fast subset.
    let speeds = if cfg!(debug_assertions) {
        &[240][..]
    } else {
        &[180, 240, 300, 360, 420, 480][..]
    };
    let mut total = 0;
    let mut longest = 0;
    for &speed in speeds {
        let mut run = 0;
        let mut hits = 0;
        for delay in 1..=65 {
            let mut g = shot(true, 128., 578., speed as f32, 210.);
            g.rules.stars = 7;
            let mut engaged = false;
            for t in 0..500 {
                g.pressed[1] = (delay..delay + 30).contains(&t);
                g.step();
                engaged |= g.rules.drive > 0;
                if g.ready() || g.balls[0].on_mesa {
                    break;
                }
            }
            if engaged && g.balls[0].on_mesa {
                hits += 1;
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
        assert!(hits > 0, "no ramp shots for speed {speed}");
        total += hits;
    }
    println!("Mesa climbs {total}, longest window {longest} ticks");
    assert!(longest >= 12);
    if !cfg!(debug_assertions) {
        assert!(total >= 42);
    }
}
#[test]
fn right_cradle_to_mesa() {
    for delay in [206, 210, 216, 222] {
        let mut g = shot(true, 114., 489., 0., 0.);
        g.pressed[1] = true;
        g.rules.stars = 7;
        for _ in 0..900 {
            g.step();
        }
        assert!(g.bodies[g.balls[0].id].linvel().norm() < 2.);
        for t in 0..500 {
            g.pressed[1] = (delay..delay + 30).contains(&t);
            g.step();
            if g.balls[0].on_mesa {
                break;
            }
        }
        assert!(g.balls[0].on_mesa, "delay {delay}");
    }
}
#[test]
fn weak_return_is_not_relaunched() {
    let mut g = shot(false, 38., DRIVE_Z - 4., 0., 250.);
    for _ in 0..18 {
        g.step();
    }
    assert_eq!(g.rules.drive, 0);
    assert!(g.positions().next().unwrap().z > DRIVE_Z);
}
#[test]
fn both_inlanes_and_second_spinner_award_once() {
    let mut g = shot(false, SPINNERS[1].0, SPINNERS[1].1, 0., 0.);
    for _ in 0..4 {
        g.step();
    }
    assert_eq!(g.rules.score, 750);
    for (x, z) in RETURNS {
        g.bodies[g.balls[0].id].set_translation(vector![x, RADIUS, z], true);
        for _ in 0..4 {
            g.step();
        }
    }
    assert_eq!(g.rules.score, 4750);
    assert_eq!(g.rules.returns, 0);
}
#[test]
fn partial_banks_hold_and_complete_banks_retract() {
    for mask in 0..=7 {
        for (x, z, mine) in [(80., MESA_GATE, false), (275., 440., true)] {
            let mut g = shot(false, x, z + 29., 0., -670.);
            g.rules.contacts = mask;
            g.rules.stars = mask;
            for _ in 0..30 {
                g.step();
            }
            if mask == 7 {
                assert!(if mine {
                    g.rules.oil == 1
                } else {
                    g.positions().next().unwrap().z < z
                });
            } else {
                assert_eq!(g.rules.oil, 0);
                assert!(
                    g.positions().next().unwrap().z > z,
                    "{mask} {mine} {:?}",
                    g.positions().next()
                );
            }
        }
    }
}
#[test]
fn passive_wall_return_and_timed_satellite() {
    for delay in [13, 16, 20, 100] {
        let mut g = shot(false, MINE.0, MINE.1, 0., 0.);
        g.rules.contacts = 7;
        for _ in 0..TRANSFER + LIFT_TICKS + GUIDE_TICKS + 2 {
            g.step();
        }
        for t in 0..60 {
            g.pressed[1] = (delay..delay + 18).contains(&t);
            g.step();
        }
        if delay == 100 {
            assert!(g.positions().next().unwrap().z > 380. && !g.rules.satellite);
        } else {
            assert!(g.rules.satellite, "delay {delay}");
            for _ in 0..150 {
                g.step();
            }
            assert!(g.balls[0].on_mesa);
        }
    }
}
#[test]
fn reactor_routes_and_jackpot() {
    // Begin the turn with all three keys from previous balls. Only
    // plunger and button inputs are allowed after serving.
    for (pull, threshold) in [(171, 598.), (211, 605.)] {
        let mut g = Rig::default();
        g.rules.pads = 3;
        g.rules.stars = 7;
        g.rules.contacts = 7;
        g.rules.oil = 1;
        g.rules.satellite = true;
        assert!(g.rules.armed());
        g.charge();
        for _ in 0..pull {
            g.step();
        }
        g.release();
        let mut flip = [0; 2];
        let mut three = false;
        let mut jackpot = false;
        for _ in 0..4000 {
            press_on_feed(&mut g, &mut flip, threshold);
            g.step();
            three |= g.balls.len() == 3;
            jackpot |= three && g.rules.message == "MINE JACKPOT";
            if g.ready() || jackpot {
                break;
            }
        }
        assert!(g.rules.reactor && !g.rules.armed() && three);
        if pull == 211 {
            assert!(jackpot);
        }
    }
}
#[test]
fn accelerator_requires_all_station_keys() {
    for mask in 0..7 {
        let mut g = shot(false, COIL.0, COIL.1, 0., 0.);
        g.rules.captures = 2;
        g.rules.pads = if mask & 1 == 1 { 3 } else { 0 };
        g.rules.oil = (mask >> 1) & 1;
        g.rules.satellite = mask & 4 != 0;
        g.step();
        assert_eq!(g.balls[0].state, Hold::Coil(COUNT, false));
        assert!(!g.rules.reactor);
    }
}

#[test]
fn mesa_return_can_exit_a_locked_bank() {
    let mut g = shot(false, 52., 334., 0., 170.);
    for _ in 0..100 {
        g.step();
    }
    assert!(g.positions().next().unwrap().z > 396.);
    assert_eq!(g.rules.stars, 0);
    assert!(!g.rollback && g.shapes[g.locks[0]].is_enabled());
}
