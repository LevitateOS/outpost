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

## Remaining work
- [ ] Record dependency and protocol decisions with rejected alternatives.
- [ ] Implement isolated feasibility probes and tests.
- [ ] Establish latency, frame-time, CPU, memory, wakeup, and damage budgets.
- [ ] Demonstrate clean Rocky ARM64 QEMU evidence on macOS.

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

## Decisions and limitations
- Quantitative budgets remain open until baseline evidence exists.
- Disposable probes are removed or rewritten before Gate 4 production code.
- Actual-hardware budgets are established in Gate 8, not inferred from QEMU.

## Delivery strategy
- Working branch: `hdae/3-architecture-performance-feasibility`
- Intended base: `main` after Gate 2 lands; initial work is stacked from the
  accepted Gate 2 commit so its contracts and QEMU harness remain available
- Pull request: intended, but creation and publication are not authorized
- Planned commits: decisions, isolated probes, deterministic tests, evidence
- Actual commits: pending

## Review policy and outcome
Human QEMU demonstration checkpoint confirmed by the project owner on
2026-12-07. The project owner must observe and accept the live multi-Workspace
Overview, architecture choices, and initial performance budgets before Gate 4.
