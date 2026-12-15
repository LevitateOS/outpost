# Workspace Files and Search

## Source
Project-owner review on 2026-12-14 found that the accepted Files and Search
surfaces still present fixed demonstration data instead of the active
Workspace's real filesystem.

## Goal
Make Files a truthful, responsive quick browser and Search a truthful unified
Workspace search surface, with all filesystem discovery performed inside the
owning Workspace's isolation boundary.

## Approved scope
- Add a narrow typed file-query service to the Workspace supervisor and route
  requests from the owning shell without granting the shell ambient filesystem
  visibility.
- Return bounded locations, directory entries, filename/metadata search
  results, and exact paths using a versioned protocol with explicit errors.
- Replace the fixed Files demonstration with real locations, navigation,
  breadcrumbs, sorting, selection, keyboard activation, loading, empty, stale,
  unavailable, and permission-denied states.
- Keep Files a quick browser; hand full management work to Nautilus at the
  selected location.
- Replace the fixed Search catalog with real application, Settings, file, and
  folder providers; debounce queries, cancel stale presentation, rank results,
  and activate the exact target.
- Preserve Host Access, Ephemeral, Sandboxed, and approved-share visibility.
- Add deterministic protocol, hostile-path, isolation, cancellation, bounded
  traversal, UI-model, regression, and Rocky QEMU evidence.

## Non-goals
- File-content indexing or remote/cloud search.
- Replacing Nautilus with copy, move, rename, trash, restore, or properties
  workflows.
- Guarded per-file authorization, portals/devices, or changes to the deferred
  guarded-filesystem profile.
- Host-wide search from a disposable Workspace.
- A new rendering path, upstream dependency patch, or privileged filesystem
  broker.

## Completed work
- [x] Audited Files and Search and proved both use fixed sample data.
- [x] Confirmed the shell runs outside the Workspace filesystem boundary and
  the supervisor runs inside it.
- [x] Approved a dedicated stacked branch and separate pull request delivery.
- [x] Approved filename/metadata search for this gate and deferred content
  indexing and full file mutations.

## Remaining work
- [x] Implement and test the Workspace file-query protocol and bounded engine.
- [x] Implement exact-path activation inside the owning Workspace.
- [x] Replace Files sample data with the real asynchronous quick browser.
- [x] Replace Search sample data with real provider results.
- [ ] Run local and Rocky automated verification and retain evidence.
- [ ] Stop for project-owner Rocky QEMU interaction and visual review.

## Acceptance criteria
- Files never displays invented entries: every location and row comes from the
  active Workspace or is an explicit empty, loading, unavailable, stale, or
  error state.
- Files can navigate real directories, move back/up, filter the current
  location, select a row, open the exact file or folder, and open the current
  location in Nautilus.
- Search returns real installed Outpost applications, implemented Settings
  destinations, and Workspace-visible files/folders, with stable ranking and
  exact activation.
- Filesystem enumeration and recursive search execute inside the Workspace
  supervisor. A shell request is accepted only from its attributed Workspace,
  and disposable Workspaces cannot reveal undeclared host paths.
- Traversal is bounded by result, entry, depth, response-size, and time limits;
  symlink directories are not followed; malformed, non-UTF-8, disappearing,
  denied, and oversized inputs fail safely.
- Slow queries never block compositor rendering or GTK input. Superseded search
  results are discarded and cannot replace a newer query.
- Earlier shell, compositor, Workspace isolation, launch, editor, and Gate 6.7
  behavior remains intact.
- The project owner accepts the complete Files and Search interaction and
  visual treatment in Rocky Linux 10 AArch64 QEMU.

## Verification plan
- `cargo test --manifest-path crates/outpost-workspace/Cargo.toml --locked` ->
  protocol, traversal, hostile-path, limits, metadata, and activation models
  pass.
- `cargo test --manifest-path crates/outpost-shell/Cargo.toml --locked` ->
  response parsing, ranking, navigation, stale-result rejection, and surface
  regression tests pass.
- `cargo test --manifest-path crates/outpost-compositor/Cargo.toml --locked` ->
  shell attribution, request handoff, exact-path launch, and prior compositor
  regressions pass.
- Strict all-target Clippy for all three crates -> no warnings.
- Foundation and QEMU harness contracts -> branch remains reproducible and the
  image includes the exact implementation.
- Rocky controlled fixtures -> Host Access sees its real fixture; disposable
  profiles see only their private home and declared shares; denied and vanished
  paths produce bounded visible recovery; large trees remain responsive.
- Rocky pointer/keyboard journey -> browse, back/up, filter, select, open,
  search, cancel by typing, exact activation, empty state, and error recovery
  all work in the owning Workspace.
- Human visual review -> density, hierarchy, loading feedback, result ranking,
  keyboard focus, and failure presentation are accepted.

## Evidence
- Initial audit: `crates/outpost-shell/src/main.rs` constructs fixed Files rows
  and `crates/outpost-shell/src/workflows.rs` defines six fixed Search results.
- `outpost-workspace` owns bounded locations, directory listing, recursive
  filename search, canonical scope authorization, symlink non-traversal,
  exact-byte wire encoding, and exact-path activation.
- The compositor attributes every Files/Search/open request to the requesting
  shell Workspace before passing one bounded request to that Workspace's
  supervisor.
- Files now presents only live locations and entries, with asynchronous
  loading, back/up navigation, current-folder filtering, selection, empty and
  error states, exact opening, and Nautilus handoff.
- The Files surface now uses a conventional two-pane layout: Computer, the
  signed-in user's home, common folders, and approved shares appear as compact
  places on the left; a compact Name/Type/Size listing appears on the right.
- Exact file activation now asks GIO for the detected MIME type and configured
  default application inside the Workspace. Missing associations fall back
  deterministically to Outpost Editor for text/source, Firefox for supported
  viewable media, or Nautilus reveal for unknown types; directories open in
  Nautilus. The Rocky fixture proves `text/plain` currently has no default and
  therefore uses the Outpost Editor fallback instead of silently exiting.
- Search now uses the actual Outpost application catalog, implemented Settings
  destinations, and debounced Workspace filename results. Query generations
  prevent a superseded response from replacing newer results.
- Portable verification on 2026-12-14: 16 `outpost-workspace` library tests
  and 24 `outpost-shell` tests pass; strict Clippy passes for both portable
  targets; foundation, architecture, Editor, and QEMU harness contracts pass.
  The exact branch then built and redeployed successfully inside Rocky Linux;
  33 Workspace target tests, 24 shell tests, and 84 compositor tests pass.
  The restarted service is active with `NRestarts=0`. Project-owner
  interaction and visual acceptance remain.
- Follow-up correction on 2026-12-14: portable 16 Workspace library and 24
  shell tests plus strict Clippy pass. Commit `0f92c0b` rebuilt and redeployed
  successfully in the retained Rocky VM; 35 Workspace target tests, 24 shell
  tests, and 84 compositor tests pass. GIO reports `/etc/hosts` as `text/plain`
  and reports no default application for that type. `outpost-session.service`
  is active with `NRestarts=0` after deployment.

## Decisions and limitations
- The supervisor is the only filesystem discovery authority because it already
  lives inside the Workspace mount namespace. The shell remains presentation
  and intent only.
- Requests use a typed versioned control record and a one-request stream passed
  through the compositor after peer-Workspace attribution. The supervisor
  writes the potentially larger bounded response directly, so neither the GTK
  thread nor compositor render loop performs filesystem traversal.
- This gate uses bounded live filename/metadata traversal. A persistent index
  or Tracker integration requires separate evidence and is not selected here.
- Full file management remains in Nautilus; this gate does not build a second
  file manager.

## Delivery strategy
- Working branch: `hdae/6.8-workspace-files-search`
- Intended base: `hdae/6.7-shell-experience` (stacked; rebase after Gate 6.7)
- Pull request: intended as a separate stacked pull request; publication is not
  authorized yet
- Planned commits: gate and protocol; Workspace file engine and handoff; real
  Files surface; unified Search surface; Rocky verification and evidence
- Actual commits: `3bbfe55`, `57bc85e`, `b3ebd2c`, `9c448b0`, and
  `14c1055`; Rocky evidence commit pending

## Review policy and outcome
Human checkpoint. Automated passage does not close the gate. Stop after the
exact branch is deployed to Rocky QEMU for project-owner interaction and visual
acceptance.
