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
