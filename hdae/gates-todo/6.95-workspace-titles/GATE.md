# Editable Workspace titles

## Source
Project-owner request on 2026-12-16.

## Goal
Every Workspace has a user-editable persisted title that can be set while the
Workspace is created and changed from its Overview summary.

## Approved scope
- Add a focused title field to the New Workspace summary.
- Preserve the numbered `Workspace N` title when the user leaves the field
  blank.
- Show the persisted title in the Overview summary and Workspace context menu.
- Let the user select the title in the Overview summary, edit it, save it, or
  cancel without changing the Workspace.
- Persist titles in the existing compositor preferences and migrate existing
  preferences to their numbered defaults.
- Bound and normalize title input so it cannot corrupt the preferences format
  or overflow the Overview UI.
- Add deterministic model, hit-target, input, persistence, and regression tests.

## Non-goals
- Renaming applications, windows, profiles, or filesystem paths.
- Synchronizing titles between users or machines.
- Changing Workspace identifiers or isolation ownership.
- Merging or closing a pull request.

## Completed work
- [x] Confirm the requested creation and Overview-summary workflows.
- [x] Inspect current Workspace naming, preferences, creation, and summary paths.
- [x] Implement persisted Workspace titles.
- [x] Implement creation-time title entry.
- [x] Implement Overview-summary rename.
- [x] Run portable and Rocky verification and deploy the exact tested build.

## Remaining work
- Project-owner interaction and visual review.

## Acceptance criteria
- New Workspace shows an editable title initialized to the next numbered
  default and starts with the entered title.
- A blank or whitespace-only title resolves to that Workspace's numbered
  default.
- Existing preferences without title fields load unchanged with numbered
  defaults.
- Selecting the title in an active Workspace's Overview summary opens a focused
  rename control; Save persists the normalized title and Cancel preserves the
  previous title.
- Restarting Outpost restores every persisted title.
- Overview summary and context menu display the edited title without changing
  Workspace IDs, isolation policy, opening, closing, or layout behavior.

## Verification plan
- Compositor unit tests -> title normalization, legacy preference migration,
  serialization round-trip, creation defaults, summary rename targeting, and
  save/cancel behavior pass.
- Existing compositor suite and strict all-target Clippy -> pass on Rocky.
- Existing architecture and QEMU harness checks -> pass.
- Rocky interaction probe -> create a named Workspace, rename it from the
  summary, restart the session, and observe the same title.

## Evidence
- macOS `cargo test --manifest-path crates/outpost-core/Cargo.toml --locked` ->
  18 runtime-contract tests passed.
- `sh tests/check-architecture.sh` -> six architecture-model tests and the
  Gate 3 architecture contract passed.
- `sh tests/check-qemu-harness.sh` -> passed.
- Rocky `cargo test --manifest-path crates/outpost-compositor/Cargo.toml
  --locked` -> 92 passed, including title normalization, legacy migration,
  round-trip persistence, creation targeting, and existing regressions.
- Rocky strict all-target compositor Clippy -> passed with no warnings.
- The exact committed release build was deployed; `outpost-session.service` is
  `active` with `NRestarts=0`.

## Decisions and limitations
- Titles belong to the compositor's existing per-Workspace preferences because
  Workspace slots and their policies already persist there.
- `Workspace N` remains the migration and blank-input fallback; titles do not
  replace stable numeric Workspace IDs.

## Delivery strategy
- Working branch: `hdae/6.95-workspace-titles`
- Intended base: `hdae/6.9-disposable-root-overlay` at `64b5fef`
- Pull request: intended as a separate stacked review if later authorized
- Planned commits: gate and contract; persisted title model; creation and
  Overview interactions; Rocky verification and checkpoint evidence
- Actual commits: `a0243ef`, `04985c9`, `1bdb27a`, plus the final evidence
  commit.

## Review policy and outcome
Human checkpoint. Deterministic verification passes and the exact committed
build is deployed. The gate remains open for project-owner interaction and
visual review. Publication and merge remain separate decisions.
