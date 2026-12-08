# Core Outpost runtime

## Source
Consolidates legacy Gates 9 through 9.47 where they concern compositor, shell,
Workspace rendering, input, windows, Overview, and runtime correctness.

## Goal
Implement the minimal production Outpost runtime whose rendering, input, window
management, Workspace lifecycle, and Overview are truthful, responsive, and
owned by one clean architecture.

## Approved scope
- Implement compositor, native shell, session startup, outputs, and recovery.
- Implement one authoritative scene/framebuffer per Workspace.
- Implement Work and Overview as differently scaled views of that framebuffer.
  While Overview is visible, every Workspace view remains live as applications
  change; screenshots, snapshot caches, reconstructions, and independently
  rendered preview cards are prohibited.
- Implement rail, empty state, wallpaper, popups, overlays, scrims, and modals
  in the real scene order.
- Implement configurable tiled/floating modes and pointer-focus behavior,
  deterministic full-work-area tiling, live tile swapping, floating geometry and
  raising, keyboard focus, grabs, and lifecycle. Tiled layouts leave no
  wallpaper visible whenever an application exists and satisfy the accepted
  one-, two-, three-, and higher-window subdivision rules.
- Implement damage scheduling, frame callbacks, animation pacing, and bounded
  inactive Workspace updates.
- Add deterministic and real-client regression/performance tests.

## Non-goals
- Settings, chooser, portal, extension, agent, policy, or update platform.
- Independent Overview composition or cached snapshots.
- Manual resize in tiled mode unless a later accepted design changes it.
- Multi-monitor before Gate 8 returns it.

## Completed work
- [x] Project owner approved Gate 4 scope, dedicated-branch delivery, evidence,
  and the human QEMU demonstration stopping point on 2026-12-08.
- [x] Verified accepted Gate 2 and Gate 3 pull requests merged to `main` and
  created the Gate 4 branch from merge commit `8bc9e2b`.
- [x] Defined the production dependency direction and implemented the
  dependency-free `outpost-core` owner for Workspace/window state, persistent
  tiling, floating stacks, focus, scene order, shared views, and scheduling.
- [x] Added deterministic tests for exact full-area tiling through 64 windows,
  sibling collapse, tile swap, focus/raise behavior, modal order and hit
  testing, final close, shared Work/Overview identity, damage coalescing, and
  true idle behavior.

## Remaining work
- [ ] Replace disposable Gate 3 probes with production model, scene, renderer,
  input, shell, and session modules behind the accepted interfaces.
- [ ] Implement Workspace lifecycle, exact tiled/floating behavior, focus,
  grabs, popups, modals, rail, empty state, and recovery.
- [ ] Satisfy Gate 2 visual, interaction, and accessibility references without
  introducing a second rendering, preview, hit-test, or token path.
- [ ] Pass the deterministic functional/failure suite and the Rocky QEMU
  real-client, parity, recovery, soak, and performance matrix.
- [ ] Present the runnable Rocky QEMU demonstration for project-owner review.

## Acceptance criteria
- Overview displays every complete Workspace live and exactly as Work displays it.
- Changing terminal and browser content in every Workspace remains visibly live
  in Overview without navigation, capture, or refresh steps.
- Window maps, unmaps, motion, video, terminal output, focus, raise, popups,
  modals, and final close update correctly without navigation-boundary capture.
- Pointer clicking and keyboard typing remain reliable under idle, motion,
  animation, and multiple-Workspace load.
- Tiled and floating geometry, focus, rail icons, and input targets are exact.
- Tiled layouts cover the full work area with no visible wallpaper whenever one
  or more applications are present.
- Modal surfaces dim but do not replace the real scene beneath them.
- Idle and active workloads meet Gate 3 budgets with no progressive slowdown.
- Clean restart and component failure recover without corrupting Workspace state.
- No prohibited duplicate render/input/preview path exists.

## Verification plan
- Unit/property tests -> model, layout, transforms, stack, and state transitions.
- Scene/input golden tests -> rendered order equals hit-test/focus order.
- Rocky QEMU real-client suite -> all normal and regression journeys pass.
- Runnable QEMU demonstration -> project owner can change content concurrently
  in multiple Workspaces, observe every view live in Overview, switch focus and
  window modes, and approve or reject the behavior.
- Pixel parity tests -> Work and Overview differ only by accepted scale/filtering.
- Fixed performance and soak suite -> all Gate 3 thresholds pass.
- Human QEMU review -> visual and interaction conformance accepted.

## Evidence
- `./tests/check-runtime.sh` -> seven production core contract tests pass;
  strict Clippy and dependency-source audits pass.
- `./tests/check-foundation.sh`, `./tests/check-experience.sh`, and
  `./tests/check-architecture.sh` -> all accepted Gate 1-3 regressions pass
  after introducing the production core.

## Decisions and limitations
- Only Gate 2 and Gate 3 accepted contracts may shape implementation.
- A defect requiring a parallel path fails this gate; it does not justify one.
- Prototype crates remain retained evidence; production adapters depend only on
  `outpost-core` and do not import a prototype model.
- The production core is implemented and host-verified. Smithay, GTK, direct
  session, real-client, performance, and recovery integration remain pending.

## Delivery strategy
- Working branch: `hdae/4-core-desktop-runtime`
- Intended base: `main` at accepted Gate 3 merge commit `8bc9e2b`
- Pull request: intended, but creation and publication are not authorized
- Planned commits: gate alignment and production boundaries; model/scene and
  deterministic tests; renderer and authoritative Workspace framebuffers;
  input/window management; native shell and session recovery; integration,
  performance, and evidence checkpoint
- Actual commits: `d523046` (Gate 4 authorization and checkpoint), followed by
  the production core/model commit containing this record

## Review policy and outcome
Gate 4 execution and a human QEMU demonstration checkpoint were approved by the
project owner on 2026-12-08. Visual, input, always-live Overview, performance,
and runtime behavior require explicit project-owner acceptance before closure.
