use super::*;

fn ball_at(x: f32, z: f32) -> Rig {
    let mut g = Rig::default();
    let b = &mut g.balls[0];
    b.state = Hold::Free;
    b.launch = false;
    let body = &mut g.bodies[b.id];
    body.set_enabled(true);
    body.set_translation(vector![x, floor(x, z) + RADIUS, z], true);
    g
}

#[test]
fn multiball_drains_only_cost_a_turn_when_both_are_gone() {
    let mut g = ball_at(VORTEX.0, VORTEX.1);
    for _ in 0..SPIN_TICKS + 2 {
        g.step();
    }
    assert_eq!(g.balls.len(), 2);
    assert_eq!(g.rules.score, 25000);
    for left in [1, 0] {
        if left == 0 {
            for _ in 0..RELEASE_DELAY + 4 {
                g.step();
            }
            assert_eq!(g.balls[0].state, Hold::Free);
        }
        let id = g.balls[0].id;
        g.bodies[id].set_translation(vector![280., 12., APRON + 20.], true);
        g.step();
        assert_eq!(g.turn, if left == 1 { 1 } else { 2 });
        assert_eq!(g.ready(), left == 0);
    }
}

#[test]
fn lower_flippers_hold_a_catch_until_release() {
    for side in 0..2 {
        let mut g = ball_at(mirror(72., side), 878.);
        g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
        g.flip(side);
        for _ in 0..1200 {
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
            // Isolate save timing from the length of the bumper rally.
            let b = &mut g.balls[0];
            b.launch = false;
            g.bodies[b.id].set_translation(vector![280., 12., APRON + 24.], true);
            for _ in 0..10 {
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
        let mut searches = 0;
        let mut reached = [0; 6];
        for pull in 72..=240 {
            let g = play(pull, auto);
            if !auto {
                assert!(g.ready(), "idle pull {pull}");
            }
            let r = &g.rules;
            if r.searches > 0 || (!auto && !g.ready()) {
                println!("bad {pull} {:?}", g.positions().next());
            }
            for (i, v) in reached.iter_mut().enumerate() {
                let cue = match i {
                    0 => AudioCue::Ratchet,
                    1 => AudioCue::PowerUp,
                    2 => AudioCue::PowerBumper,
                    3 => AudioCue::Multiball,
                    4 => AudioCue::Signal,
                    _ => AudioCue::Shield,
                };
                if r.sounds.iter().any(|(a, _)| *a == cue) {
                    *v += 1;
                }
            }
            searches += r.searches;
        }
        println!("auto={auto} ratchet powerup power-pop multi signal shield {reached:?}");
        assert_eq!(searches, 0);
    }
}
#[test]
fn divider_clears() {
    let mut count = 0;
    let mut stalls = 0;
    let mut longest = 0;
    for seg in DIVIDER.windows(2) {
        let [(x, z), (a, b)] = [seg[0], seg[1]];
        let d = (a - x).hypot(b - z);
        for t in [0.2, 0.5, 0.8] {
            let x = x + t * (a - x) + 16. * (b - z) / d;
            let z = z + t * (b - z) - 16. * (a - seg[0].0) / d;
            for dx in [-70., 0., 70.] {
                let mut g = ball_at(x, z);
                g.bodies[g.balls[0].id].set_linvel(vector![dx, 0., 0.], true);
                count += 1;
                for i in 1..=1920 {
                    g.step();
                    let p = g.positions().next().unwrap();
                    if p.z >= 590. {
                        longest = longest.max(i);
                        break;
                    }
                    if i == 1920 {
                        println!("failed {x} {z} {dx} {p:?}");
                        stalls += 1;
                    }
                }
            }
        }
    }
    println!(
        "{count} trials {stalls} stalls longest {}s",
        longest as f32 / 240.
    );
    assert_eq!(stalls, 0);
}
#[test]
fn upper_right_flip() {
    for x in [521., 501., 481., 471.] {
        let z = 424.5 + (551. - x) * 0.48f32.tan() - 24.;

        let mut g = ball_at(x, z);
        g.bodies[g.balls[0].id].set_linvel(vector![60., 0., 60.], true);
        g.flip(1);
        let mut min = z;
        let mut hit = false;
        for i in 0..120 {
            if i == 20 {
                g.pressed[1] = false;
            }
            g.step();
            let p = g.positions().next().unwrap();
            min = min.min(p.z);
            hit |= g.rules.flash.iter().any(|v| *v > 0);
        }
        println!("flip x={x} reached {min} jet {hit}");
        assert!(min < 278. || hit);
    }
}
#[test]
fn upper_exit() {
    for x in [220., 260., 300., 350., 536., 540.] {
        let z = if x > 500. { 218. } else { 295. };
        let mut g = ball_at(x, z);
        for _ in 0..(if x > 500. { 2880 } else { 960 }) {
            g.step();
            let p = g.positions().next().unwrap();
            if p.z > 590. {
                break;
            }
        }
        assert!(g.positions().next().unwrap().z > 590., "{x}");
    }
}
#[test]
fn left_flipper_to_vortex_and_double_release() {
    let mut wins = vec![];
    for delay in 140..230 {
        let mut g = ball_at(72., 878.);
        g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
        let mut entered = false;
        let mut clean = true;
        for tick in 0..800 {
            g.pressed[0] = (delay..delay + 24).contains(&tick);
            g.step();
            if g.ready() || g.over() {
                break;
            }
            let p = g.positions().next().unwrap();
            if !entered && g.balls[0].stroke == 0 {
                continue;
            }
            if !entered {
                let h = g.bodies[g.balls[0].id].colliders()[0];
                for pair in g
                    .narrow
                    .contact_pairs_with(h)
                    .filter(|p| p.has_any_active_contact)
                {
                    let c = &g.shapes[if pair.collider1 == h {
                        pair.collider2
                    } else {
                        pair.collider1
                    }];
                    if part(c) != Part::Deck && c.parent() != Some(g.bats[0]) {
                        clean = false;
                    }
                }
                if p.z < 562. {
                    if p.x > 442. && p.x < 546. && clean {
                        entered = true;
                    } else {
                        break;
                    }
                }
            }
            if entered && g.balls.len() == 2 {
                let p: Vec<_> = g.positions().collect();
                assert!(horizontal(p[0], VORTEX) < 6.);
                assert!(matches!(g.balls[1].state, Hold::Queued(_)));
                for _ in 1..RELEASE_DELAY {
                    g.step();
                }
                assert_eq!(g.balls[1].state, Hold::Free);
                let p: Vec<_> = g.positions().collect();
                assert!(horizontal(p[1], VORTEX) < 1. && horizontal(p[0], VORTEX) > 2. * RADIUS);
                wins.push(delay);
                break;
            }
        }
    }
    println!("direct {wins:?}");
    assert!(wins.windows(6).any(|group| group[5] - group[0] == 5));
}
#[test]
fn launch_curve() {
    for strength in [0.5, 0.6, 0.7, 0.75, 0.8, 0.9, 1.] {
        let mut g = Rig {
            pull: Some(strength),
            ..Rig::default()
        };
        g.release();
        let mut x = 600f32;
        for _ in 0..480 {
            g.step();
            let p = g.positions().next().unwrap();
            x = x.min(p.x);
            if g.rules.hits > 0 || p.z > 400. && x < 500. {
                break;
            }
        }
        println!("launch {strength} min x {x}");
        assert!(!g.balls[0].launch && x < WALL && g.rules.hits > 0);
    }
}
#[test]
fn turbine_feeds_the_right_exit() {
    let mut exits = 0;

    let mut stalls = 0;
    for a in -12..=12 {
        for speed in [550., 900., 1400.] {
            let x = 113. - a as f32 * 3.;
            let z = 441. + a as f32 * 2.;
            let mut g = ball_at(x, z);
            g.bodies[g.balls[0].id].set_linvel(vector![-speed * 0.55, 0., -speed], true);
            let mut entered = false;
            for i in 0..1920 {
                g.step();
                entered |= g.rules.rotor.speed > 0.;
                let p = g.positions().next().unwrap();
                if entered && p.x > 116. && p.z < 395. {
                    exits += 1;
                    break;
                }
                if p.z > 642. || p.x > 330. || p.z < 260. {
                    break;
                }
                if i == 1919 {
                    stalls += 1;
                }
            }
        }
    }
    println!("turbine exits {exits}/75 stalls {stalls}");
    assert!(exits >= 45 && stalls == 0);
}
#[test]
fn wall_kicker() {
    let mut kicks = 0;
    let mut hits = 0;
    for x in [516., 520., 524., 528., 532., 536., 540.] {
        for speed in [350., 700., 1100.] {
            let mut g = ball_at(x, 220.);
            g.bodies[g.balls[0].id].set_linvel(vector![0., 0., speed], true);
            let mut fired = false;
            for _ in 0..240 {
                g.step();
                if !fired && g.rules.slings[2] > 0 {
                    fired = true;
                    kicks += 1;
                    assert!(g.bodies[g.balls[0].id].linvel().z < 0.);
                }
                if fired && g.rules.flash[..5].iter().any(|v| *v > 0) {
                    hits += 1;
                    break;
                }
            }
        }
    }
    println!("kicks {kicks} upper hits {hits}");
    assert_eq!(kicks, 21);
    assert!(hits >= 18);
}
#[test]
fn vortex_angles() {
    let mut caught = 0;
    for deg in (0..360).step_by(15) {
        let a = (deg as f32).to_radians();
        let d = 44.;
        let (x, z) = (VORTEX.0 + d * a.cos(), VORTEX.1 + d * a.sin());

        let mut g = ball_at(x, z);
        g.bodies[g.balls[0].id].set_linvel(vector![-500. * a.cos(), 0., -500. * a.sin()], true);
        for _ in 0..SPIN_TICKS + 120 {
            g.step();
            if g.balls.len() == 2 {
                caught += 1;
                break;
            }
        }
    }
    println!("vortex {caught}/24");
    assert_eq!(caught, 24);
}
#[test]
#[ignore]
fn launch_distribution() {
    let mut totals = [0; 5];
    let mut hits = 0;
    for pull in 96..=240 {
        let mut g = Rig {
            pull: Some(pull as f32 / 240.),
            ticks: pull,
            ..Rig::default()
        };
        g.release();
        for _ in 0..4800 {
            g.step();
            let p = g.positions().next().unwrap();
            if p.z > 590. && !g.balls[0].launch {
                totals[0] += 1;
                hits += g.rules.hits;
                if g.rules.hits == 0 {
                    totals[1] += 1;
                }
                if g.rules.hits >= 3 {
                    totals[2] += 1;
                }
                break;
            }
        }
        for _ in 0..3600 {
            g.step();
            let p = g.positions().next().unwrap();
            if p.z > 930. || g.ready() {
                if p.x < 60. || p.x > 500. {
                    totals[3] += 1;
                } else if (230.0..330.).contains(&p.x) {
                    totals[4] += 1;
                }
                break;
            }
        }
    }
    let [feeds, missed, rallies, outside, center] = totals;
    println!(
        "{feeds} feeds, {missed} missed all jets, {rallies} with three or more hits, {outside} outside, {center} center, {hits} hits"
    );
    assert_eq!(feeds, 145);
    assert!(missed < 15 && rallies > 72 && outside < 35);
}
#[test]
fn vortex_spins_then_feeds_both_flippers() {
    let mut g = ball_at(VORTEX.0 - 40., VORTEX.1);
    g.step();
    for i in 1..=SPIN_TICKS {
        g.step();
        let p = g.positions().next().unwrap();
        let expected = 40. * (1. - i as f32 / SPIN_TICKS as f32);
        assert!((horizontal(p, VORTEX) - expected).abs() < 0.1);
        assert_eq!(g.balls.len(), 1);
    }
    let mut contact = [false; 2];
    for _ in 0..900 {
        g.step();
        if g.balls.len() < 2 {
            break;
        }
        for (i, b) in g.balls.iter().enumerate() {
            if b.state != Hold::Free {
                continue;
            }
            let h = g.bodies[b.id].colliders()[0];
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
                if g.shapes[other].parent() == Some(g.bats[1 - i]) {
                    if !contact[i] {
                        println!("ball {i} contact {:?}", g.positions().nth(i));
                    }
                    contact[i] = true;
                }
            }
        }
    }
    assert_eq!(contact, [true, true]);
}
#[test]
fn turbine_shot() {
    let mut wins = vec![];
    for delay in 145..225 {
        let mut g = ball_at(488., 878.);
        g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
        for tick in 0..420 {
            g.pressed[1] = (delay..delay + 24).contains(&tick);
            g.step();
            if g.ready() {
                break;
            }
            if g.rules.rotor.speed > 0. {
                wins.push(delay);
                break;
            }
            if g.balls[0].stroke > 0 && g.positions().next().unwrap().z < 300. {
                break;
            }
        }
    }
    println!("turbine {wins:?}");
    assert!(wins.windows(6).any(|w| w[5] - w[0] == 5));
}

#[test]
fn three_physical_drops_light_one_vortex_jackpot() {
    let mut g = ball_at(240., 380.);
    for (j, &(x, z)) in BANK.iter().take(3).enumerate() {
        let b = &mut g.bodies[g.balls[0].id];
        b.set_translation(
            vector![x + 20., floor(x + 20., z + 38.) + RADIUS, z + 38.],
            true,
        );
        b.set_linvel(vector![0., 0., -800.], true);
        for _ in 0..12 {
            g.step();
        }
        assert!(!g.shapes[g.drops[j]].is_enabled());
    }
    assert_eq!(g.rules.score, 44000);
    assert_eq!(g.rules.bank_award, 25000);
    assert!(g.rules.bank_show > 0);
    assert!(g.rules.jackpot);
    g.bodies[g.balls[0].id].set_translation(vortex_center(), true);
    for _ in 0..SPIN_TICKS + 2 {
        g.step();
    }
    assert_eq!(g.rules.score, 144000);
    assert!(!g.rules.jackpot);
    assert_eq!(g.balls.len(), 2);
}

#[test]
fn rotating_light_and_combo_expiry() {
    let mut r = Rules::default();
    assert_eq!(r.lit_target(360), 1);
    r.drop_target(0, 360);
    assert_eq!(r.score, 1000);
    for _ in 0..1440 {
        r.tick();
    }
    r.drop_target(2, 1800);
    assert_eq!(r.score, 4000);
}

#[test]
fn two_spinners_raise_a_single_use_post() {
    let mut g = ball_at(177., 250.);
    for (x, z) in SPINNERS {
        let b = &mut g.bodies[g.balls[0].id];
        b.set_translation(vector![x, HEIGHT + RADIUS, z - 6.], true);
        b.set_linvel(vector![0., 0., 1050.], true);
        for _ in 0..64 {
            g.step();
        }
    }
    assert!(g.shapes[g.post].is_enabled());
    let b = &mut g.bodies[g.balls[0].id];
    b.set_translation(vector![280., RADIUS, 962.], true);
    b.set_linvel(vector![0., 0., 850.], true);
    for _ in 0..18 {
        g.step();
    }
    assert!(g.bodies[g.balls[0].id].linvel().z < 0.);
    assert_eq!(g.rules.guard, 0);
    for _ in 0..360 {
        g.rules.tick();
    }
    assert_eq!(g.rules.guard, 0);
    assert_eq!(g.rules.spun, 0);
}

#[test]
fn bank_and_spinner_shots() {
    let mut drops = [0; 3];
    let mut gates = [0; 2];
    for side in 0..2 {
        for delay in 160..=215 {
            let mut g = ball_at(mirror(72., side), 878.);
            g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
            for tick in 0..530 {
                g.pressed[side] = (delay..delay + 24).contains(&tick);
                g.step();
                if g.ready() {
                    break;
                }
            }
            for (i, n) in drops.iter_mut().enumerate() {
                *n += usize::from(g.rules.down & (1 << i) != 0);
            }
            for (n, w) in gates.iter_mut().zip(g.rules.wheels) {
                *n += usize::from(w.credited);
            }
        }
    }
    println!("bank {drops:?} gates {gates:?}");
    assert!(drops.iter().chain(&gates).all(|&n| n > 0));
}

#[test]
fn slow_returns_clear_rail_ends() {
    for (x, z) in [(552., GATE), (51., LEFT_DIVIDER.1), (509., RETURN[0].1)] {
        let mut g = ball_at(x, z - 20.);
        for _ in 0..300 {
            g.step();
        }
        assert!(g.ready() || g.positions().next().unwrap().z > z + 35.);
        assert_eq!(g.rules.searches, 0);
    }
}

#[test]
fn reverse_turbine_and_charge() {
    let mut g = ball_at(163., 580.);
    for (i, (x, z)) in LANES.into_iter().enumerate() {
        let b = &mut g.bodies[g.balls[0].id];
        b.set_translation(vector![x, RADIUS, z + 5.], true);
        b.set_linvel(vector![0., 0., -900.], true);
        for _ in 0..4 {
            g.step();
        }
        assert_eq!(g.rules.score, 1000 * (i as u64 + 1));
    }
    assert_eq!(g.rules.lanes, 3);
    let b = &mut g.bodies[g.balls[0].id];
    b.set_translation(vector![133., floor(133., 360.) + RADIUS, 360.], true);
    b.set_linvel(vector![-1000., 0., 0.], true);
    for _ in 0..70 {
        g.step();
    }
    assert!(g.rules.reverse);
    assert!(g.rules.rotor.speed > 0.);
    assert_eq!(g.rules.lanes, 0);
    assert!(g.rules.score >= 17000);
    assert!(g.positions().next().unwrap().z > 450.);
}

#[test]
fn concurrent_vortex_entries_share_the_outlet() {
    let mut g = ball_at(VORTEX.0 - 30., VORTEX.1);
    g.spawn(
        vortex_center() + vector![30., 0., 0.],
        Vector::zeros(),
        Hold::Free,
    );
    g.step();
    assert!(g.balls.iter().all(|b| b.state == Hold::Spiral(0)));
    for _ in 0..SPIN_TICKS + 3 * RELEASE_DELAY + 1 {
        g.step();
        assert!(g.balls.len() <= BALL_LIMIT);
        assert!(
            g.balls
                .iter()
                .filter(|b| b.state == Hold::Free
                    && horizontal(*g.bodies[b.id].translation(), VORTEX) < RADIUS)
                .count()
                <= 1
        );
    }
    assert_eq!(g.balls.len(), 4);
    assert!(g.balls.iter().all(|b| b.state == Hold::Free));
    assert_eq!(g.turn, 1);
}
#[test]
fn full_vortex_returns_each_ball_without_growth() {
    let mut g = ball_at(VORTEX.0, VORTEX.1);
    for i in 1..BALL_LIMIT {
        g.spawn(
            vortex_center() + vector![0., 0., i as f32],
            Vector::zeros(),
            Hold::Free,
        );
    }
    for _ in 0..SPIN_TICKS + 2 + 3 * RELEASE_DELAY {
        g.step();
    }
    assert_eq!(g.balls.len(), BALL_LIMIT);
    assert!(g.balls.iter().all(|b| b.state == Hold::Free));
    assert!(g.rules.score >= 100000);
}

#[test]
fn second_ball_can_collect_while_first_is_in_play() {
    let mut g = ball_at(215., 520.);
    let first = g.balls[0].id;
    g.spawn(vortex_center(), Vector::zeros(), Hold::Free);
    g.step();
    assert_eq!(g.balls[1].state, Hold::Spiral(0));
    for _ in 0..SPIN_TICKS + 1 {
        g.step();
    }
    assert_eq!(g.balls[0].id, first);
    assert_eq!(g.balls[0].state, Hold::Free);
    assert_eq!(g.balls.len(), 3);
}

#[test]
fn left_lane_stays_open() {
    let mut g = ball_at(191., 840.);
    g.bodies[g.balls[0].id].set_linvel(vector![-280., 0., -1750.], true);
    for _ in 0..100 {
        g.step();
        let p = g.positions().next().unwrap();
        assert!(p.y < floor(p.x, p.z) + RADIUS + 3.);
        assert!(g.bodies[g.balls[0].id].linvel().z < 0.);
        if p.z < 540. {
            break;
        }
    }
    assert!(g.positions().next().unwrap().z < 540.);
    assert_eq!(g.rules.score, 0);
}

#[test]
fn direct_flipper_shots() {
    for side in 0..2 {
        let mut targets = [0; 3];

        for delay in 159..=220 {
            let mut g = ball_at(mirror(72., side), 878.);
            g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
            let mut clear = true;

            for tick in 0..410 {
                g.pressed[side] = (delay..delay + 24).contains(&tick);
                g.step();
                let b = &g.balls[0];
                if b.stroke == 0 {
                    continue;
                }
                if g.rules.down != 0 {
                    if clear {
                        for (j, count) in targets.iter_mut().enumerate() {
                            if g.rules.down & (1 << j) != 0 {
                                *count += 1;
                            }
                        }
                    }
                    break;
                }
                let h = g.bodies[b.id].colliders()[0];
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
                    if part(c) != Part::Deck && c.parent() != Some(g.bats[side]) {
                        clear = false;
                    }
                }
            }
        }
        println!("side {side} direct {targets:?}");
        assert!(targets.iter().all(|&n| n >= 2));
    }
}

#[test]
fn amber_jet_returns_crossing_balls_uphill() {
    let [left, right] = UPKICKS;
    assert!(JETS[right].0 - JETS[left].0 - jet_radius(left) - jet_radius(right) > 2. * RADIUS);
    for jet in UPKICKS {
        let (x, z) = JETS[jet];
        for (dx, dz) in [
            (-1., 0.),
            (1., 0.),
            (0., -1.),
            (0., 1.),
            (-0.8, 0.6),
            (0.8, 0.6),
        ] {
            let d = jet_radius(jet) + RADIUS + 2.;
            let mut g = ball_at(x + d * dx, z + d * dz);
            let id = g.balls[0].id;
            g.bodies[id].set_linvel(vector![-dx * 460., 0., -dz * 460.], true);
            for _ in 0..10 {
                g.step();
                if g.rules.flash[jet] > 0 {
                    break;
                }
            }
            assert!(g.rules.flash[jet] > 0);
            let v = g.bodies[id].linvel();
            assert!(dx * v.x + dz * v.z > 200.);
            if dz < 1. {
                assert!(v.z < -350., "{dx} {dz} {v:?}");
            } else {
                assert!(v.x.abs() > 600.);
            }
        }
    }
}

fn side_shot(speed: f32, delay: usize) -> loft::Ride {
    let mut g = ball_at(488., 878.);
    let id = g.balls[0].id;
    g.bodies[id].set_linvel(vector![0., 0., speed], true);
    for tick in 0..320 {
        g.pressed[1] = (delay..delay + 24).contains(&tick);
        g.step();
        if let Hold::Loft(ride) = g.balls[0].state {
            let p = g.bodies[id].translation();
            assert!(p.x <= loft::RIGHT && p.z < loft::OPEN_END);
            return ride;
        }
    }
    panic!("missed pocket at delay {delay}");
}

#[test]
fn open_bank_feeds_the_side_bat_and_returns_to_the_inlane() {
    let mut playable = 0;
    // The higher wall narrows the clean timing window. Verify three
    // adjacent timings at each of four incoming speeds.
    for (speed, start) in [(350., 211), (375., 208), (400., 199), (425., 194)] {
        for delay in start..start + 3 {
            let mut ride = side_shot(speed, delay);
            let mut body = RigidBodyBuilder::dynamic().build();
            let mut rules = Rules::default();
            let mut window = 0;
            for _ in 0..1200 {
                rules.loft.tick(false);
                if ride.advance(&mut body, &mut rules) {
                    break;
                }
                let p = body.translation();
                assert_eq!(p.y, floor(p.x, p.z) + RADIUS);
                if (loft::PIVOT.1 - 36.0..loft::PIVOT.1).contains(&p.z)
                    && p.x <= loft::PIVOT.0 + loft::LENGTH
                {
                    window += 1;
                }
            }
            assert!(body.translation().z >= loft::DRAIN && body.linvel().z > 0.);
            if window >= 85 {
                playable += 1;
            }
        }
    }
    assert!(playable >= 10, "{playable} playable feeds");
}

#[test]
fn loft_targets() {
    let mut hits = [0; 3];
    let mut pops = [false; loft::POPS.len()];
    let mut strikes = 0;
    for timing in 196..=201 {
        let entry = side_shot(400., timing);
        for delay in (32..=402).step_by(2) {
            let mut ride = entry;
            let mut rules = Rules::default();
            let mut body = RigidBodyBuilder::dynamic().build();
            let mut struck = false;
            for n in 0..1200 {
                rules.loft.tick((delay..delay + 24).contains(&n));
                if ride.advance(&mut body, &mut rules) {
                    break;
                }
                assert!(n < 1199, "stalled feed {timing} flip {delay}");
                if ride.cool == 30 {
                    struck = true;
                    strikes += 1;
                }
                for (hit, flash) in pops.iter_mut().zip(rules.loft.pops) {
                    *hit |= flash > 0;
                }
                if let Some(i) = rules.loft.flash.iter().position(|&f| struck && f == 42) {
                    hits[i] += 1;
                    struck = false;
                }
            }
        }
    }
    println!("Loft timing sweep {hits:?} pops {pops:?} strikes {strikes}");
    assert!(hits.iter().all(|&n| n >= 3), "{hits:?}");
    assert!(strikes >= 60);
    assert_eq!(pops, [true; loft::POPS.len()]);
}

#[test]
fn slow_multiball_feed_does_not_trigger_recovery() {
    for pull in [142, 183, 219] {
        assert_eq!(play(pull, true).rules.searches, 0);
    }
}

#[test]
fn bank_bonus_shows_the_multiplied_award() {
    let mut r = Rules::default();
    r.loft.remaining = 50;
    for i in 0..3 {
        r.drop_target(i, 0);
    }
    assert_eq!(r.bank_award, 50000);
    for _ in 0..480 {
        r.tick();
    }
    assert_eq!(r.bank_show, 0);
    assert!(r.jackpot);
}
#[test]
fn midfield_pop_scores_and_kicks() {
    let (x, z) = JETS[MID];
    let mut g = ball_at(x - jet_radius(MID) - RADIUS - 2., z);
    let id = g.balls[0].id;
    g.bodies[id].set_linvel(vector![420., 0., 0.], true);
    for _ in 0..6 {
        g.step();
    }
    assert!(g.rules.flash[MID] > 0);
    assert_eq!(g.rules.score, 750);
    assert!(g.bodies[id].linvel().x < -600.);
}
#[test]
fn loose_cross_table_shot_can_drain_left() {
    let mut drains = 0;
    for speed in (50..=400).step_by(25) {
        let mut g = ball_at(248., 748.);
        let id = g.balls[0].id;
        g.bodies[id].set_linvel(vector![-920., 0., speed as f32], true);
        let mut outside = false;
        for _ in 0..450 {
            g.step();
            if g.ready() {
                if outside {
                    drains += 1;
                }
                break;
            }
            let p = g.bodies[id].translation();
            outside |= p.x < 35. && p.z > 864.;
        }
    }
    println!("left outlane {drains}/15");
    assert!(drains >= 3, "{drains}");
}

#[test]
fn reverse_inlane_shot_meets_the_side_game() {
    let mut g = ball_at(94., 786.);
    let id = g.balls[0].id;
    g.bodies[id].set_linvel(vector![0., 0., -720.], true);
    let mut entered = false;
    for _ in 0..1500 {
        g.step();
        if matches!(g.balls[0].state, Hold::Loft(loft::Ride { .. })) {
            entered = true;
        }
        if entered && g.balls[0].state == Hold::Free {
            assert!(g.bodies[id].translation().z >= loft::DRAIN);
            assert!(g.bodies[id].linvel().z > 0.);
            assert_eq!(g.rules.searches, 0);
            return;
        }
    }
    panic!("failed to return from the side game");
}

#[test]
fn spinner_rim_runs_continuously_into_the_catch() {
    assert_eq!(BANK_WALL[0].0, 0.);
    assert_eq!(BANK_WALL[1], REBOUND[0]);
    let (x, z) = REBOUND[0];
    let (dx, dz) = (x - REBOUND[1].0, z - REBOUND[1].1);
    for &(a, b) in BANK_WALL.iter().chain(&loft::TARGETS) {
        assert!(((a - x) * dz - (b - z) * dx).abs() < 0.001);
    }
}
