use super::*;
fn play(pull: u32, auto: bool) -> Rig {
    let mut g = Rig::default();
    g.charge();
    for _ in 0..pull {
        g.step();
    }
    g.release();
    let mut timers = [0; 2];
    for _ in 0..240 * 45 {
        if auto {
            for (i, t) in timers.iter_mut().enumerate() {
                if *t == 0
                    && g.positions().any(|p| {
                        (200.0..280.).contains(&mirror(p.x, i)) && (970.0..1015.).contains(&p.z)
                            || g.rules.upper_hits[i] < 4
                                && ((148.0..220.).contains(&mirror(p.x, i))
                                    && (199.0..245.).contains(&p.z)
                                    || i == 1
                                        && (455.0..521.).contains(&p.x)
                                        && (596.0..675.).contains(&p.z))
                    })
                {
                    *t = 52;
                }
                g.pressed[i] = *t > 26;
                if *t > 0 {
                    *t -= 1;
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
fn launch() {
    for p in [30, 85, 110, 130, 150, 175, 195, 215, 240] {
        let g = play(p, false);
        assert!(g.ready());
        assert_eq!(g.rules.searches, 0);
        if p == 30 {
            assert_eq!(g.rules.score, 0);
            assert_eq!(g.turn, 1);
        }
        if p >= 130 {
            assert!(g.rules.score > 0);
        }
        println!(
            "{p} {:2.}s score {} hits {} level {} charge {} searches {} {:?}",
            g.ticks / 240,
            g.rules.score,
            g.rules.hits,
            g.rules.level,
            g.rules.charge,
            g.rules.searches,
            g.positions().next()
        );
    }
}
fn feed(side: usize, delay: u32, speed: f32) -> (Rig, bool) {
    let mut g = Rig::default();
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![mirror(72., side), 12., 878.], true);
    body.set_linvel(vector![0., 0., speed], true);
    let mut clean = true;
    let mut entered = false;
    for i in 0..530 {
        g.pressed[side] = i >= delay && i < delay + 24;
        g.step();
        if !entered && g.balls.first().is_some_and(|b| b.stroke > 0) {
            let ball = &g.bodies[g.balls[0].id];
            let h = ball.colliders()[0];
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
                if part(&g.shapes[other]) != Part::Deck
                    && g.shapes[other].parent() != Some(g.bats[side])
                {
                    clean = false;
                }
            }
            let p = ball.translation();
            let (x, z) = if side == 0 {
                (vault_edge(FOOT), FOOT)
            } else {
                ENTRY
            };
            if p.z <= z {
                entered = if side == 0 { p.x > x + RADIUS } else { p.x < x };
                if !entered {
                    clean = false;
                }
            }
        }
        if g.ready() {
            break;
        }
    }
    (g, clean && entered)
}
#[test]
fn shots() {
    for side in 0..2 {
        let mut routes = 0;
        let mut locks = 0;
        let mut jets = 0;
        let mut run = 0;
        let mut best = 0;
        for delay in 100..220 {
            if cfg!(debug_assertions) && !(168..=196).contains(&delay) {
                continue;
            }
            let (g, clean) = feed(side, delay, 400.);
            let r = g.rules;
            if clean && r.routes[1 - side] > 0 {
                run += 1;
                best = best.max(run);
            } else {
                run = 0;
            }
            routes += r.routes[1 - side];
            locks += r.locks;
            jets += r.hits;
        }
        println!("side {side}: routes {routes}, locks {locks}, jets {jets}, consecutive {best}");
        assert!(best >= 10, "direct ramp shot too narrow");
        assert!(routes >= 3 && locks >= 2 && jets > 0);
    }
}
#[test]
#[ignore]
fn audit() {
    for auto in [false, true] {
        let mut falls = 0;
        let mut blocks = 0;
        let mut collect = 0;
        let mut finals = 0;
        let mut extras = 0;
        let mut eyes = 0;
        let mut totals = [0u32; 9];
        let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
        for first in (72..=240).step_by(workers) {
            let trials: Vec<_> = (first..=240)
                .take(workers)
                .map(|p| std::thread::spawn(move || (p, play(p, auto))))
                .collect();
            for trial in trials {
                let (p, g) = trial.join().unwrap();
                let r = &g.rules;
                falls += r.falls;
                blocks |= r.bricks;
                collect += r.collections;
                finals += r.finals;
                extras += r.extra_earned as u32;
                eyes += r.eye_hits;
                if r.searches > 0 || !g.ready() || r.multis > 0 || r.score == 0 {
                    println!(
                        "p={p} score={} s={} m={} j={} pos={:?}",
                        r.score,
                        r.searches,
                        r.multis,
                        r.jackpots,
                        g.positions().next()
                    );
                }
                for (v, n) in totals.iter_mut().zip([
                    r.hits,
                    r.searches,
                    r.multis,
                    r.jackpots,
                    r.locks,
                    r.routes.iter().sum(),
                    r.bank.count_ones(),
                    r.level as u32,
                    g.ticks / 240,
                ]) {
                    *v += n;
                }
            }
        }
        println!(
            "auto={auto} eyes={eyes} falls={falls} blocks={blocks} collect={collect} finals={finals} extras={extras} totals {totals:?}"
        );
        assert!(falls > 0);
        assert_eq!(totals[1], 0, "unexpected ball search");
        if auto {
            assert!(collect > 20 && extras > 10 && finals > 0);
            assert!(totals[2] > 20 && totals[3] > 20 && totals[5] > 80);
        } else {
            assert!(totals[8] < 169 * 12);
            assert_eq!(totals[2], 0);
            assert_eq!((extras, finals), (0, 0));
        }
    }
}

#[test]
fn spinner_speed_scoring_and_expiry() {
    let mut r = Rules::default();
    r.rotors[0].strike(-500.);
    r.rotors[1].strike(2000.);
    for _ in 0..480 {
        r.tick();
    }
    assert!(r.rotors[0].phase > 0. && r.rotors[1].rate.abs() > r.rotors[0].rate.abs());
    assert!(r.turns >= 8 && r.rush > 0);
    assert_eq!(r.multiplier(), 2);
    assert_eq!(
        r.sounds
            .iter()
            .filter(|(cue, _)| matches!(cue, AudioCue::Ratchet))
            .count(),
        r.turns as usize
    );
    for _ in 0..3600 {
        r.tick();
    }
    assert_eq!(r.multiplier(), 1);
    assert_eq!(r.score, 8 * 150 + 2000 + u64::from(r.turns - 8) * 300);
}

#[test]
fn specialty_flippers_reach_bullseye_and_all_three_drops() {
    for i in [2, 3, 4] {
        let mut mask = 0;
        let mut broken = 0;
        let mut eye = 0;
        let mut hits = 0;
        for dx in 18..=91 {
            if cfg!(debug_assertions)
                && ![38, 46, 48, 54, 56, 57, 60, 85, 86, 87, 88, 90].contains(&dx)
            {
                continue;
            }
            let mut g = Rig::default();
            let (x, z) = pivot(i);
            let x = x + if i == 2 { dx as f32 } else { -(dx as f32) };
            let z = z + rest(i).tan() * dx as f32 - 33.;
            g.spawn(
                vector![x, floor(x, z) + RADIUS, z],
                vector![0., 0., 370.],
                Hold::Free,
            );
            g.pressed[CONTROLS[i]] = true;
            for _ in 0..125 {
                g.step();
            }
            hits += g.rules.upper_hits[CONTROLS[i]];
            mask |= g.rules.bank;
            broken |= g.rules.bricks;
            eye += g.rules.eye_hits;
        }
        assert!(hits > 0);
        if i == 2 {
            assert!(eye > 0);
            assert_eq!(broken, 127);
        } else if i == 3 {
            assert_eq!(mask, 7);
        } else {
            assert_ne!(broken, 0);
        }
        println!("aim {i} {hits} eye {eye} bank {mask}");
    }
}
#[test]
fn open_deck_exit() {
    for x in [256., 270., 282.] {
        let mut g = Rig::default();
        g.spawn(
            vector![x, HEIGHT + RADIUS, 270.],
            vector![0., 0., 600.],
            Hold::Free,
        );
        for _ in 0..720 {
            g.step();
            if g.rules.falls > 0 {
                break;
            }
        }
        assert_eq!(g.rules.falls, 1, "x={} {:?}", x, g.positions().last());
        assert!(g.positions().last().unwrap().z >= FALL_END);
    }
}

#[test]
fn charged_lock_serves_three_then_vault_pays_jackpot() {
    let mut g = Rig::default();
    g.rules.energy(6);
    g.charge();
    g.step();
    g.release();
    g.balls[0].launch = false;
    let body = &mut g.bodies[g.balls[0].id];
    body.set_translation(vector![280., 12., 590.], true);
    body.set_linvel(vector![0., 0., -780.], true);
    for _ in 0..76 {
        g.step();
    }
    assert_eq!(g.balls.len(), 3);
    assert_eq!(g.rules.multis, 1);
    assert_eq!(g.rules.charge, 0);
    let before = g.rules.score;
    let body = &mut g.bodies[g.balls[2].id];
    body.set_translation(vector![505., 12., 570.], true);
    body.set_linvel(vector![0., 0., -960.], true);
    for _ in 0..15 {
        g.step();
    }
    assert_eq!(g.rules.jackpots, 1);
    assert!(g.rules.score >= before + 25000);
}
#[test]
fn vault_pauses_then_fires_through_spinner() {
    let mut g = Rig::default();
    g.spawn(vector![505., 12., 630.], vector![0., 0., -960.], Hold::Free);
    for _ in 0..40 {
        g.step();
    }
    assert!(matches!(g.balls[1].state, Hold::Vault(_)));
    assert!(g.rules.rotors[2].rate > 0.);
    for _ in 0..52 {
        g.step();
    }
    assert_eq!(g.balls[1].state, Hold::Free);
    let v = g.bodies[g.balls[1].id].linvel();
    assert!(v.x < 0. && v.z > 0.);
}
#[test]
fn one_save_per_turn_and_three_turns() {
    let mut g = Rig::default();
    for turn in 1..=3 {
        for saved in [false, true] {
            assert_eq!(g.turn, turn);
            assert_eq!(g.rules.saved, saved);
            g.charge();
            g.step();
            g.release();
            g.balls[0].launch = false;
            g.bodies[g.balls[0].id].set_translation(vector![280., 12., APRON + 1.], true);
            g.bodies[g.balls[0].id].set_linvel(Vector::zeros(), true);
            g.step();
        }
    }
    assert!(g.over());
}

#[test]
fn plunger_gate_rejects_returning_ball() {
    let mut g = Rig::default();
    g.spawn(
        vector![SHOOTER, HEIGHT + RADIUS, GATE - 25.],
        vector![0., 0., 530.],
        Hold::Free,
    );
    for _ in 0..16 {
        g.step();
    }
    let b = &g.bodies[g.balls[1].id];
    assert!(b.translation().z < GATE && b.linvel().z < 0.);
}
#[test]
fn all_five_spinner_switches_respond_to_real_crossings() {
    for (i, (x, z)) in SPINNERS.into_iter().enumerate() {
        let mut g = Rig::default();
        g.spawn(
            vector![x, floor(x, z + 10.) + RADIUS, z + 10.],
            vector![0., 0., -970.],
            Hold::Free,
        );
        for _ in 0..6 {
            g.step();
        }
        assert!(g.rules.rotors[i].rate > 0., "spinner {i}");
    }
}
#[test]
fn slow_ball_leaves_posts_and_rubber() {
    for (x, z) in [
        (45.29, 127.78),
        (48., 127.78),
        (45.6, 793.7),
        (38., 684.8),
        (545.06, 616.),
        (153., 605.),
    ] {
        let mut g = Rig::default();
        let start = vector![x, floor(x, z) + RADIUS, z];
        g.spawn(start, Vector::zeros(), Hold::Free);
        for _ in 0..150 {
            g.step();
        }
        assert!(
            (g.positions().last().unwrap() - start).norm() > 35.,
            "{start:?}"
        );
        assert_eq!(g.rules.searches, 0);
    }
}

#[test]
fn multiball_clears_outlane_mouth() {
    for side in 0..2 {
        let mut g = Rig::default();

        for (x, z) in [(14.68, 786.58), (33.525, 800.07)] {
            g.spawn(
                vector![mirror(x, side), RADIUS, z],
                Vector::zeros(),
                Hold::Free,
            );
        }
        for _ in 0..480 {
            g.step();
        }
        for p in g.positions() {
            assert!(mirror(p.x, side) > 55. || (p.z - 795.).abs() > 35., "{p:?}");
        }
        assert_eq!(g.rules.searches, 0);
    }
}
#[test]
fn break_bank_prices_and_vault_rearm() {
    for (count, prize) in [0, 0, 0, 25000, 50000, 80000, 120000, 200000]
        .into_iter()
        .enumerate()
    {
        let mut g = Rig::default();
        g.rules.bricks = (1 << count) - 1;
        assert_eq!(g.rules.prize(), prize);
        g.rules.route(1, false);
        assert_eq!(g.rules.score, 2500 + prize);
        assert_eq!(g.rules.shield > 0, count >= 3);
        if count >= 3 {
            g.rules.route(1, false);
            assert_eq!(g.rules.collections, 1);
            let (x, z) = BRICKS[0];
            g.spawn(vector![x, HEIGHT + RADIUS, z], Vector::zeros(), Hold::Free);
            g.step();
            assert!(g.rules.rebuild);
            g.bodies[g.balls[1].id].set_translation(vector![280., 12., 700.], true);
            g.step();
            assert!(!g.rules.rebuild);
            assert_eq!(g.rules.bricks, 0);
        }
    }
}

#[test]
fn flippers_choose_mission_and_move_two_or_three_blades() {
    for side in 0..2 {
        let mut g = Rig::default();
        g.flip(side);
        assert_eq!(g.rules.breach(), side == 0);
        for _ in 0..6 {
            g.step();
        }
        for (i, id) in g.bats.iter().enumerate() {
            assert_eq!(
                (g.bodies[*id].rotation().angle() - rest(i)).abs() > 0.02,
                [0, 1, 0, 1, 1][i] == side
            );
        }
        g.charge();
        g.step();
        g.release();
        g.flip(1 - side);
        assert_eq!(g.rules.breach(), side == 0);
    }
}
#[test]
fn both_orders_light_one_super_and_one_extra_ball() {
    for first in [Mission::Breach, Mission::Rescue] {
        let mut r = Rules {
            mission: first,
            ..Rules::default()
        };
        for _ in 0..2 {
            if r.breach() {
                r.bricks = 7;
                r.route(1, false);
            } else {
                r.side_drop(0);
                r.side_drop(0);
                assert!(!r.rescue_lit());
                r.side_drop(2);
                assert!(r.rescue_lit());
                r.route(0, false);
            }
        }
        assert_eq!(r.mission, Mission::Super);
        assert!(r.extra);
        let expected = r.score + 500000 * r.multiplier();
        r.super_shot();
        r.super_shot();
        assert_eq!(r.score, expected);
        assert_eq!(r.mission, Mission::Breach);
        let mut g = Rig {
            rules: r,
            turn: 3,
            ..Rig::default()
        };
        for replay in [true, false] {
            g.charge();
            g.step();
            g.release();
            g.rules.launch_save = 0;
            g.balls[0].launch = false;
            let body = &mut g.bodies[g.balls[0].id];
            body.set_translation(vector![280., 12., APRON + 5.], true);
            body.set_linvel(Vector::zeros(), true);
            g.step();
            assert_eq!(g.turn, 3);
            assert_eq!(g.ready(), replay);
            assert!(!g.rules.extra);
        }
        assert!(g.over());
    }
}

#[test]
fn vault_ramp_lifts_ball_before_capture() {
    let mut g = Rig::default();
    g.spawn(
        vector![475., RADIUS, 600.],
        vector![420., 0., -930.],
        Hold::Free,
    );
    let mut rise = 0f32;
    for _ in 0..50 {
        g.step();
        if matches!(g.balls[1].state, Hold::Vault(_)) {
            break;
        }
        let p = g.bodies[g.balls[1].id].translation();
        rise = rise.max(p.y - RADIUS);
    }
    assert!(rise > 3. && g.rules.routes[1] == 1, "rise {rise}");
}
