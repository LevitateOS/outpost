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
    g.step();
    assert_eq!(g.balls.len(), 2);
    assert_eq!(g.rules.score, 25000);
    for left in [1, 0] {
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
        let mut searches = 0;
        for pull in 72..=240 {
            let g = play(pull, auto);
            if !auto {
                assert!(g.ready(), "idle pull {pull}");
            }
            let r = &g.rules;
            if r.searches > 0 || (!auto && !g.ready()) {
                println!("bad {pull} {:?}", g.positions().next());
            }
            searches += r.searches;
        }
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
fn left_flipper_to_vortex_and_both_ports() {
    let mut wins = vec![];
    for delay in 140..230 {
        let mut g = ball_at(72., 878.);
        g.bodies[g.balls[0].id].set_linvel(vector![0., 0., 400.], true);
        let mut entered = false;
        let mut clean = true;
        for tick in 0..550 {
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
                assert!(horizontal(p[0], PORTS[0]) < 6. && horizontal(p[1], PORTS[1]) < 6.);
                for _ in 0..40 {
                    g.step();
                }
                let p: Vec<_> = g.positions().collect();
                assert!(p[0].x > 150. && p[1].x < 410.);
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
        assert!(x < 300.);
    }
}
#[test]
fn rebound_pocket() {
    let mut repeats = 0;
    let mut max = 0;
    let mut stalls = 0;
    for a in -12..=12 {
        for speed in [550., 900., 1400.] {
            let x = 113. - a as f32 * 3.;
            let z = 441. + a as f32 * 2.;
            let mut g = ball_at(x, z);
            g.bodies[g.balls[0].id].set_linvel(vector![-speed * 0.55, 0., -speed], true);
            let mut hits = 0;
            for i in 0..1920 {
                g.step();
                if g.rules.flash[REBOUND_JET] == 42 {
                    hits += 1;
                }
                let p = g.positions().next().unwrap();
                if p.z > 642. || p.x > 330. || p.z < 260. {
                    break;
                }
                if i == 1919 {
                    stalls += 1;
                }
            }
            if hits >= 2 {
                repeats += 1;
            }
            max = max.max(hits);
        }
    }
    println!("repeat {repeats} max {max} stalls {stalls}");
    assert!(repeats > 0 && stalls == 0);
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
                if fired && g.rules.flash[..REBOUND_JET].iter().any(|v| *v > 0) {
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
        for _ in 0..120 {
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
