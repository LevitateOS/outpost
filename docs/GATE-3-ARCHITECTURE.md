# Gate 3 architecture decisions

This document records the feasibility stack selected for Gate 3. It does not
turn the disposable probes into Gate 4 production code.

## Pinned upstream inputs

| Boundary | Selection | Reason |
| --- | --- | --- |
| Language | Rust 2024, minimum Rust 1.88 | Required by Smithay 0.7.0. |
| Compositor library | `smithay` 0.7.0 from crates.io | Immutable released source with checksums; no Git revision, fork, patch, or vendored copy. |
| GTK client toolkit | `gtk4` crate 0.11.5, `glib` 0.22.11, `cairo-rs` 0.22.11; Rocky GTK 4.16.7-6.el10_3 | Locked client crates and the exact pristine Rocky 10.3 system toolkit proven in QEMU. |
| Event loop | Smithay's `calloop` 0.14 line | One sequential owner for compositor state; no global mutable state. |
| Direct session | libseat/logind, udev, libinput, DRM/KMS, GBM | Standard Smithay direct-session path; GNOME/Mutter is not in the runtime chain. |
| Primary renderer | Smithay GLES renderer over EGL/GBM | Hardware path supplied by pristine Smithay. |
| Fallback renderer | Smithay Pixman renderer | Explicit software path for the QEMU reference guest. |
| Seat library | EPEL 10 `libseat` 0.9.3-1.el10_3 using its logind backend | Smithay's supported direct-session boundary; pristine signed distribution package. |

The committed Cargo lockfile is the exact transitive dependency record. Cargo
`[patch]`, path replacement of upstream crates, and vendored dependency trees
are prohibited and audited.

## Gate 3 protocol surface

The feasibility compositor exposes only the protocols needed for native GTK
clients and the measured shell contract:

- core compositor, subcompositor, shared memory, output, seat, and data-device;
- XDG shell and XDG output;
- presentation time, viewporter, and fractional scale;
- Linux dma-buf when the selected renderer can import it; and
- one private, versioned Outpost feasibility protocol for Workspace identity,
  direct framebuffer sampling metadata, damage, and Overview visibility.

Layer shell, Xwayland, portals, clipboard policy, screencopy, remote desktop,
and production management protocols are excluded from Gate 3. Gate 3 may add a
protocol only when a criterion cannot be demonstrated through this set; such a
change requires an updated gate decision before implementation.

## Owned scene and framebuffer contract

Each Workspace owns one `SceneFrame` identity. Work samples that identity at
scale 1.0. Overview samples the same identity through a scale-and-translation
transform. Overview never asks a client to repaint for a preview, traverses a
hidden Workspace, reads pixels back, captures a screenshot, or constructs a
parallel representation.

Render order and input order use the same `ScenePlan`. Hit testing applies the
inverse of the exact transform used for rendering. Damage is accumulated per
Workspace and mapped into every currently visible view. A clean scene does not
schedule a frame. Frame callbacks are issued only as part of a scheduled frame,
preventing a callback-driven idle repaint loop.

## Initial Rocky ARM64 QEMU budgets

The Gate 3 reference workload is the direct Pixman fallback session at the
QEMU output's preferred mode with Overview visible, Ptyxis updating its
terminal counter, and Firefox updating its local browser counter and pulse.
After a 15-second startup stabilization, the active and idle phases each run
for 300 seconds.

| Metric | Initial budget |
| --- | ---: |
| Active compositor CPU | <= 35% of one vCPU |
| Active compositor RSS and high-water RSS | <= 96 MiB |
| Active RSS growth | <= 8 MiB |
| Active context switches | <= 120/s |
| Active output frames | <= 90/s and no more than surface commits |
| Maximum render time | <= 33,333 us |
| Maximum input-to-present time | <= 25,000 us |
| Idle compositor CPU | <= 1% of one vCPU |
| Idle RSS growth | <= 1 MiB |
| Idle context switches | <= 5/s |
| Idle commits, Workspace renders, output frames, callbacks | exactly zero change |

These are feasibility budgets for the Rocky 10.3 ARM64 QEMU software-renderer
reference, not hardware targets. Gate 8 establishes hardware budgets. The
retained raw counter snapshots are in the active Gate 3 evidence directory.

## Shell boundary

The compositor owns outputs, Workspace scene identities, surface placement,
focus, render order, input routing, damage, and frame scheduling. GTK owns
shell controls and content but never owns a second Workspace renderer or
Overview preview. Gate 3 proves this boundary; Gate 4 replaces disposable
interfaces with the production contract.

## Rejected alternatives

- GNOME/Mutter hosting Outpost: rejected because Outpost must be the Wayland
  compositor and session.
- Smithay Git `master`: rejected because a moving source does not give Gate 3
  reproducible evidence. A later gate may propose a pinned commit only with a
  reproducible blocker against 0.7.0.
- Forking or patching Smithay/GTK: prohibited by project architecture.
- Winit/X11 nested compositor as acceptance evidence: useful only for local
  debugging and cannot satisfy the direct-session QEMU criterion.
- Screenshot, screencopy, readback, or reconstructed Overview cards: prohibited
  because they create a second preview path or stale representation.
