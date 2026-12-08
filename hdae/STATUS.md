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

Gate 1, Clean project foundation, is **partial** and remains in
`gates-todo/`. The project structure, twelve-gate map, architecture,
design-system boundaries, retained basic mockups, backgrounds, self-contained
HDAE discovery, and foundation validator have been prepared. Human review has
not occurred. The project now has its final standalone repository boundary.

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

## Incomplete or unverified

- Human confirmation of the revised gate boundaries and retained visual
  references.
- Exact container mechanism, cross-Workspace sharing behavior, configuration
  precedence, higher-count tiling subdivision, QEMU invocation, and dependency
  versions remain decisions for their recorded gates.
- Delivery strategy for Gates 2 through 8 before their implementation.
- All product implementation; no source code has been imported or created.

## Required decision and next action

Review Gate 1 and the twelve-gate map. If accepted, move Gate 1 unchanged to
`gates-done/`, then align Gate 2 and Gate 3 scope/checkpoints before execution.

- Active skill: `hdae-development`
- Skill path: `.agents/skills/hdae-development/SKILL.md`
- Reload after context shift: required
- Active gate: `hdae/gates-todo/1-clean-project-foundation/GATE.md`
- Open decisions or limitations: Gate 1 human acceptance; future branch policy
- Exact next action: present Gate 1 for human review
