# Architecture and performance feasibility

## Source
Consolidates legacy Gates 3, 7, 9.4.3, and 9.461 plus early performance
requirements from Gate 9.5.

## Goal
Prove on Rocky Linux 10 AArch64/ARM64 in QEMU on macOS that a small
pristine-upstream Rust, Smithay, and GTK 4 architecture can render and interact
with complete always-live Workspace framebuffers responsively before production
runtime implementation.

## Approved scope
- Pin exact pristine-upstream Smithay, GTK 4/gtk-rs, renderer, Wayland protocol,
  and supporting crate versions. Rust, Smithay, and GTK 4 are confirmed; Gate 3
  does not reopen that stack without reproducible blocking evidence.
- Build disposable spikes for the model, scene, renderer, input, shell protocol,
  and damage scheduler boundaries.
- Prove one complete scene/framebuffer per Workspace and direct Work/Overview
  sampling without readback, snapshots, hidden traversal, or reconstruction.
- Prove matching render/hit-test geometry, modal order, floating raise, tiled
  layout/swap, frame callbacks, damage coalescing, and inactive Workspace motion.
- Establish fixed ARM64 QEMU performance workloads and initial budgets using the
  Rocky Linux 10 cloud QCOW image.
- Validate software-rendering fallback without weakening hardware targets.

## Non-goals
- Production-quality shell or settings UI.
- Long-lived spike code becoming production by default.
- Upstream patches or vendored forks.
- Full security, agent, or distribution implementation.

## Completed work
- [x] Project owner approved Gate 3 as the second gate in a sequential Gate 2/3
  batch with a human demonstration checkpoint after each gate.
- [x] Gate 2 was accepted and the project owner explicitly authorized Gate 3 to
  begin on 2026-12-07.
- [x] Selected and documented the pristine released dependency, renderer,
  direct-session, protocol, scene/framebuffer, scheduler, and shell boundaries.
- [x] Added a deterministic owned-scene model proving shared Work/Overview
  frame identity, transform-derived hit testing, damage coalescing, simultaneous
  Workspace changes, and callback behavior without an idle repaint loop.
- [x] Replaced the GNOME-hosted QEMU launch with a direct Smithay/libseat
  session on `tty1` that acquires DRM/KMS, presents an Outpost-owned framebuffer,
  exposes a Wayland socket, and runs without GDM, GNOME Shell, or Mutter.
- [x] Reduced the prepared Rocky base from the full desktop environment to the
  exact build/session stack plus Firefox and Ptyxis real-client inputs.
- [x] Composed a real Ptyxis XDG client through Smithay's Pixman renderer into
  the direct DRM framebuffer and routed libinput keyboard/pointer events using
  the same full-output surface geometry.
- [x] Added two independent authoritative Workspace memory framebuffers and an
  Overview that scales those same buffers through Smithay's renderer; a
  compositor-owned readiness marker requires both Ptyxis and Firefox surfaces.
- [x] Unified Overview rendering and pointer targeting on one card geometry
  function and inverse-transformed pointer coordinates into the selected
  Workspace surface, with an exact midpoint/outside-card regression test.
- [x] Added independently changing Ptyxis and Firefox workloads, F1/F2/F3
  Overview/Workspace switching, one shared render/input view layout, and
  Workspace-specific commit/render plus frame-callback evidence.
- [x] Established and enforced fixed CPU, memory, wakeup-proxy, frame-rate,
  render-time, input-to-present, damage-coalescing, and idle budgets.
- [x] Passed five-minute active and five-minute idle soaks and retained the raw
  start/end trace.
- [x] Forced the direct session to fail and proved systemd restored a different
  compositor PID, both live clients, native switching, and advancing counters.

## Remaining work
- [x] Project owner visually reviewed and accepted the runnable Rocky ARM64
  QEMU demonstration on 2026-12-08.

## Acceptance criteria
- Dependency graph contains no product patch or fork.
- Two simultaneous animated Workspaces remain live in Overview from their own
  authoritative framebuffers.
- While Overview is visible, changing terminal and browser content in every
  Workspace remains visibly live without navigation, capture, or refresh steps.
- Work and Overview pixels are the same scene under a documented scale transform.
- Input targets the topmost rendered surface using the same transform and stack.
- Idle has no continuous repaint or callback feedback loop.
- Fixed input and motion workloads meet recorded budgets without progressive
  slowdown.
- The architecture can be implemented through the interfaces in the engineering
  contract without parallel paths or global mutable state.

## Verification plan
- Dependency audit -> no patch/fork source and reproducible lockfile.
- Controlled scene tests -> exact stack, transform, damage, and target results.
- Rocky Linux 10 cloud QCOW AArch64/ARM64 QEMU real-client probe on macOS ->
  live Work/Overview parity, simultaneous changing terminal/browser content, and
  native input.
- Fixed performance trace -> every metric within accepted budget.
- Five-minute idle and active soak -> no unbounded CPU, memory, wakeup, or latency trend.

## Evidence
- `./tests/check-architecture.sh` -> six owned-scene and scheduler tests pass;
  Clippy passes with warnings denied; Cargo dependency override audit passes.
- `make qemu-test` on Apple Silicon macOS -> prepared a Rocky Linux 10.3
  AArch64 base, built every Gate 1-3 regression, passed Smithay Clippy/tests,
  installed the session, and reported the direct Outpost Smithay Wayland session
  running without GNOME/Mutter.
- Guest inspection -> `outpost-session.service` active; compositor owned `tty1`
  as the unprivileged `outpost` user; `/run/user/1000/wayland-1` was owned by
  `outpost`; GDM was inactive and both `gdm` and `gnome-shell` were absent;
  exact-name GNOME Shell/Mutter process check returned none.
- Initial direct-session observation -> 8.6 MiB resident memory after 21 seconds;
  this is diagnostic evidence only, not an accepted budget or soak result.
- `make qemu-test` after the client/input change -> rebuilt the cached base from
  the pinned Rocky cloud image inputs, created a fresh overlay, passed all Gate
  1-3 tests and strict Linux Clippy, then kept the direct Outpost service and
  its controlled Ptyxis client active after XDG configuration and buffer
  commits. The harness requires both the Wayland socket and `ptyxis` before it
  reports the session ready.
- Two-Workspace runtime probe -> direct service remained active with Ptyxis and
  Firefox; the compositor registered two XDG surfaces, rendered each into its
  own `MemoryRenderBuffer`, sampled both in Overview, and wrote the exact
  `2 live Workspace framebuffers` readiness state checked by the harness.
- Latest clean `make qemu-test` -> a new ephemeral overlay passed all Gate 1-3
  tests and strict Linux Clippy, then reached the compositor-produced two-live-
  Workspace readiness state with both controlled clients active.
- Shared Overview transform check -> Linux compositor tests now include exact
  selection and inverse coordinate mapping for the rendered second Workspace
  card plus rejection outside either card; a fresh `make qemu-test` passed both
  compositor tests and reached two-live-Workspace readiness.
- Changing-client and switching check -> Ptyxis updates a terminal counter and
  Firefox updates a local browser counter/pulse independently every 250 ms.
  F1 selects Overview and F2/F3 select the full-size view of each same
  `MemoryRenderBuffer`; rendering and input both consume `workspace_views`.
  Three compositor tests cover the shared buffer index, full-size Work layout,
  Overview inverse transform, and splash rendering.
- Fresh `make qemu-test` -> exit 0 after a normal shutdown of a new ephemeral
  Rocky Linux 10.3 AArch64 overlay. All Gate 1-3 checks, strict Linux Clippy,
  and three compositor tests passed. The runtime probe required both real
  clients and verified that total commits, each Workspace's commits and
  renders, output frames, and frame callbacks all advanced during one fixed
  two-second Overview interval.
- Full default `make qemu-test` performance run -> a fresh ephemeral Rocky
  Linux 10.3 AArch64 overlay passed the five-minute active and five-minute idle
  phases. Active measured 15.53% of one vCPU, 56,832 KiB RSS with zero growth,
  49.06 context switches/s, 60.26 frames/s, 13,282 us maximum render time, and
  1,438 us maximum input-to-present time. Idle measured 0.01% CPU, 56,832 KiB
  RSS with zero growth, 1.21 context switches/s, and exact zero changes to
  commits, Workspace renders, output frames, and callbacks. Raw snapshots are
  retained in [`evidence/PERFORMANCE.txt`](evidence/PERFORMANCE.txt).
- Forced recovery probe -> a separate fresh-overlay run killed the complete
  session cgroup; systemd replaced compositor PID 6102 with PID 7615, after
  which both changing clients, F1/F2/F3 switching, and live counter advancement
  passed again. The shortened soak in this recovery-only run used an explicit
  debug CPU-budget override and does not replace the retained default-budget
  five-minute evidence.

## Decisions and limitations
- Disposable probes are removed or rewritten before Gate 4 production code.
- Actual-hardware budgets are established in Gate 8, not inferred from QEMU.
- Gate 3 technically passed and was accepted by the project owner after visual
  review of the live QEMU checkpoint on 2026-12-08.

## Delivery strategy
- Working branch: `hdae/3-architecture-performance-feasibility`
- Intended base: `main` after Gate 2 lands; initial work is stacked from the
  accepted Gate 2 commit so its contracts and QEMU harness remain available
- Pull request: intended, but creation and publication are not authorized
- Planned commits: decisions, isolated probes, deterministic tests, evidence
- Actual commits: `d7cac8a` (dependency decisions and deterministic scene
  contract), `41a386a` (direct DRM/Wayland session), and `1b0834e` (real XDG
  client composition and input milestone), and `87e49fa` (two authoritative
  Workspace framebuffers sampled in Overview), and `3cc3a63` (shared Overview
  render and inverse-input geometry), and `8c3ad1f` (changing real-client
  workloads, Work/Overview switching, and runtime counters), and `d72043d`
  (fixed performance budgets, full retained trace, and recovery probe),
  and `4189197` (technical-passage checkpoint)

## Review policy and outcome
Human QEMU demonstration checkpoint confirmed by the project owner on
2026-12-07. The project owner observed and accepted the live multi-Workspace
Overview, architecture choices, and initial performance budgets on 2026-12-08.
Technical status: passed; human acceptance: accepted; gate status: closed.
