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

Gate 1, Clean project foundation, was accepted by the project owner and moved
to `gates-done/`. The project owner approved Gates 2 and 3 as a sequential
batch with a separate human checkpoint after each gate. Gate 2, Experience and
design system, has reached its runnable demonstration checkpoint and remains
open pending project-owner acceptance. Gate 3 may begin only after that review.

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

## Incomplete or unverified

- Exact container mechanism, cross-Workspace sharing behavior, configuration
  precedence, QEMU invocation, and dependency versions remain decisions for
  their recorded gates.
- Gate 2 visual quality, interaction quality, journeys, states, tokens,
  components, and motion direction have not yet received project-owner
  acceptance.
- Delivery strategy for Gates 4 through 8 before their implementation.
- Gate 3 and all production implementation remain unstarted.

## Required decision and next action

Project owner runs and reviews the Gate 2 native GTK 4 demonstration, then
accepts it or provides changes before Gate 3 begins.

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md`
- Reload after context shift: required
- Active gate: `hdae/gates-todo/2-experience-design-system/GATE.md`
- Open decisions or limitations: human visual and interaction acceptance;
  prototype versions are not Gate 3 dependency selections; one macOS GDK
  skipped-frame timing warning was observed during launch
- Exact next action: run the documented prototype, review Work and Overview,
  exercise every control/state, and accept or reject Gate 2
