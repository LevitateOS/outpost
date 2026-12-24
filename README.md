# Outpost

Outpost is a clean restart of the Rocky Linux desktop project. It keeps
the product intent and selected visual references, but carries forward no
runtime implementation.

The new architecture is deliberately small:

- one authoritative scene and framebuffer per Workspace;
- an Overview that always displays live views of those authoritative Workspace
  framebuffers, never screenshots, snapshots, or reconstructed previews;
- one scene graph shared by rendering, hit testing, focus, and input routing;
- damage-driven rendering with no polling preview loop;
- Rust with Smithay for the native Wayland compositor and GTK 4 through gtk-rs
  for the native shell, built from stable upstream APIs without product patches
  or forks;
- a single reusable design system for first-party surfaces; and
- one containerized isolation domain per Workspace for every application and
  descendant process launched there, with explicit cross-Workspace sharing; and
- narrow process and capability boundaries that can be tested independently.

The governing words are **beautiful, lightweight, fast, clean, and simple**.
They are acceptance criteria, not aspirational labels.

In product language, **Workspace** is the only name for a user environment that
contains applications and windows. **Outpost** describes the complete product
and Wayland session; the UI never calls an individual Workspace a desktop.

## Authority

- Product intent: [`hdae/PROJECT.md`](hdae/PROJECT.md)
- Architecture and invariants: [`hdae/ARCHITECTURE.md`](hdae/ARCHITECTURE.md)
- Gate order and checkpoint policy: [`hdae/PLAN.md`](hdae/PLAN.md)
- Current resumable state: [`hdae/STATUS.md`](hdae/STATUS.md)
- Engineering boundaries: [`docs/ENGINEERING-CONTRACT.md`](docs/ENGINEERING-CONTRACT.md)
- Design-system contract: [`docs/DESIGN-SYSTEM.md`](docs/DESIGN-SYSTEM.md)
- Legacy-gate consolidation: [`hdae/LEGACY-GATE-MAP.md`](hdae/LEGACY-GATE-MAP.md)

## What was intentionally retained

`design/mockups/` contains the basic Workspace and Overview references. It does
not contain Settings, dialog, modal, launcher, Files, or Search mockups.
`design/backgrounds/` contains the two current Workspace and Overview
backgrounds. The retained Overview background still has its legacy
`summary-wallpaper.png` filename. These files are references until Gate 2
explicitly accepts them.

## What was intentionally left behind

No source code, build output, dependency patch, snapshot pipeline, hidden
Workspace traversal, reconstructed preview, or old test harness is part of this
project. The previous repository remains historical evidence only.

## Start here

```sh
./tests/check-foundation.sh
```

Build and boot the active Gate 3 direct Outpost session in an ephemeral Rocky
Linux 10 AArch64 QEMU guest:

```sh
make qemu-test
```

The first run prepares a reusable local base image; every test run copies the
current checkout into a fresh disposable overlay, builds and verifies it in
Rocky Linux, and then starts the Smithay-based Outpost session directly on the
QEMU display without GNOME/Mutter. See
[`tools/qemu/README.md`](tools/qemu/README.md) for host prerequisites and
configuration.

Implementation may begin only after the relevant gate is approved. A gate that
passes automated checks remains open until its recorded review boundary is met.

## RPM builds

Use `make rpm` on Rocky Linux or `make qemu-rpm` for an isolated Rocky QEMU
build. Both write source and binary RPMs to the project root; generated RPMs
and build directories are ignored. See [packaging/README.md](packaging/README.md)
for prerequisites, source snapshots and rebuild instructions.
