# Gate 5.6 — Native 3D Pinball feasibility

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

Awaiting owner review.

## Owner-directed Frontier iteration

The owner requested implementation of the High Mesa, Accelerator and Beacon
proposal after the ramp demonstration. Continue on this branch and keep
human review open. The playable shot card and proposed timing values live
in applications/pinball/README.md. Use the approved western space frontier
art for the cabinet. Retain the native 3D simulation and both camera views.
Verify flipper routes, the raised deck and both exits, capture and ejection,
timed protection, multiball and jackpot logic. Redeploy to Rocky for review.
