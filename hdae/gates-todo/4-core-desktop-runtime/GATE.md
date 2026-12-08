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
- [ ] None.

## Remaining work
- [ ] Implement each approved module behind its Gate 3 interface.
- [ ] Satisfy Gate 2 visual and accessibility references.
- [ ] Pass the full functional, failure, soak, and performance matrix.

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
- Not run.

## Decisions and limitations
- Only Gate 2 and Gate 3 accepted contracts may shape implementation.
- A defect requiring a parallel path fails this gate; it does not justify one.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: model/scene, renderer, input/windows, shell, integration/evidence
- Actual commits: pending

## Review policy and outcome
Human QEMU demonstration checkpoint. Visual, input, always-live Overview,
performance, and runtime behavior require explicit project-owner acceptance.
