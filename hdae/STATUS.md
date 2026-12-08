# Project status

## Outcome and invariants

Create Outpost as a beautiful, lightweight, fast, clean, and simple Rocky Linux
Wayland desktop. Each Workspace has exactly one authoritative scene and live
framebuffer; Work and Overview sample it; rendering and input share geometry;
Overview is always live while visible; every Workspace contains all of its
applications and descendant processes in one isolation container; rendering is
damage-driven; Rust, Smithay, and GTK 4 are confirmed; upstream dependencies
remain pristine and unpatched.

## Current gate

Gates 1 and 2 were accepted by the project owner and moved to `gates-done/`.
The project owner approved Gates 2 and 3 as a sequential batch with a separate
human checkpoint after each gate. Gate 3, Architecture and performance
feasibility, is active.

Confirmed project-owner direction now includes:

- the product is named Outpost;
- the main always-live Workspace page is named Overview;
- every gate provides a runnable demonstration for approval or rejection;
- the first real runtime demonstration is Rocky Linux 10 AArch64/ARM64 in QEMU
  on macOS from the Rocky cloud QCOW image;
- Overview always shows live Workspace framebuffers;
- Workspace is the only user-visible term for an application environment;
- tiled/floating and pointer-focus behavior are configurable, and tiled windows
  cover the full work area;
- all applications and descendant processes in a Workspace run inside that
  Workspace's single isolation container;
- remote API AI providers come first, with local settings and root/central
  overrides; and
- the former Gate 7 is decomposed into five demonstration gates.

## Last evidence

- Legacy inventory: 35 gate manifests reviewed and mapped into twelve new gates.
- Asset inventory: seven basic Workspace/Overview mockups and two runtime
  backgrounds moved; settings/dialog/modal/launcher references excluded.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`.
- `git diff --check` -> passed with no output.
- HDAE discovery links resolve to the repository-local managed skill copies.
- Repository inventory -> 35 legacy gate manifests and 12 new manifests.
- Historical commit subjects below retain the former working name as exact
  repository evidence.
- Foundation commit -> `a7bc1ee` (`Establish clean New Desktop foundation`).
- Initial checkpoint commit -> `0c0993f` (`Record New Desktop foundation checkpoint`).
- Architecture/gate refinement commit -> `2a1ac6b` (`Refine New Desktop architecture and gates`).
- The complete project tree moved from the temporary `new-desktop/` directory
  into the standalone Outpost repository; the temporary directory was removed.
- Standalone repository baseline commit -> `abc993f` (`Establish standalone
  Outpost foundation`).
- Initial standalone commits `abc993f` and `3530a64` were pushed to `main`.
- Gate 1 accepted by the project owner after review of the foundation and gate
  map.
- Gate 2 and Gate 3 batch, dedicated-branch strategy, and separate human
  checkpoints approved by the project owner on 2026-12-07.
- Gate 2 experience contract, deterministic tiling model, shared token source,
  native GTK 4 prototype, and eight canonical references implemented on
  `hdae/2-experience-design-system`.
- `./tests/check-experience.sh` -> all six model tests, audits, native GTK build,
  Clippy, and byte-for-byte reference regeneration passed.
- Native prototype launch -> application remained running on macOS with GTK
  4.24.2 until stopped after verification.
- `make qemu-test` -> clean Gate 2 build and verification in an ephemeral Rocky
  Linux 10 AArch64 guest; GDM started an auto-login Wayland session and the GTK
  prototype remained running. GNOME/Mutter hosted this prototype and was not
  represented as the Outpost compositor.
- Gate 2 accepted by the project owner on 2026-12-07 with direction to replace
  the hosted GNOME session with the direct Outpost Wayland session in Gate 3.
- Gate 3 dependency/protocol/renderer/direct-session decisions are recorded in
  `docs/GATE-3-ARCHITECTURE.md`; released Smithay 0.7.0 and gtk-rs 0.11.5 are
  pinned without patches, forks, or Git dependencies.
- `./tests/check-architecture.sh` -> six scene/scheduler tests and strict Clippy
  pass; dependency override and Git-source audits pass.
- `make qemu-test` -> fresh Rocky Linux 10.3 AArch64 build passes and starts the
  unprivileged Outpost Smithay process directly on `tty1` with its own DRM
  framebuffer and `wayland-1` socket. GDM is inactive; GDM and GNOME Shell are
  not installed; no GNOME Shell or Mutter process is running.
- Direct real-client probe -> Smithay's Pixman renderer imports committed XDG
  surface buffers into the Outpost-owned DRM framebuffer; libinput pointer and
  keyboard events use the same full-output geometry; controlled Ptyxis and its
  agent remained active under the direct session.
- Fresh `make qemu-test` after the real-client change -> rebuilt the Rocky base
  inputs, used a new ephemeral overlay, passed Gate 1-3 tests and strict Linux
  Clippy, and required the direct service, Wayland socket, and controlled
  Ptyxis process before reporting readiness.
- Real-client composition milestone commit -> `1b0834e`.
- Two-Workspace runtime probe -> Ptyxis and Firefox stayed active; the
  compositor registered two XDG surfaces, rendered them into two independent
  authoritative `MemoryRenderBuffer` framebuffers, sampled those same buffers
  side by side in Overview, and emitted the harness-checked exact readiness
  state `2 live Workspace framebuffers`.
- Latest clean `make qemu-test` -> a fresh ephemeral overlay passed every Gate
  1-3 regression and strict Linux Clippy before reaching that two-live-
  Workspace readiness state.
- Two-Workspace Overview milestone commit -> `87e49fa`.
- Shared Overview transform probe -> rendering and pointer targeting now use
  the same card rectangles; pointer coordinates are inverse-scaled into the
  selected Workspace surface. The exact midpoint/outside-card test and a fresh
  Rocky QEMU run passed.
- Shared Overview transform milestone commit -> `3cc3a63`.
- Controlled live-workload probe -> Ptyxis and Firefox independently update
  terminal/browser content every 250 ms. F1 selects Overview; F2/F3 select a
  full-size Workspace. The compositor uses one `workspace_views` layout for
  both rendering and inverse input, and Work/Overview reference the same
  `MemoryRenderBuffer` index.
- Fresh `make qemu-test` -> exit 0 after normal shutdown of a new ephemeral
  Rocky Linux 10.3 AArch64 overlay. Gate 1-3 tests, strict Linux Clippy, and all
  three compositor tests passed. The fixed two-second runtime probe verified
  advancing total commits, each Workspace's commits and renders, output frames,
  and frame callbacks while Overview remained visible.
- Changing live Workspace milestone commit -> `8c3ad1f`.

## Incomplete or unverified

- Exact container mechanism, cross-Workspace sharing behavior, configuration
  precedence, QEMU invocation, and dependency versions remain decisions for
  their recorded gates.
- Delivery strategy for Gates 4 through 8 before their implementation.
- Gate 3 quantitative latency, frame-time, CPU, memory, wakeup, and damage
  budgets plus five-minute idle/active soaks remain incomplete.
- The current direct-session real-client framebuffer is a visible architecture
  milestone, not the Gate 3 acceptance demonstration.
- Gate 4 and all production implementation remain unstarted.

## Required decision and next action

Establish quantitative QEMU budgets from the fixed changing-client workload,
then run and retain the five-minute idle and active soaks.

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md`
- Reload after context shift: required
- Active gate: `hdae/gates-todo/3-architecture-performance-feasibility/GATE.md`
- Open decisions or limitations: the complete real-client workload and
  Work/Overview buffer path are proven, but quantitative budgets and soak
  evidence remain incomplete, so this is not a Gate 3 pass
- Exact next action: instrument frame time and process resource sampling,
  establish fixed QEMU budgets, then run five-minute idle and active soaks
