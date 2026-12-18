use super::*;
fn shot(right: bool, x: f32, z: f32, dx: f32, dz: f32) -> Rig {
    let mut g = Rig::default();
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![if right { 400. - x } else { x }, 13.5, z], true);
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
        if p.y > MESA && (158.0..166.).contains(&p.z) && p.x > 74. {
            t.exits |= if p.x < 145. { 1 } else { 2 };
        }
    }
    t
}
#[test]
fn high_mesa_has_two_physical_returns() {
    let left = replay(true, 240., 51);
    let right = replay(true, 440., 41);
    assert!(
        left.exits & 1 != 0 && right.exits & 2 != 0,
        "{left:?} {right:?}"
    );
    assert!(right.top && right.pads == 3, "{right:?}");
}
#[test]
fn cross_shots() {
    assert!(replay(false, 300., 50).coil);
    assert!(replay(false, 500., 23).mine);
    let bank = replay(true, 180., 6);
    assert!(bank.post && bank.stars == 7, "{bank:?}");
}
#[test]
fn timed_post_and_reset() {
    let mut g = shot(false, 200., 607., 0., 300.);
    for i in 0..3 {
        g.rules.star(i);
    }
    for _ in 0..30 {
        g.step();
    }
    assert!(g.bodies[g.balls[0].id].linvel().z < 0.);
    g.rules.shield = 1;
    g.step();
    assert!(!g.shapes[g.post].is_enabled());
    assert_eq!(g.rules.stars, 0);
}
#[test]
fn capture_countdown_and_bonus() {
    for count in 0..3 {
        let mut g = shot(false, COIL.0, COIL.1, 0., 0.);
        g.rules.captures = count;
        g.step();
        for n in [3, 2, 1] {
            assert_eq!(g.countdown(), Some(n));
            for _ in 0..144 {
                g.step();
            }
        }
        assert_eq!(g.countdown(), None);
        assert_eq!(g.balls.len(), if count == 2 { 3 } else { 1 });
        for _ in 0..40 {
            g.step();
        }
        assert!(g.rules.flash[3..].iter().any(|&t| t > 0));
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
        let mut r = Rules::default();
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
    // Fixed launch times and flip thresholds in ticks and millimetres.
    for (pull, threshold) in [(219, 604.), (115, 601.)] {
        let mut g = Rig::default();
        g.charge();
        for _ in 0..pull {
            g.step();
        }
        g.release();
        let mut flip = [0; 2];
        let mut jackpot = false;
        let mut multi = false;
        let mut shield = false;
        for _ in 0..7200 {
            press_on_feed(&mut g, &mut flip, threshold);
            g.step();
            jackpot |= g.rules.message == "MINE JACKPOT";
            multi |= g.balls.len() == 3;
            shield |= g.rules.shield > 0;
            if g.ready() {
                break;
            }
        }
        assert!(
            multi && shield,
            "pull {pull} multiball {multi} shield {shield}"
        );
        if pull == 219 {
            assert!(jackpot);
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
        for (pull, threshold) in [(115, 593), (117, 621)] {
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
    let mut g = shot(false, 41., 454.5, 0., 0.);
    for _ in 0..640 {
        g.step();
    }
    assert_eq!(g.rules.message, "BALL SEARCH");
    assert!(!g.ready());
    assert_eq!(g.turn, 1);
    assert!(g.positions().next().unwrap().x < 200.);
}
