# Appearance themes and backgrounds

## Source
Project-owner request on 2026-12-21 for user-selectable themes, highlight
colors, Workspace and Overview backgrounds, imported-image management, and
root-configurable Outpost Login Manager artwork. The owner approved this as the
first of two sequential gates after administrator-policy PR #19 merged.

## Goal
Let users personalize Outpost through one coherent Appearance experience while
administrators can provide or lock login and session appearance. Apply every
choice through the existing shared token and compositor render paths.

## Approved scope
- Add a compact native Appearance page for named Outpost themes, light/dark
  presentation where supported, and an independently selectable accent color.
- Apply the selected theme and accent consistently to the shell, compositor
  chrome, first-party GTK applications, focus, selection, switches, and buttons
  through the existing token/theme generation path.
- Let the user select separate Workspace and Overview backgrounds from an
  original bundled catalog inspired by the current Horizon artwork.
- Keep the Workspace Appearance page compact: show the current Workspace
  background as one preview row and open the thumbnail catalog as a nested
  page. Own Overview background selection from Overview Settings rather than a
  Workspace panel.
- Assign each newly created Workspace a random default-eligible bundled
  background not currently used by another active Workspace. Keep brighter
  artwork manually selectable but outside the automatic pool. After the
  eligible catalog is exhausted, return to random selection from that pool.
- Provide eight original bundled backgrounds with useful preview thumbnails,
  accessible names, and deterministic installed metadata.
- Import a locally readable PNG, JPEG, or WebP from the native Settings file
  chooser or a Files right-click action. Decode it with bounded dimensions,
  normalize it to a managed PNG, preserve a durable user library, and maintain
  a disposable render cache keyed by content digest.
- Include the same bounded native file chooser in both nested background
  pickers so personal images can be selected without leaving the target page.
- Keep previously imported images available in the Appearance catalog after
  the source file is moved or removed. Permit explicit removal only when the
  image is not selected by any target.
- Offer `Use for login screen` when administrator policy permits it. Treat the
  login background as machine-wide, require an authenticated signed-in user,
  copy rather than reference user-controlled content, and audit the change.
- Add a gear to the normal login screen for user-facing OLM presentation and
  accessibility choices. Stage changes before login and persist them only after
  successful authentication. Never expose authentication, SELinux, attempt
  limits, or other root security policy. On the session lock screen expose only
  accessibility controls.
- Add a root-owned login background default and lock. Keep session appearance
  under the existing restrict-only administrator `Theming` capability so an
  administrator can disable all user and Workspace appearance changes without
  introducing a second policy mechanism.
- Use Ember Reach as the factory OLM artwork. Initialize Overview to the same
  artwork while keeping later Login and Overview choices independent.
- Give the first Workspace a persisted random bundled background, using the
  same unused-first selection rule as later Workspaces.
- Derive one dark, subtly saturated Workspace surface palette from each
  selected background. Apply it through the existing shared token path to the
  rail, compositor chrome, dialogs, titlebars, borders, and supported GTK
  clients. Bounded analysis of imported images must produce the same contract
  with a neutral fallback when no useful color can be derived.
- Derive the Workspace accent, focus border, and inactive-border hue from the
  same background sample so active chrome is coordinated and clearly visible.
- Remove the shared status-tray box, reduce only its four glyphs, and preserve
  the existing status-button hit targets.
- Move power/restart to Overview, place the clock at the bottom of the
  Workspace rail, and narrow the rail by reducing margins without shrinking
  its icons.
- Preserve existing saved selections as the migration fallback; new factory
  defaults must not overwrite an explicit user choice.
- Add deterministic model, parser, image-boundary, persistence, policy,
  rendering, Files-action, OLM, regression, and Rocky QEMU tests.

## Non-goals
- Screensavers, idle timing, or lock-delay configuration; Gate 6.57 owns them.
- Downloading backgrounds, remote catalogs, cloud synchronization, animated
  wallpaper, video wallpaper, or third-party theme installation.
- Per-application themes, arbitrary CSS injection, executable theme packages,
  or a second rendering/token path.
- Multi-display or per-output background selection before Gate 8 qualifies the
  multi-monitor model.
- Central policy transport or directory enrollment from deferred Gate 6.3.

## Completed work
- [x] Approve the two-gate appearance/screensaver split and administrator
  precedence.
- [x] Create a dedicated branch from merged `main` after PR #19.
- [x] Map the work to checklist requirements POL-01 through POL-05, UI-08, and
  UI-09 without claiming those broader checklist rows complete.
- [x] Define the canonical appearance, background-library, target-selection,
  and administrator-policy contracts.
- [x] Add shared theme/accent generation and live compositor/application
  propagation.
- [x] Build the Appearance catalog, previews, selectors, import, removal, and
  truthful administrator-lock states.
- [x] Add Files right-click background actions and bounded image ingestion.
- [x] Produce and integrate eight original Horizon-inspired backgrounds.
- [x] Add OLM login-background defaults, user-selection handoff, root locks,
  audit, validation, and recovery.
- [x] Pass local and Rocky automated, persistence, denial, restart, and
  recovery verification.

## Remaining work
- [x] Replace the long Workspace catalog with a compact selected preview and
  nested thumbnail page.
- [x] Move Overview background selection into Overview Settings and offer the
  authenticated OLM-background handoff there.
- [x] Persist per-Workspace backgrounds and assign unused random artwork, with
  random reuse after exhaustion.
- [x] Add the bounded login-screen settings gear, staged authenticated save,
  root locks, and lock-screen accessibility-only behavior.
- [x] Rerun local and Rocky regression, persistence, policy, and visual checks.
- [x] Apply the owner-approved coordinated defaults, adaptive Workspace
  palette, Overview power control, bottom clock, and narrower rail.
- [x] Rerun local and Rocky regression and visual checks for the coordinated
  appearance revision.
- [x] Exclude brighter catalog entries from automatic assignment while keeping
  the complete catalog manually selectable.
- [x] Derive Workspace signal colors from its background and remove the boxed
  status tray without reducing control targets.
- [x] Rerun local and Rocky regression and visual checks for the final palette
  refinement.
- [x] Stop for project-owner visual, interaction, and policy review.

## Acceptance criteria
- A fresh installation uses Ember Reach for OLM and Overview, persists a
  random bundled background for its first Workspace, and does not overwrite
  existing saved choices during migration.
- Login and Overview begin with the same factory artwork but remain independent
  after either is changed.
- Every Workspace surface palette is derived once from its persisted
  background and is applied consistently to its rail, compositor chrome,
  panels, titlebars, borders, focus signal, controls, and supported GTK
  clients. Imported-image analysis is bounded and falls back to a neutral dark
  palette.
- Named theme and accent choices update the complete supported Outpost surface
  consistently without raw per-widget color overrides or a second style path.
- Workspace and Overview backgrounds are independently selectable, persist
  across session restart, render through their existing authoritative scene,
  and fall back safely if content is unavailable or corrupt.
- Each active Workspace persists its own background. New Workspace creation
  selects unused default-eligible bundled artwork when available and returns
  to that automatic pool only after all eligible choices are occupied. Brighter
  catalog entries remain manually selectable and are never automatically
  assigned.
- Exactly eight original bundled backgrounds are installed and selectable;
  each remains legible behind current shell and Overview content at 1280x800.
- Settings imports supported local images and Files exposes equivalent
  right-click actions. Imported content remains usable after its source is
  removed, duplicate imports deduplicate, and unsupported, oversized,
  truncated, symlink-raced, or non-image content fails without changing state.
- No imported filename, decoder error, or audit record leaks unrelated file
  contents, credentials, or unsafe control characters.
- A permitted user can choose the machine login background from a validated
  copied image. A root default is user-overridable only when unlocked; a locked
  root value is immutable through every user path and is restored after tamper.
- Removing an administrator lock restores the saved user choice rather than
  discarding it. Policy attribution is accurate in Settings.
- The normal greeter gear changes only user presentation/accessibility values;
  changes survive only after successful authentication. Root-locked values are
  immutable, security policy is absent, and session lock offers accessibility
  without user switching or machine-wide writes.
- Theme/background changes do not restart the compositor, shell, Workspace, or
  first-party applications unless a platform component cannot safely reload;
  every necessary restart is explicit and bounded.
- Idle CPU/wakeup behavior remains damage-driven, image decoding is bounded and
  off the compositor input path, and existing OLM, compositor, shell,
  Workspace, application, architecture, and QEMU contracts remain green.

## Verification plan
- Appearance model tests -> named themes, accent normalization, target
  independence, canonical persistence, fallback, and restrict-only precedence
  produce exact expected state.
- Image ingestion tests -> PNG/JPEG/WebP import, digest deduplication, source
  deletion, removal, corrupt/truncated/oversized input, race replacement,
  symlink handling, metadata sanitation, and atomic writes pass.
- Shared token/theme tests -> every named theme and accent produces complete
  semantic tokens and generated GTK CSS without raw alternate style paths.
- Shell and Files tests -> previews, keyboard navigation, file chooser,
  right-click actions, administrator locks, failure messages, and immediate
  refresh pass.
- Compositor tests -> Workspace and Overview backgrounds use the existing scene
  and damage paths at cover scale with deterministic crop and fallback.
- OLM tests -> root default, unlocked override, locked value, authenticated
  handoff, copied content validation, audit, logout/login, tamper, and greeter
  recovery pass without reading arbitrary user paths at render time.
- Existing component suites, formatting, strict Clippy, architecture 6/6, and
  QEMU harness contract -> no regression.
- Coordinated-default tests -> a fresh profile initializes OLM and Overview to
  Ember Reach, assigns the first Workspace through deterministic injected
  entropy, and preserves explicit legacy preferences.
- Adaptive-palette tests -> bundled metadata and bounded imported-image samples
  produce stable dark surface colors, neutral fallback, readable contrast,
  and identical compositor/GTK token output.
- Rail/Overview tests -> power is absent from the Workspace rail and actionable
  in Overview, the clock occupies the bottom rail position, the rail is narrower
  with unchanged icon sizes, and power-policy denial remains truthful.
- Automatic-background tests -> every injected entropy value resolves only to
  default-eligible artwork while the full eight-image catalog remains
  selectable.
- Workspace-signal and status tests -> background metadata deterministically
  produces surface, accent, focus, and border colors; the status tray is
  visually unboxed; its glyphs are smaller; and its hit targets are unchanged.
- Rocky QEMU scripted journey -> import, source deletion, per-target selection,
  theme/accent propagation, restart persistence, allowed login selection,
  administrator lock denial, unlock restoration, logout, and greeter recovery
  pass.
- Retained Rocky visual journey -> project owner reviews every bundled
  background, named theme, accent contrast, previews, Workspace, Overview, and
  greeter and explicitly accepts or rejects the gate.

## Evidence
- Current compositor embeds one Workspace PNG and one Overview PNG through the
  authoritative scene; the greeter reads the installed Overview PNG directly.
- Current preference and GTK-theme generation provide one existing persistence
  and semantic-style path suitable for extension.
- Current Files rows already own native right-click popovers, so background
  actions do not require another file browser or menu system.
- Current authenticated session lock and OLM supervision provide the trusted
  transition and audit boundary; no new system service is required.
- Shared tokens provide five named themes and six accents through the existing
  generated GTK CSS and compositor settings path. Workspace and Overview
  selections persist independently and rebuild their existing scenes live.
- Eight original generated assets are installed alongside the two preserved
  defaults. Settings and Files import bounded PNG/JPEG/WebP content through a
  no-follow, inode-checked, decode-normalize-digest pipeline into a durable
  library and disposable cache.
- OLM accepts a bounded authenticated-session binary handoff, validates and
  copies normalized PNG content to a root-owned `0644` SELinux-labeled file,
  audits updates and denials, and restores the saved user choice after a root
  lock is removed.
- Host verification passed Shell 46/46, OLM 19/19, tokens 28/28, Greeter 3/3,
  formatting, strict Clippy, architecture 6/6, and the QEMU harness contract.
- Rocky verification passed compositor 103/103, Shell 46/46, OLM 23/23,
  tokens 28/28, Greeter 3/3, strict Clippy, the exact ten-background install
  count, and the deterministic login-background update/lock/unlock journey.
  The final post-deployment journey passed at commit `ad7a32f` and confirmed
  `root:root:644`, `xdm_var_lib_t`, authenticated update audit, administrator
  denial audit, and saved-choice restoration.
- Retained visual evidence shows the selected Aurora artwork on the greeter at
  `/private/tmp/outpost-appearance-fixed.png` and unchanged default Overview
  artwork at `/private/tmp/outpost-desktop.png`.
- The revised Workspace picker is a compact selected-preview row that opens a
  nested thumbnail catalog. Its `Choose image...` action opens the native GTK
  file chooser and runs the existing bounded PNG/JPEG/WebP importer. Overview
  Settings owns its separate nested catalog and `Choose image...` action; that
  action launches the same bounded Shell importer and returns directly to the
  Overview catalog.
- New Workspaces persist a random currently-unused bundled background until all
  eight are occupied, then randomly reuse the bundled catalog.
- The normal greeter gear stages bundled background, 12/24-hour clock, reduced
  motion, and high-contrast choices. OLM persisted them only after a successful
  PAM authentication; a failed authentication left the presentation file mtime
  unchanged. The saved file was `root:root:0644`. Lock mode exposes only local
  accessibility controls and sends no machine presentation update.
- Final revised host verification passed tokens 28/28, OLM 21/21, Greeter 4/4,
  Shell 46/46, formatting, strict Clippy, architecture 6/6, and the QEMU
  harness contract. Revised Rocky verification passed compositor 104/104,
  Shell 46/46, OLM 25 library plus 2 Linux main tests, Greeter 4/4, and strict
  Clippy. The revised binaries are deployed in the retained VM. Final login
  settings evidence is `/private/tmp/outpost-olm-settings-final2.png`.
- Follow-up owner review selected Ember Reach as the factory login artwork and
  exposed an `EPERM` when creating a default root-enabled Host Access
  Workspace. The login fallback and the greeter's `default` catalog entry now
  both resolve to the installed Ember Reach asset.
- The Workspace failure was the privileged launcher correctly failing closed:
  OLM's systemd capability boundary omitted `CAP_SETPCAP`, so the launcher
  could not remove forbidden root capabilities before dropping to the user.
  OLM now retains that capability only long enough for the existing setuid
  launcher to close its bounding set. The launcher removes every forbidden
  capability and drops `CAP_SETPCAP` itself last; no new production setuid
  executable was added.
- Rocky passed Workspace 33 library, 17 supervisor, and 1 compatibility test;
  OLM passed 25 library plus 3 Linux main tests; Greeter passed 4/4; and all
  three strict Clippy suites passed. The live default creation flow then
  started Workspace 2 as Host Access with root escalation allowed. Its
  supervisor had empty effective/permitted/ambient sets and bounding mask
  `0x650400ef`, which excludes `CAP_SETPCAP`, `CAP_NET_ADMIN`, `CAP_SYS_ADMIN`,
  device, kernel, boot, tracing, raw-I/O, and time capabilities. Retained
  evidence is `/private/tmp/outpost-workspace-created.png`.
- Owner review then showed the pre-revision inline Workspace catalog at 10:19.
  The installed Shell already contained the nested picker, but the visible
  screenshot predated the restarted Shell processes at 10:26. Direct live VM
  verification now confirms Appearance contains one compact selected-image
  row, the row opens a separate thumbnail catalog, and that page ends with the
  bounded `Choose image...` file action. Retained evidence is
  `/private/tmp/outpost-appearance-compact.png`,
  `/private/tmp/outpost-background-picker.png`, and
  `/private/tmp/outpost-background-picker-import.png`. Shell passed 47/47 and
  strict Clippy with a new regression assertion for this page ownership.
- Follow-up review found that the nested catalog retained its long scroll
  position when returning to Appearance, its text-only return action was not
  visually clear, and the catalog expanded each item into a horizontal bar.
  Settings navigation now resets the shared detail viewport to the top, the
  nested page has an arrow-backed Appearance control, and its homogeneous
  FlowBox renders two or three columns of thumbnail tiles. Rocky and host both
  passed Shell 47/47, tokens 28/28, and strict Clippy. Live evidence is
  `/private/tmp/outpost-background-grid.png` and
  `/private/tmp/outpost-appearance-reset.png`.
- A subsequent live review showed the original reset occurred before the Stack
  changed pages, so GTK could restore the catalog offset afterward. Navigation
  now switches pages first, resets immediately, and repeats the reset after the
  next UI layout cycle. Host and Rocky each passed Shell 47/47 and strict
  Clippy. The retained Back journey at
  `/private/tmp/outpost-appearance-scroll-fixed.png` lands at the Appearance
  heading with the scrollbar at its top stop.
- Further owner testing established that all Settings pages could still scroll
  into blank space because their shared GTK Stack used the tallest hidden page
  as every page's height. The Stack is now vertically non-homogeneous and sizes
  to its visible page. Host and Rocky passed Shell 48/48 and strict Clippy. An
  excessive wheel probe stops at Appearance's final Desktop zoom row, and the
  shorter Audio page has no scrollbar. Retained evidence is
  `/private/tmp/outpost-settings-height-fixed.png` and
  `/private/tmp/outpost-settings-audio-height.png`.
- The coordinated appearance revision is implemented in commits `25eff2e`,
  `bea6c61`, and `49ce14a`. Host verification passed tokens 29/29, Shell 48/48,
  Workspace library 27/27, strict Clippy, formatting, architecture 6/6, and the
  QEMU harness contract. Rocky passed compositor 106/106, Shell 48/48, tokens
  29/29, Workspace 33 library plus 17 supervisor and 1 compatibility tests,
  and strict Clippy across all affected crates. The running release compositor
  and both Shell processes are byte-identical to the deployed binaries.
- Live Rocky evidence confirms Ember Reach on OLM, Overview with the new Power
  action, warm and teal per-Workspace palettes, a 52-pixel rail, and the clock
  in the rail's bottom position. The current supervisors export separate
  `Outpost-Workspace-1` and `Outpost-Workspace-2` GTK themes from the shared
  runtime theme directory. Retained frames are
  `/private/tmp/outpost-gate-656-final.png`,
  `/private/tmp/outpost-gate-656-overview.png`,
  `/private/tmp/outpost-gate-656-workspace.png`, and
  `/private/tmp/outpost-gate-656-workspace2.png`.
- Final owner-directed rail refinement reduces the rail from 56 to 52 pixels
  and the compact status tray from 44 to 40 pixels while retaining 44-pixel
  primary targets and unchanged icon sizes. Host passed tokens 29/29, Shell
  48/48, strict Clippy, architecture 6/6, and the QEMU harness contract. A
  clean Rocky VM deployed the release build and passed tokens 29/29, Shell
  48/48, compositor 106/106, and strict Clippy for all affected crates.
- Commit `c43e62c` marks Moonstone Drift and Tidal Glass as manual-only while
  retaining all eight picker entries. Fresh selection tests exercise 128
  injected entropy values and return only the six default-eligible entries.
  The Workspace palette now derives its contrasting accent, focus, inactive
  border, and snap-preview signals from the same persisted background sample.
  The four status glyphs are 12 pixels in the muted rail color inside their
  unchanged 28-pixel targets, with no shared border, fill, or shadow.
- Host verification passed tokens 29/29, Shell 48/48, Workspace library 27/27,
  strict Clippy for the portable affected crates, formatting, architecture 6/6,
  and the QEMU harness contract. Rocky passed tokens 29/29, Shell 48/48,
  compositor 106/106, Workspace library 33/33, and strict Clippy for all four
  affected crates. The installed compositor and Shell are byte-identical to the
  release binaries. Retained live evidence at
  `/private/tmp/outpost-gate656-workspace-final.png` shows the unboxed status
  glyphs and coordinated Solar Veil rail; active-border color remains at the
  required owner visual checkpoint and is deterministically covered by the
  compositor palette-border test.
- Follow-up commits `53596f5` and `98995a4` apply the shared muted rail color
  and reduce only the four status glyphs to 12 pixels while preserving the
  28-pixel targets.
  Host and Rocky each passed tokens 29/29, Shell 48/48, and
  strict Clippy for both affected crates; architecture 6/6 and the QEMU harness
  contract also remained green on the host. The exact branch build is deployed
  in Rocky, with retained visual evidence at
  `/private/tmp/outpost-status-12px.png`.
- Foundation verification reaches an unrelated pre-existing Gate 5.6 record
  failure: `hdae/gates-todo/5.6-pinball-3d/GATE.md lacks ## Source`. Gate 6.56
  does not modify that separate open gate.

## Decisions and limitations
- The login background is machine-wide. An unlocked administrator default may
  be replaced only by an authenticated signed-in user through a narrow OLM
  operation; the greeter never follows a mutable path in a user's home.
- Imported images have both a durable managed-library copy and a disposable
  derived render cache. Clearing caches must not destroy the user's library.
- Bundled backgrounds are original Outpost assets, not copies or derivatives
  of commercial wallpaper collections.
- The administrator session control is deliberately one existing `Theming`
  capability rather than a new set of per-setting policy keys. Login artwork
  retains its dedicated machine-wide default and lock because it renders
  before any user session exists.
- The current single-output contract uses one Workspace target and one Overview
  target. Per-output selection is deferred until the multi-display model exists.
- The independently selected accent remains the global and Overview preference.
  Inside a Workspace, the persisted background drives both neutral surfaces and
  a bounded high-contrast signal color so focus and control states coordinate
  with the artwork without weakening readability.
- Moonstone Drift and Tidal Glass remain in the eight-image manual catalog but
  are excluded from automatic assignment because their bright cyan fields
  dominate the Workspace presentation.
- Login and Overview share only their fresh-install default. Neither becomes a
  live alias of the other after initialization.

## Delivery strategy
- Working branch: `hdae/6.56-appearance-backgrounds`
- Intended base: merged `main` at `6c61e3f`
- Pull request: [#20](https://github.com/gmkurtzer/outpost/pull/20), opened
  after technical passage, project-owner acceptance, and explicit publication
  authorization
- Planned commits: gate and appearance contracts; theme/accent engine;
  background library and native UI; Files actions and bounded import; original
  bundled artwork; OLM administrator/user background policy; Rocky evidence and
  final checkpoint
- Actual commits: `77939a1`, `bb42fda`, `9522d1c`, `d08cda2`, `2cdac75`,
  `c5f9d81`, `736868d`, `7dbcd6a`, `70f435c`, `ad7a32f`, `cd567c2`,
  `d9b4801`, `1b91c48`, `7a0300a`, `1e01a0c`, `ccac2e3`, `bd9a3e5`,
  `94e681a`, `80dc7a0`, `acadf38`, `f33b1c7`, `7aaa3f1`, `ebef042`,
  `5591de7`, `91d8196`, `ac2065e`, and `7af9cbc`; plus the owner-directed
  revision `e97d151`, `25eff2e`, `bea6c61`, `49ce14a`, and `33ae1df`.
  Final palette refinement: `c43e62c`. Status-glyph refinements: `53596f5`
  and `98995a4`.

## Review policy and outcome
Human checkpoint. Owner review on 2026-12-21 requested compact/nested
background selection, Overview-owned artwork controls, per-Workspace random
artwork, and a securely bounded OLM settings gear. Implementation has resumed
inside this gate and is technically complete, including the later approved
automatic-background, Workspace-signal, and unboxed-status refinements. The
project owner accepted Gate 6.56 and authorized its pull request on 2026-12-21.
The gate is closed; pull request #20 is open for merge. Gate 6.57 has not begun.
