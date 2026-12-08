# Engineering contract

## Purpose

This contract prevents the clean implementation from growing the parallel
paths, hidden state, and render/input disagreement that made the prior runtime
fragile.

## Module boundaries

The implementation will expose explicit interfaces around these responsibilities:

1. **Model** — immutable identifiers and typed state transitions for outputs,
   Workspaces, windows, focus, isolation domains, policy, and shell surfaces.
2. **Scene** — one ordered scene graph per Workspace, including wallpaper,
   rail, clients, popups, overlays, scrims, and modals.
3. **Layout** — pure functions from state and output geometry to scene geometry.
4. **Renderer** — damage tracking and composition of a Workspace scene into its
   authoritative framebuffer.
5. **Input** — coordinate transforms, hit testing, focus, keyboard routing, and
   grabs against the same scene graph the renderer consumes.
6. **Shell protocol** — a small versioned contract for native shell intent and
   state; it never receives authority to synthesize Workspace pixels.
7. **Session and policy** — Workspace container ownership, process attribution,
   persistence, capabilities, explicit sharing, and recovery outside the render
   loop.

Dependencies point inward toward typed contracts. Platform adapters implement
interfaces; domain state does not import toolkit, renderer, or process-control
details.

## Non-negotiable invariants

- A Workspace has exactly one authoritative scene and framebuffer.
- Work and Overview sample that same framebuffer at different transforms. While
  Overview is visible, every Workspace view remains live as applications change;
  no snapshot or independently rendered substitute is allowed.
- Rendering, hit testing, focus, and input use the same geometry and stack.
- Popups and modals participate in the Workspace scene in their real order.
- In tiled mode geometry comes from one pure layout function, covers the full
  available work area whenever an application exists, and leaves no wallpaper
  visible between or behind tiled windows. One window consumes 100%, two consume
  50% each, and three consume 50% + 25% + 25%; higher counts require an accepted
  deterministic subdivision rule before implementation.
- Tiled versus floating mode and pointer-focus behavior are configurable.
  Floating click-to-raise and the selected focus policy update the same explicit
  stack that renders.
- Rendering is event- and damage-driven. Timers may pace animation, never poll
  for unchanged content.
- No framebuffer readback is used to construct Overview.
- No app-window reconstruction, snapshot cache, hidden traversal, or parallel
  pseudo-Workspace exists.
- Every application and descendant process launched in a Workspace belongs to
  that Workspace's single containerized isolation domain. Cross-Workspace
  access requires explicit policy and attributable sharing.
- Upstream dependencies remain pristine and pinned through ordinary package or
  Cargo metadata.

## Simplicity rules

- One owner for each mutable state transition.
- One implementation for each behavior; shared behavior is a named component
  or pure function, not copied code.
- No global mutable state. Shared ownership must be explicit and bounded.
- A module has one reason to change and a testable public contract.
- Abstractions are introduced at real boundaries above; wrappers that only
  rename one call are rejected.
- Production code contains no feature-specific compatibility path for a test.
- Logging and metrics are observational and cannot drive product state.

## Performance rules

- Idle means no continuous repaint, polling, or callback feedback loop.
- Pointer and keyboard event handling must remain bounded independently of the
  number of inactive Workspaces.
- Overview composition scales existing Workspace framebuffers on the GPU; it
  does not recomposite applications for each card, and remains live while
  Overview is visible.
- Damage is coalesced once per presentation interval.
- Performance gates report frame time, input latency, CPU, memory, wakeups, and
  damage volume from reproducible workloads.

Initial budgets are finalized in Gate 3 from the Rocky Linux 10 AArch64/ARM64
QEMU-on-macOS baseline built from the cloud QCOW image. Actual-hardware budgets
are established in Gate 8. Later gates may tighten accepted budgets but may not
silently weaken them.

## Test seams

- Model and layout: deterministic unit and property tests.
- Scene order and hit testing: golden scene fixtures with exact results.
- Renderer: damage and pixel-parity tests using controlled surfaces.
- Input: event-to-target tests using the rendered scene transform.
- Integration: real Wayland clients in Rocky QEMU.
- Isolation: process-tree attribution and negative cross-Workspace namespace,
  filesystem, network, IPC, device, and policy tests.
- Performance: fixed-duration, fixed-workload traces with machine-readable
  thresholds and retained evidence.
