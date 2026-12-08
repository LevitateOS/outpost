# Clean project foundation

## Source
Project-owner restart direction after the legacy implementation accumulated
correctness, input, and performance regressions.

## Goal
Establish a self-contained, implementation-free project with authoritative
HDAE state, consolidated gates, retained basic visual references, explicit
architecture boundaries, and deterministic foundation validation.

## Approved scope
- Establish a standalone Outpost repository without copying legacy
  implementation code.
- Review and map every legacy gate into the new ledger.
- Persist product, architecture, design-system, engineering, and checkpoint
  documents.
- Move basic Workspace/Overview mockups and existing runtime backgrounds.
- Exclude Settings and other non-basic dialog/window mockups.
- Install self-contained HDAE discovery links from the current managed copy.
- Add a deterministic foundation validator.

## Non-goals
- Selecting final dependencies or protocol versions.
- Implementing compositor, shell, service, application, or policy code.
- Accepting retained mockups as final design.
- Deleting the legacy source or HDAE history.
- Pushing, opening a pull request, or publishing.

## Completed work
- [x] Created the clean directory and HDAE control plane.
- [x] Consolidated all 35 legacy gates into twelve bounded new gates.
- [x] Defined architecture, design-system, performance, and simplicity contracts.
- [x] Moved seven basic mockups and two backgrounds.
- [x] Excluded Settings/dialog/modal/launcher mockups and all legacy source.
- [x] Added foundation validation.

## Remaining work
- [x] Project owner reviewed and accepted the foundation and gate map.

## Acceptance criteria
- The new project is self-contained and contains no legacy source code, build
  output, upstream patch, or pseudo-Workspace implementation.
- The Outpost project root is also its Git repository root.
- Exactly twelve gate manifests exist and every legacy gate is mapped.
- HDAE discovery links and manifest validate.
- The retained asset set contains only basic Workspace/Overview references and
  backgrounds; no Settings/dialog/modal/launcher mockup is present.
- Architecture explicitly requires one Workspace scene/framebuffer, shared
  render/input geometry, an always-live Overview, damage-driven scheduling, one
  application container per Workspace, Rust/Smithay/GTK 4, and pristine
  upstreams.
- `./tests/check-foundation.sh` exits zero from the Outpost repository root.

## Verification plan
- `./tests/check-foundation.sh` -> exits zero and reports foundation passed.
- `find . -type f | sort` -> only documented foundation, assets, HDAE skill,
  tests, and gate manifests; no product source.
- `git diff --check` -> no whitespace errors.
- Human review -> confirms gate consolidation and visual references.

## Evidence
- Legacy manifest review -> 35 gates accounted for in `LEGACY-GATE-MAP.md`.
- `./tests/check-foundation.sh` -> `Outpost foundation passed`.
- `git diff --check` -> passed with no output.
- HDAE discovery links resolve to the repository-local managed skill copies.
- Repository inventory -> 35 legacy manifests and 12 new manifests.
- Signed foundation commit -> `a7bc1ee`.
- Signed initial checkpoint commit -> `0c0993f`.
- Signed architecture and gate refinement commit -> `2a1ac6b`.
- Standalone repository commits `abc993f` and `3530a64` are present on
  `origin/main`.
- Project owner directed the project to continue after pushing the initial
  commits to `main`.

## Decisions and limitations
- The legacy repository remains historical evidence and is not imported.
- Retained images are references, not automatically accepted contracts.
- The initial implementation branch for future gates remains a human decision.
- The product name is Outpost. The project now lives in its standalone
  repository; the temporary `new-desktop/` location has been removed.

## Delivery strategy
- Working branch: `main` for the standalone repository baseline
- Intended base: not applicable for the repository baseline
- Pull request: not created or authorized
- Planned commits: signed foundation; initial checkpoint; architecture/gate
  refinement; final evidence reconciliation
- Actual commits: source-repository lineage `a7bc1ee` (foundation), `0c0993f`
  (initial checkpoint), `2a1ac6b` (architecture and gate refinement), and
  `d97ff2a` (Outpost terminology); standalone repository baseline `abc993f`;
  final evidence reconciliation `3530a64`; closure state is recorded by the
  signed commit containing this record

## Review policy and outcome
Accepted by the project owner on 2026-12-07 after the standalone repository
foundation was pushed to `main` and the project owner directed work to continue.
