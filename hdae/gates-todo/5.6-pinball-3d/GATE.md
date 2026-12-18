# Gate 5.6 — Outpost Frontier 3D playtest

## Current objective

Deliver an Outpost machine that matches the approved Frontier mockup in
look and feel and plays like a physical pinball table. Review the actual
Rocky Workspace 1 build at normal window size, at rest and in motion.
A rules demo, a gray test rig or a painted board with mismatched contacts
does not meet this goal.

### Quality criteria

1. Compare the live frame with the approved Frontier reference in
   applications/pinball/data/frontier.png. Preserve the player perspective,
   physical depth and occlusion, western radio station and space skyline,
   dark enamel, copper trim, teal and amber routes, lit targets, ivory bats,
   legible steel ball and separate cowboy instrument panel. Explain layout
   differences needed for real clearance and the extra upper deck.
2. Check control in motion. Short pulls roll back, harder shots climb,
   the blades respond promptly and repeatably, the ball can be caught,
   and lanes deliver to the blade instead of burying it in a hinge. No
   cosmetic rails, automatic relaunches or scripted paths through obstacles.
3. Demonstrate shots from actual flipper contacts. Include both decks,
   both return paths, every target, the kickout and all timed rewards.
   Check for stalls and immediate drains across launch strengths. Verify
   that light and sound feedback corresponds to real scoring events.
4. Iterate on observed defects before handoff. Record live evidence, test
   coverage and remaining subjective questions separately. Leave final
   visual and gameplay approval with the owner.

### Earlier feasibility checkpoint

## Source and scope
The owner requested a fresh branch, preserving audio and desktop fixes, and
approved a physics-first restart. The previous exploratory table remains in
the original worktree. Start with one runnable, untextured gravity experiment.
Do not import the projected table, masks, guided paths or legacy physics.

## Acceptance and verification
- Exercise the Rocky virtio audio path and degraded playback tests.
- Drop a real sphere onto a raised ramp. It must leave the edge under gravity,
  land on the lower deck and strike a stop without a path script.
- Draw from the same rigid transforms and dimensions. Change the viewing
  angle during the run without changing physics. Verify repeatable simulation
  with fixed steps and a bounded live demonstration on Rocky.
- Run make pinball-check, architecture-check and qemu-check. Open Pinball
  in Workspace 1 and use Space to replay and V to change the view.

## Decisions and limits
Evaluate Rapier with the existing native GTK window and CPU rendering first.
No acceleration requirement, gameplay, final engine commitment or decoration
at this checkpoint. Retain optional sound and no network use in the app.

## Delivery and review
Branch hdae/5.6-pinball-3d from origin/main 754e11c. Separate QEMU support
from the experiment. No PR until requested. Human review before proceeding
to physical flippers and plunger.

## Evidence and limits

- The QEMU harness, provisioning and its contract test match 21d7473.
  Commit e06e0de preserves these separately from game code.
- Six tests passed on the host and in a Rocky release build. Two independent
  simulations agreed at every 1/240 second tick through flight and rebound.
  Both camera tests use ray intersections with Rapier colliders.
- Strict Clippy, architecture checks, QEMU host readiness and harness checks
  passed. The running binary matched the separate guest build in ~/pinball3d.
  The existing Workspace launcher started it. Side view paused at 0.525 s,
  and player view showed the ball on the lower deck at 1.708 s.
- Observed aplay and RUNNING on the guest virtio PCM during replay.
  Host speaker output was not independently confirmed.
- The CPU renderer proves the geometry approach for this small static rig.
  Full table frame rate and Bevy remain unevaluated. The existing session
  already included the Pinball launcher. No clean VM reprovision was done.

The owner subsequently directed development of the Frontier table.

## Owner-directed Frontier iteration

The owner requested implementation of the High Mesa, Accelerator and Beacon
proposal after the ramp demonstration. Continue on this branch and keep
human review open. The playable shot card and proposed timing values live
in applications/pinball/README.md. Use the approved western space frontier
art for the cabinet. Retain the native 3D simulation and both camera views.
Verify flipper routes, the raised deck and both exits, capture and ejection,
timed protection, multiball and jackpot logic. Redeploy to Rocky for review.

## Frontier acceptance checklist

| Area | Required evidence |
| --- | --- |
| Controls | Variable launch, responsive flippers, pause, restart and nudge in the native app |
| Geometry | Camera reads Rapier shapes, no guided ball splines, real elevated surfaces and open returns |
| Shot access | Replay shots off both flippers and identify taps that reach each bonus and star |
| High Mesa | Right flipper feeds the left ramp, three jets, two rollovers for 2×, two distinct exits |
| Accelerator | Left flipper feeds the right lane, visible charge sequence, rising sound, spoken countdown, ejection toward jets and third capture multiball |
| Beacon | Three drop targets raise physical timed protection, then retract and reset |
| Overdrive | Both objectives in either order light the mine, double points and expire or award the jackpot |
| Presentation | Western space frontier cabinet, readable score and progress, visible ball, audible effects |
| Delivery | Host tests, Rocky release tests, application launch and live controls. Record what remains for human review |

## Owner review procedure

Open Applications → Play → Outpost Pinball in Rocky Workspace 1. Hold Space
and release. Aim across the field from each blade. Use V to inspect the
deck heights, P to pause and R to restart. Compare both exits and the
Accelerator return with the shot card. Report any visually impossible
contacts, unplayable shots or unwanted stalls. Only the owner accepts this
gate. This work does not authorize a push, PR, merge or release.
