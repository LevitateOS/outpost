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
- Keep Files compact, while supporting direct navigation/opening, typed paths,
  drag-to-move, Trash, and user-managed sidebar bookmarks inside the owning
  Workspace. Hand broader management work to Nautilus.
- Replace the fixed Search catalog with real application, Settings, file, and
  folder providers; debounce queries, cancel stale presentation, rank results,
  and activate the exact target.
- Let a Files drag dwell briefly over the Applications rail control to open
  that panel, then let an explicit Editor or Browser drop open the file in the
  selected application without moving it. Let a drop into an existing terminal
  insert the safely quoted Workspace path at the cursor without executing it.
- Add one global, persisted application-favorites list, seeded with Browser,
  Terminal, and Editor, and expose Favorites as the first Applications tab.
- Expand the Files list with truthful type, size, modified, and last-accessed
  metadata from the owning Workspace.
- Replace the ad hoc file context menu with a compact grouped menu containing
  Open, Open With, Open in Terminal, Copy, Move, Trash, and Get Info actions.
- Let Get Info present the exact path, detected type/MIME, size, access and
  modification times, and Unix permissions. Let Open With enumerate every
  GIO-compatible installed application for the detected type rather than only
  Outpost-managed applications.
- Preserve Host Access, Ephemeral, Sandboxed, and approved-share visibility.
- Add deterministic protocol, hostile-path, isolation, cancellation, bounded
  traversal, UI-model, regression, and Rocky QEMU evidence.

## Non-goals
- File-content indexing or remote/cloud search.
- Replacing Nautilus with rename, restore, properties, or bulk-management
  workflows. The approved follow-up adds single-item Copy/Move/Paste because it
  is the keyboard/context-menu equivalent of the existing single-item drag.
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
- [x] Approved filename/metadata search and the compact browser interactions;
  content indexing and broader file management remain deferred.

## Remaining work
- [x] Implement and test the Workspace file-query protocol and bounded engine.
- [x] Implement exact-path activation inside the owning Workspace.
- [x] Replace Files sample data with the real asynchronous quick browser.
- [x] Replace Search sample data with real provider results.
- [x] Implement direct activation, editable paths, stable one-click panel
  opening, system places, Trash, drag-to-move, and removable bookmarks.
- [x] Render the client drag icon, expose eligible drop targets, and add
  right-click Copy/Move/Paste with standard desktop file clipboard formats.
- [x] Implement drag-hover Applications opening and explicit Editor/Browser
  file-open drops without changing Files move semantics.
- [x] Implement global persisted application favorites and the seeded default
  Applications presentation.
- [x] Run local and Rocky automated verification and retain evidence.
- [x] Add expanded metadata columns and protocol coverage.
- [x] Add the refined context menu, Get Info, full GIO Open With, and Open in
  Terminal.
- [x] Move Favorites into the Applications tab row.
- [x] Re-run portable and Rocky verification for this approved follow-up.
- [x] Publish standard desktop file drag data so existing terminals insert the
  dropped Workspace path without changing Files-to-Files move behavior.
- [ ] Stop for project-owner Rocky QEMU interaction and visual review.

## Acceptance criteria
- Files never displays invented entries: every location and row comes from the
  active Workspace or is an explicit empty, loading, unavailable, stale, or
  error state.
- Files opens from the rail on the first click; it can navigate real
  directories by direct row activation, back/up, an editable exact path, and
  current-folder filtering. Files open with their default handler.
- The signed-in user's home is the first system place. Computer, common
  folders, and Trash remain immutable system places. User bookmarks appear
  below a divider, survive panel reopening, and can be removed by right-click.
- Dragging a visible file or directory onto a directory or system place moves
  it within the owning Workspace. Dropping it into the bookmark area adds a
  removable bookmark instead of moving it.
- Dwelling a dragged file over Applications opens that panel after a short
  delay. Dropping it on Editor or Browser opens the same path in that explicit
  application and never moves the source. Other application targets reject the
  drop clearly. Dropping a Files item into an existing terminal inserts its
  quoted path at the cursor and does not execute a command.
- Application favorites are global, persist in Outpost preferences, survive
  shell restart, and are visible as the first Applications tab. A fresh profile
  starts with Browser, Terminal, and Editor starred.
- Files rows show Name, Type, Size, Modified, and Last Accessed using metadata
  returned by the owning Workspace; unavailable timestamps remain explicit.
- The file context menu is compact and grouped. Get Info truthfully reports
  exact path, detected type/MIME, size, timestamps, and Unix permissions.
  Open With lists all compatible GIO applications and launches the selected
  application for that exact path. Open in Terminal launches a terminal rooted
  at the selected directory, or at a selected file's parent directory.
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
  response parsing, metadata formatting, Open With parsing, ranking,
  navigation, stale-result rejection, and surface regression tests pass.
- `cargo test --manifest-path crates/outpost-compositor/Cargo.toml --locked` ->
  shell attribution, request handoff, exact-path launch, and prior compositor
  regressions pass.
- Strict all-target Clippy for all three crates -> no warnings.
- Foundation and QEMU harness contracts -> branch remains reproducible and the
  image includes the exact implementation.
- Rocky controlled fixtures -> Host Access sees its real fixture; disposable
  profiles see only their private home and declared shares; denied and vanished
  paths produce bounded visible recovery; large trees remain responsive.
- Rocky pointer/keyboard journey -> first-click rail opening, browse by row,
  typed paths, back/up, filter, open, move by drag, bookmark add/remove, Trash,
  search, cancel by typing, exact activation, application-hover opening,
  explicit Editor/Browser drops, favorite persistence, empty state, and error
  recovery, metadata columns, Get Info, GIO Open With, Open in Terminal, and
  the Favorites tab all work in the owning Workspace.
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
- Follow-up regression correction on 2026-12-16 keeps the file-open guard only
  for the duplicate click gesture, then releases it after 250 ms. A file can
  therefore be opened again after its Editor window closes, or opened in an
  additional Editor window, without restoring the earlier double-open race.
- Extensionless text files now route to Outpost Editor from their detected
  text MIME type before consulting a generic system default. This keeps files
  such as `/home/outpost/foobar` inside the requesting Workspace instead of
  handing them to a desktop-activated GNOME Text Editor process.
  Rocky passes the exact regression plus all 44 Workspace tests and strict
  all-target Clippy. The installed release supervisor matches the tested build;
  the restarted session is active with `NRestarts=0`.
- The isolation configuration page now exposes an explicit `Save configuration`
  action beside `Back`; both actions commit a pending valid share and return to
  the creation summary. The summary owns the single `Start Workspace` action.
  Creation failures stay on-screen in full and produce a visible notification
  instead of looking like an inert button. Folder shares are mounted from a
  descriptor-cloned detached mount, so a source under a subsequently private
  path remains the same pinned directory; the Rocky probe covers `/tmp` shared
  at `/foobar`. Closing the final Editor tab now closes the
  Editor instead of synthesizing a new Untitled tab.
- Settings reserves non-overlay scrollbar space, removes its outer right and
  bottom padding, and restores that breathing room inside the scroll content,
  so the scrollbar sits on the panel edge without covering controls.
- The Files surface now uses a conventional two-pane layout: Computer, the
  signed-in user's home, common folders, and approved shares appear as compact
  places on the left; a compact Name/Type/Size listing appears on the right.
- Exact file activation now asks GIO for the detected MIME type and configured
  default application inside the Workspace. Text/source types route
  deterministically to Outpost Editor before generic defaults; missing
  associations fall back to Firefox for supported
  viewable media, or Nautilus reveal for unknown types; directories open in
  Nautilus. The Rocky fixture proves that even when GNOME Text Editor is the
  `text/plain` default, extensionless text still uses Outpost Editor instead of
  silently escaping the requesting Workspace.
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
- Direct-management correction on 2026-12-14: commit `0d0c66c` removes the
  stale delayed panel close, makes the path editable, directly activates rows,
  puts Home first, adds Trash, and keeps moves/bookmarks inside the Workspace
  supervisor. Portable 17 Workspace library and 24 shell tests plus strict
  Clippy and repository contracts pass. The exact revision rebuilt and
  redeployed in Rocky; 36 Workspace target tests, 24 shell tests, and 84
  compositor tests pass. `outpost-session.service` is active with
  `NRestarts=0`.
- Follow-up interaction correction replaces GTK `MenuButton` rail triggers
  with ordinary GTK buttons and explicitly anchored popovers, matching the
  Overview button's reliable first-click activation path. Files now uses a
  compact 36-pixel toolbar, native path completion from current entries and
  places, and a single-flight open guard that dismisses the panel before
  launching the default handler. Editor explicitly requests right-aligned
  minimize, maximize, and close controls. Portable 24 shell, 18 token, and 98
  Editor tests pass with strict shell and Editor Clippy. Exact revision
  `9248ffe` rebuilt and deployed in Rocky; 36 Workspace target tests, 24 shell
  tests, and 84 compositor tests pass. `outpost-session.service` is active with
  `NRestarts=0`; project-owner interaction remains pending.
- Overview input correction clears the intercepted Overview press on its
  matching release, re-targets the Wayland pointer before button delivery, and
  permits first-click rail input during the tail of the Workspace zoom. Files
  now uses a 32-pixel toolbar with a bounded search field, always provisions
  the immutable Downloads system place, and routes empty or text-named files
  to Outpost Editor before generic GIO defaults. Exact revision `f8d5e83`
  rebuilt and deployed in Rocky; 36 Workspace target tests, 24 shell tests,
  and 85 compositor tests pass. The service is active with `NRestarts=0`;
  project-owner pointer and visual review remains pending.
- Window-control correction removes the Editor's hand-packed replacement
  controls and lets `GtkHeaderBar` own the standard right-aligned control
  group in every Editor window. Firefox retains its integrated title bar but
  now uses the same five-pixel end inset as GTK headers. Portable 98 Editor
  tests/checks and 18 shared-token tests pass. Exact revision `733163e`
  rebuilt and deployed in Rocky; `outpost-session.service` is active with
  `NRestarts=0`. Project-owner visual review remains pending.
- Overview zoom correction makes only the selected Workspace interpolate
  between its own Overview card and the full output. Sibling cards now fade in
  place instead of borrowing the selected Workspace's full-screen geometry,
  so left and right cards have symmetric focal motion and the reverse path
  returns to the same card. Exact revision `14205cf` rebuilt and deployed in
  Rocky; focused left/right geometry and existing transition regressions pass,
  strict compositor Clippy passes, and the service is active with
  `NRestarts=0`. Project-owner visual review remains pending.
- Search activation correction routes the Files application result to the
  existing Outpost Files panel instead of launching Nautilus. Editor launches
  are now non-unique GTK application instances, preserving the requesting
  Workspace's Wayland client attribution rather than forwarding a later launch
  to an Editor process in another Workspace. Portable 25 shell tests and 98
  Editor tests/checks pass with strict shell and Editor Clippy. Exact revision
  `2a4dfaa` rebuilt and deployed in Rocky; direct protocol launches created two
  Editor processes and one authoritative Editor window in each of Workspaces 1
  and 2. `outpost-session.service` is active with `NRestarts=0`; project-owner
  interaction remains pending.
- Overview layering correction makes the selected Workspace the topmost render
  element throughout both spatial and reduced-motion transitions. This removes
  the index-dependent case where the left Overview card could composite above
  a right-card zoom. Exact revision `e13208c` rebuilt and deployed in Rocky;
  focused tests prove both left and right selections retain topmost ordering,
  strict compositor Clippy passes, and `outpost-session.service` is active with
  `NRestarts=0`. Project-owner visual review remains pending.
- Editor title-bar correction moves the conditional tab-overflow control into
  the title widget, leaving GTK's native minimize, maximize, and close group as
  the outermost right-edge content. The Editor contract now rejects packing
  overflow content into the HeaderBar's end section. Exact revision `96aedce`
  rebuilt and deployed in Rocky; all 98 Editor checks pass and
  `outpost-session.service` is active with `NRestarts=0`. Project-owner visual
    review remains pending.
- Files drag feedback now uses GTK's native drag-icon surface to carry a compact
  icon-and-name badge with the pointer, fades the source row, and visibly
  highlights eligible directory, system-place, and bookmark destinations on
  enter/leave. Existing Workspace-supervised move and bookmark semantics are
  unchanged. Portable 25 shell and 19 token tests plus strict Clippy pass.
  Exact revision `65165c8` rebuilt and deployed in Rocky;
  `outpost-session.service` is active with `NRestarts=0`. Project-owner visual
  and interaction review remains pending.
- Drag visibility and file-operation correction on 2026-12-15: the compositor
  now tracks and renders Smithay's client DnD icon surface above Workspace
  content and damages both the old and new pointer regions. A held-button Rocky
  framebuffer capture proves `foobar.txt` follows the pointer as a labeled
  badge while Downloads has the amber target outline; the post-drop capture
  proves the source disappeared and the Downloads place became current.
  Right-click on a file presents Copy and Move, and right-click on an eligible
  destination presents Paste Here. Outpost publishes and consumes
  `x-special/gnome-copied-files` and `text/uri-list`; all actual copy/move work
  still passes through the attributed Workspace supervisor. Rocky passes 88
  compositor, 26 shell, and 23 Workspace library tests plus 15 additional
  Workspace binary tests. Strict compositor and shell Clippy pass. Workspace
  strict Clippy reaches one pre-existing unrelated `then(|| value)` warning in
  the supervisor test module.
- Drag visual refinement on 2026-12-15: the carried file is now a compact,
  translucent icon-and-name pill offset below-right of the pointer with a small
  Move cue. The source row recedes to 48% opacity, while eligible destinations
  receive a quiet inset wash, brighter icon and label, and a two-pixel amber
  leading edge. A held-button Rocky framebuffer capture verifies the complete
  interaction without obscuring the destination. Rocky still passes 88
  compositor, 26 shell, and 19 token tests; strict compositor and shell Clippy
  pass, and the live session reports no GTK CSS or runtime warnings.
- Failed Copy and Move operations now raise a bounded Outpost notification in
  addition to the Files footer error. A controlled Rocky move of the empty
  `foobar.txt` file from Home to Computer (`/`) produced the toast “Couldn’t
  move ‘foobar.txt’” with the denied destination and reason; the source remained
  present and `/foobar.txt` was not created. Rocky passes 27 shell and 88
  compositor tests plus strict Clippy for both crates.
- Application handoff and favorites correction on 2026-12-15: the Applications
  rail target opens after a 500 ms file-drag dwell; Browser and Editor are the
  only accepting application targets, and use an explicit, Workspace-attributed
  open-with request without moving the source. A controlled Rocky journey
  dragged `/home/outpost/outpost-drag-test.txt` through Applications into
  Browser and Editor; Firefox opened the exact `file:///` URI and Editor opened
  the same empty document. The session remained active with `NRestarts=0`.
- Application favorites are stored once in global Outpost preferences, filter
  unknown and duplicate identifiers, and seed Browser, Terminal, and Editor.
  The deployed Rocky Applications page renders those three favorites above the
  complete catalog and exposes a star control on every catalog card. Portable
  verification passes 20 Workspace library, 28 shell, and 19 token tests plus
  strict Clippy. Rocky verification passes 25 Workspace library, 1 Ptyxis
  compatibility, 15 supervisor, 28 shell, and 89 compositor tests plus strict
  compositor and shell Clippy.
- Notification interaction correction on 2026-12-16: clicking a toast body now
  expands it to show its complete wrapped title and detail, pins it beyond the
  configured timeout and pointer hover, and retains it when newer notifications
  arrive. The close control remains the explicit dismissal path. The exact
  source passes 91 Rocky compositor tests and strict all-target Clippy; the
  deployed session is active with `NRestarts=0`. A controlled live click and
  framebuffer capture after the configured timeout verify the expanded toast
  remains visible with its full failure text.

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
- The quick browser now owns the explicitly approved direct open, single-item
  copy/move, Trash, and bookmark interactions. Rename, restore, properties, and
  bulk management remain in Nautilus.
- Explicit application-card file drops remain limited to Editor and Browser.
  Files also publishes a standard desktop file payload so an already-open
  terminal can accept the path directly; no terminal is launched automatically.
- Open in Terminal remains the explicit context-menu action for launching a new
  terminal rooted at a selected location.

## Delivery strategy
- Working branch: `hdae/6.8-workspace-files-search`
- Intended base: `hdae/6.7-shell-experience` (stacked; rebase after Gate 6.7)
- Pull request: stacked pull request #9 is merged; the 2026-12-16 correction
  commit is prepared on the recreated Gate 6.8 branch for separate review
- Planned commits: gate and protocol; Workspace file engine and handoff; real
  Files surface; unified Search surface; Rocky verification and evidence
- Actual commits include `3bbfe55`, `57bc85e`, `b3ebd2c`, `9c448b0`,
  `14c1055`, `0d0c66c`, `9248ffe`, `97f320d`, `0d6b7ce`, and `f8d5e83`;
  window-control implementation `733163e`; Overview zoom correction
  `14205cf`; Search activation correction `2a4dfaa`; Rocky evidence commit
  `4096216`; Overview layering correction `e13208c`; current Rocky evidence
  `99f6386`; Editor title-bar correction `96aedce`; current Rocky evidence
  `9ced0ba`; Files drag-feedback implementation `65165c8`; current Rocky
  evidence `436b78b`; drag visual refinement `645b44d`; file-operation failure
  notification `6ffe8e2`; application handoff and favorites `61e3602`

## Review policy and outcome
Human checkpoint. Automated passage does not close the gate. Stop after the
exact branch is deployed to Rocky QEMU for project-owner interaction and visual
acceptance.
