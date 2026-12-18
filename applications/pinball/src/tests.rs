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
                        (160.0..280.).contains(&mirror(p.x, i))
                            && ((mirror(p.x, i) > 200. && p.z > 970. && p.z < 1015.)
                                || (g.rules.upper_hits.iter().sum::<u32>() < 3
                                    && p.z > 246.
                                    && p.z < 273.))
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
fn feed(side: usize, delay: u32, speed: f32) -> Rig {
    let mut g = Rig::default();
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![mirror(72., side), 12., 878.], true);
    body.set_linvel(vector![0., 0., speed], true);
    for i in 0..530 {
        g.pressed[side] = i >= delay && i < delay + 24;
        g.step();
        if g.ready() {
            break;
        }
    }
    g
}
#[test]
fn shots() {
    for side in 0..2 {
        let mut results = [0; 10];
        let mut example = [0; 10];
        // The debug physics build is expensive. Replay known lock and
        // cross-table timings there and scan every timing in release.
        let samples = [
            163, 164, 165, 166, 171, 172, 174, 175, 176, 177, 179, 180, 181, 184, 187, 188, 189,
        ];
        for delay in 100..220 {
            if cfg!(debug_assertions) && !samples.contains(&delay) {
                continue;
            }
            let g = feed(side, delay, 400.);
            let r = &g.rules;
            for i in 0..10 {
                if match i {
                    0..=5 => r.bank & (1 << i) != 0,
                    6 | 7 => r.routes[i - 6] > 0,
                    8 => r.locks > 0,
                    _ => r.hits > 0,
                } {
                    results[i] += 1;
                    example[i] = delay;
                }
            }
        }
        println!("side {side} {results:?} {example:?}");
        if !cfg!(debug_assertions) {
            assert!(results[..6].iter().all(|n| *n > 0));
        }
        assert!(results[7 - side] >= 5 && results[8] >= 3 && results[9] > 0);
    }
}
#[test]
#[ignore]
fn audit() {
    for auto in [false, true] {
        let mut totals = [0u32; 9];
        for p in 72..=240 {
            let g = play(p, auto);
            let r = &g.rules;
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
        println!("auto={auto} totals {totals:?}");
        assert_eq!(totals[1], 0, "unexpected ball search");
        if auto {
            assert!(totals[2] > 20 && totals[3] > 20 && totals[5] > 80);
        } else {
            assert!(totals[8] < 169 * 12);
            assert_eq!(totals[2], 0);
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
fn upper_pair_returns_ball_to_jets() {
    for side in 0..2 {
        let mut g = Rig::default();
        g.spawn(
            vector![mirror(221., side), HEIGHT + RADIUS, 262.],
            vector![0., 0., 335.],
            Hold::Free,
        );
        g.pressed[side] = true;
        for _ in 0..100 {
            g.step();
        }
        assert!(g.rules.upper_hits[side] > 0, "side {side}");
        assert!(g.rules.hits > 0, "side {side}");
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
    for _ in 0..32 {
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
