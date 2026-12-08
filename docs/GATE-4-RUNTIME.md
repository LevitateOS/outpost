# Gate 4 production runtime boundaries

Gate 4 replaces the disposable Gate 2 and Gate 3 models with production
modules. Prototype crates remain retained evidence and are not imported by the
production runtime.

## Dependency direction

```text
outpost-core <- compositor adapter <- Smithay and renderer backends
             <- native shell adapter <- GTK 4
             <- session adapter <- systemd and platform lifecycle
```

`outpost-core` is the only owner of Workspace, window, layout, focus, scene,
view, and frame-scheduling state. It has no toolkit, renderer, Wayland, or
process-control dependency. Platform adapters translate native events into its
typed transitions and render the exact plans it returns.

## Core contracts

- `Workspace` owns mapped windows, tiled and floating geometry, focus policy,
  explicit stacking, popups, overlays, one modal, and one monotonically
  increasing revision.
- `TileTree` implements the accepted largest-tile subdivision. It preserves
  the split tree so closing a window collapses its sibling into the parent and
  swapping windows never changes geometry.
- `ScenePlan` is the single ordered source for both composition and reverse hit
  testing: wallpaper, rail, empty state or clients, popups, overlays, scrim,
  and modal.
- `FrameId` identifies the authoritative Workspace framebuffer revision.
  `View` applies only a viewport transform, so Work and Overview cannot acquire
  separate content identities.
- `FrameScheduler` coalesces damage and callbacks only for currently visible
  Workspaces. Inactive damage remains pending until that Workspace becomes
  visible, and clean state does not schedule work.

## Adapter rules

- Smithay surface identity maps to `WindowId` or `SurfaceId` once. The adapter
  may retain renderer resources but cannot keep a second layout, stack, focus,
  or hit-test model.
- The renderer composes each `ScenePlan` into exactly one live framebuffer per
  Workspace. Output Work and Overview sample that buffer directly.
- GTK 4 owns shell controls and accessible presentation. Shell commands are
  typed requests to the core model; GTK never synthesizes Workspace pixels.
- systemd owns process restart. Runtime restoration is expressed as model
  state, never inferred from renderer metrics or logs.

## Verification boundary

`tests/check-runtime.sh` runs the dependency-free model contract on every host.
Linux and Rocky QEMU checks add Smithay, GTK, real-client, rendering, input,
performance, failure, and recovery evidence without changing the core model.

`make qemu-test` is the routine human-review path: it builds the current
production compositor and shell in a fresh Rocky overlay, boots directly into
Outpost, verifies readiness, and leaves the live desktop open. It does not
replay accepted gate suites or run long soaks. `make qemu-verify` is the
explicit evidence path for regression suites, runtime checks, performance,
final-close lifecycle, and forced recovery.

## Implemented production adapters

- Smithay renders the `ScenePlan` returned by `outpost-core` into one live
  `MemoryRenderBuffer` per Workspace. Work and Overview sample that same buffer.
- The direct DRM output uses two scanout buffers and vblank page-flip events;
  Outpost never redraws into the framebuffer QEMU is currently displaying.
  Damage remains pending independently for each buffer, so alternating buffers
  cannot resurrect pixels from an older frame.
- Rendering and pointer targeting use the same `View` transform. There is no
  screenshot, preview cache, reconstructed card, or second hit-test path.
- XDG toplevels map once to core windows. XDG popups use Smithay's released
  popup manager and grabs; parented dialogs compose over the real scene with a
  shared-token scrim.
- Floating XDG move/resize requests update core geometry; tiled move requests
  swap core tile identities without changing tile geometry.
- The native GTK 4 shell supplies one rail and one real empty-state surface per
  Workspace and sends typed Overview, Workspace, layout, and focus commands.
- Explicit XDG destruction, Wayland client disconnect, controlled close, and
  forced session restart all converge on core lifecycle transitions.

## Fixed performance result

The full default Rocky Linux 10.3 AArch64 `make qemu-test` run on 2026-12-08
passed five active minutes at 16.03% of one vCPU and 64,548 KiB RSS, with zero
RSS growth, 12.957 ms maximum render time, and 2.867 ms maximum
input-to-present latency. Five idle minutes passed at 0.02% CPU with exact zero
commit, render, output-frame, or callback drift. The raw retained record is in
`hdae/gates-todo/4-core-desktop-runtime/evidence/PERFORMANCE.txt`.

For current QEMU verification, active CPU is the primary performance
constraint and remains capped at 35% of one vCPU. At least 99.9% of active
frames must complete within 33.333 ms and no render may exceed 100 ms. The
frame-time bounds may not be reached through forced redraws or increased CPU
utilization; existing memory, idle, input-latency, and wakeup limits remain in
force. Actual-hardware qualification remains Gate 8 work.
