# Outpost workflows and application platform

## Source
Consolidates legacy Gates 10 through 13.

## Goal
Design and implement the first complete Outpost workflows and native platform
surfaces through the accepted design system without one-off UI or privileged
shell coupling.

## Approved scope
- Design then implement distinct Applications, Files, Search, and Settings
  surfaces plus core Write, Meet, Browse, and Create journeys.
- Use a real terminal and web browser as initial representative applications;
  add small example clients only for deterministic protocol, lifecycle, failure,
  and interaction cases that real applications cannot reliably reproduce.
- Implement notifications, portals, permissions, accessibility preferences,
  supported GTK integration, and extension lifecycle/isolation.
- Define small versioned application and extension contracts.
- Cover launch, focus, restore, interruption, crash, offline, denial, and recovery.
- Give every newly mapped window foreground keyboard focus, then resume the
  configured pointer-focus policy on the next pointer motion; provide a
  per-Workspace new-window placement preference with Efficient as the default
  and Stacked as the alternative.
- Allow Overview to create a dynamic number of Workspaces without imposing a
  product-level fixed maximum. Gate 5 owns their shell/compositor lifecycle;
  forked-process ownership, container-like isolation, and Ginux-backed
  capabilities remain Gate 6 work.
- Provide an Overview-level Settings surface for user-wide appearance, scale,
  scrolling, notifications, and accessibility preferences. Layout, focus, and
  placement remain per-Workspace. Root and organization-managed override
  precedence remains Gate 6 work.
- Enforce shared tokens and components across every first-party surface.

## Non-goals
- Copying excluded legacy Settings/dialog mockups.
- Styling unsupported third-party toolkit internals.
- Ambient extension authority or in-process privileged plugins.
- Agent, managed-policy, or system-care implementation.

## Completed work
- [x] Confirmed that the retained original mockups define the intended final
  visual quality; Gate 2 canonical images define behavior and state coverage,
  not a replacement end theme.
- [x] Established the initial Overview and Applications visual direction using
  the mineral backgrounds, original atmospheric treatment, and accepted flat
  live-Workspace model.
- [x] Drafted the complete primary surface family for Overview, Applications,
  Files, Search, and Settings with one narrow Workspace rail and dismissible
  shared panels; the project owner later directed that the implementation use
  centered modal presentation, then returned the panels to a rail-adjacent,
  top-aligned placement.
- [x] Project owner accepted the five primary surface mockups on 2026-12-08 as
  the authoritative Outpost visual architecture and directed implementation.
- [x] Project owner accepted the Date/Time and Notifications reference on
  2026-12-08, requested no further mockup generation, and directed that
  remaining behavior be proven in the runnable implementation.
- [x] Implemented the accepted mineral theme as shared semantic tokens and
  native GTK 4 components for the narrow Workspace rail, Applications, Files,
  Search, Settings, Date/Time, and Notifications surfaces.
- [x] Implemented compositor-owned Overview chrome with the accepted summary
  wallpaper, live full-frame Workspace views, card states, close controls,
  labels, and bottom actions while retaining one authoritative render/input
  geometry path.
- [x] Refined the runnable Overview after project-owner review: restored the
  exact accepted gold-seam background treatment, applied a strong yellow border
  and broad yellow glow to every Workspace, and integrated compact close
  controls without covering live pixels.
- [x] Bound representative terminal, browser, and file launches to the
  originating Workspace's private Wayland connection.
- [x] Added an Overview-owned Workspace context menu so secondary clicks never
  leak into live applications, and exposed only implemented open and layout
  actions.
- [x] Routed wheel and touchpad axis frames through the compositor to the
  focused Wayland client while keeping Overview previews non-interactive.
- [x] Replaced the delayed dual axis/detent delivery with one immediate
  continuous scroll path and added a persisted Slow/Standard/Fast speed choice
  to Settings.
- [x] Retuned the QEMU wheel profiles so Slow, Standard, and Fast produce
  visibly distinct movement at substantially lower rates, and added a
  persisted Natural Scrolling switch that defaults to On. Corrected the
  Outpost-to-libinput direction mapping after live review showed that Natural
  and conventional scrolling were presented in reverse.
- [x] Added hover-owned Workspace chrome: the strong perimeter remains stable,
  while the broad gold glow and larger circular close control appear only for
  the Workspace under the pointer.
- [x] Implemented Overview Workspace deletion with immediate removal for an
  empty Workspace, an explicit confirmation when applications are running,
  last-Workspace protection, live-view reflow, and inactive-Workspace routing.
- [x] Refined Overview hover ownership so every Workspace retains a thin
  subdued yellow perimeter, while the bright gold edge, glow, and close control
  follow the pointer.
- [x] Softened the canonical Overview wallpaper's mineral-fold transitions and
  added sparse low-contrast center ribbons without changing its palette, gold
  seams, negative space, or compositor-owned rendering path.
- [x] Added one token-generated Outpost GTK 3/4 theme for supported launched
  applications, including dark windows, mineral header bars, controls,
  popovers, selections, scrollbars, and client-side window borders.
- [x] Published the default dark appearance through the standard desktop
  `color-scheme` setting, supplied Ptyxis its supported dark interface setting,
  and added a thin compositor-owned mineral edge around every client window.
- [x] Replaced the placeholder Settings controls with working, persisted
  application appearance, Workspace layout, and Workspace focus choices.
- [x] Made successful Applications and Files launches dismiss their invoking
  panel instead of leaving it over the newly launched application.
- [x] Added compositor-owned floating-window edge and corner resize zones so
  resizing does not depend on application-provided window decorations.
- [x] Standardize supported GTK application headers at the accepted compact
  height and publish a maximize control beside the standard window controls.
- [x] Implement floating-window maximize/restore and drag-to-snap behavior:
  top-center fills the Workspace work area, while the left and right edges
  occupy the corresponding half without changing Tiled mode.
- [x] Replaced the forced-dark keyfile backend with live standard desktop
  settings and shared dark/light mineral GTK and shell palettes.
- [x] Implemented the primary workflow checkpoint: Applications supports live
  category/query filtering and seven explicit actions; Files supports location,
  selection, and query state; Search filters and activates application, file,
  and Settings results; every Settings category is navigable; and the shell
  shows compositor-returned launch failures without dismissing the workflow.
- [x] Added Nautilus, GNOME Text Editor, and GNOME Software to the reproducible
  Rocky QEMU base so every external catalog card has a real installed launch
  target. Calendar and Settings route to their native first-party surfaces.
- [x] Corrected repeated Browser launches so Firefox receives the compositor's
  named Wayland display and asks the existing Workspace-scoped profile for a
  new window instead of starting a second `--no-remote` process against the
  locked profile.
- [x] Bound GNOME Text Editor's supported `style-variant` preference to the
  Outpost Dark/Light appearance setting so the editor follows changes
  immediately even before the Gate 5 portal backend is completed.
- [x] Reduced the hovered Workspace glow radius and opacity while preserving
  the bright perimeter, close control, and subdued idle state.
- [x] Replaced the uniform hover layers with a broader distance-based falloff,
  tightened the shared Workspace frame to an even 8-pixel inset, and removed
  the boxy GTK panel shadow in both Dark and Light appearances.
- [x] Added compositor-owned mineral Workspace wallpapers with subtly distinct
  per-Workspace crops, anchored every rail panel directly beside its invoking
  control with a visible themed pointer, and made Floating the default layout.
- [x] Replaced GTK's constrained native popover arrow with one shared
  Outpost-owned mineral pointer whose mapped coordinate comes directly from
  each invoking rail control, covering all top and bottom panels.
- [x] Refined the Workspace rail to 64 pixels without shrinking its 44-pixel
  control targets, replaced its heavy stock glyphs with an embedded symbolic
  thin-stroke SVG family rendered at 24 pixels, gave Date/Time a compact
  two-level mineral card, reduced shared GTK header bars and controls, and set
  Firefox's supported compact-density preference for its separate browser chrome.
- [x] Replaced rounded Overview cards with sharp, tightly fitted Workspace
  frames so the Overview and active Workspace use the same clean edge language.
- [x] Added GNOME-style logical output zoom at 100, 125, 150, 175, 200, 225,
  and 250 percent through Wayland fractional-scale and viewporter protocols.
  Defaults derive from physical resolution, manual choices persist, and a
  changed output signature selects a new readable default with a compositor
  toast.
- [x] Completed the Settings interaction for zoom: the slider snaps only to
  supported steps, failed changes revert visibly, and both Workspace shells
  synchronize from the persisted setting without polling or a session restart.
- [x] Added one event-driven rail item per running window rather than per
  application. Clicking an item raises and focuses that exact window. The
  misleading hover crop was removed after live review showed that a final-scene
  crop necessarily includes occluding windows; Outpost does not add a cached
  screenshot or second application render path.
- [x] Made the existing one-pixel compositor-owned client border reflect actual
  keyboard focus: the typable window uses a muted mineral-gold edge and every
  other window remains gray. The border follows the configured Click or Pointer
  policy through the existing authoritative focus path.
- [x] Standardized rail-launched panels on the accepted Settings behavior:
  every panel uses one fixed footprint and 200-millisecond crossfade, no panel
  carries a redundant close control, Applications category changes crossfade
  without changing geometry, and an outside click still dismisses through
  compositor hit testing without consuming the one click that opens a peer.
- [x] Implemented compositor-owned window minimization: the XDG minimize
  request removes the window from its Workspace scene without destroying it,
  preserves floating geometry and tiled placement, mutes its per-window rail
  item, and restores, raises, and focuses the exact window from that item.
- [x] Removed all duplicate launch cards and status copy from the empty
  Workspace. The empty scene now contains only its mineral background and rail;
  Applications, Files, and Search remain available through their canonical
  rail controls.
- [x] Made every newly mapped client or parented dialog foreground and keyboard
  focused, including the intentional exception to Pointer focus until the next
  pointer motion. Added persisted per-Workspace Efficient and Stacked placement;
  Efficient is the default and minimizes overlap through the authoritative
  Workspace model, while Stacked produces a bounded card cascade.
- [x] Established the initial compact application-density checkpoint without
  changing the accepted
  64-pixel Workspace rail: supported GTK applications use 34-pixel headers,
  24-pixel header controls, 10-point interface/monospace fonts, and an
  90-percent application text baseline, while Firefox retains compact chrome
  and renders at the same 90-percent UI baseline. The later named-preset
  control supersedes that initial default.
- [x] Corrected oversized initial floating windows: new applications now begin
  at a bounded 912x600 logical-pixel target rather than a percentage of the
  display. This matches the former 75-percent footprint at 1280x800, remains
  fixed on larger logical outputs, and clamps to a 32-pixel margin on smaller
  outputs. The controlled terminal proves the default exceeds an 80x24 grid.
- [x] Added persisted Small, Comfortable, and Large Application Scale presets
  independent of Desktop Zoom. They map to 85, 100, and 115 percent, with
  Comfortable as the default. Changes update standard GTK scaling immediately,
  prepare each Workspace Firefox profile for its next browser launch, and do
  not change the 64-pixel rail.
- [x] Refined floating drag-to-snap with an animated mineral-gold outline that
  expands to the selected target while the pointer remains in its edge zone,
  cancels immediately when the pointer leaves that zone, and commits only when
  the button is released over an active target. The 16-pixel top strip is split
  into upper-left quarter, center maximize, and upper-right quarter targets;
  the accepted 24-pixel left/right half targets remain unchanged.
- [x] Added compositor-owned notification toasts that never become Wayland
  keyboard-focus targets or pass pointer input through to applications. Toasts
  dismiss automatically, pause while hovered, expose a clickable close control,
  and persist configurable Top Left, Top Right, Bottom Left, Bottom Right plus
  Short 3-second, Standard 5-second, and Long 10-second choices. Top Right and
  Standard are the defaults, and Settings includes a live test action.
- [x] Refined notification toasts into a compact 304x68 mineral-theme treatment
  with token-backed surface, border, and text colors; a restrained hover accent;
  a compact bell glyph; tighter type and spacing; and an unchanged 28x28 close
  hit target. Stacked toasts now use an eight-pixel gap and fourteen-pixel edge
  margin without changing focus, timing, hover-pause, or corner behavior.
- [x] Audited Settings choice presentation and replaced the cramped Toast
  Location and Toast Duration segments with the same shared dropdown component
  used by Application Scale. Short binary and ternary choices remain segmented,
  Natural Scrolling remains a switch, and Desktop Zoom remains a slider.
- [x] Corrected the shared Settings dropdown implementation: Application Scale,
  Toast Location, and Toast Duration now open anchored GTK popovers that do not
  participate in page measurement or push surrounding rows. Selection remains
  inside the Settings panel. The notification test action now uses a padded,
  low-emphasis mineral button instead of the cramped solid-yellow primary style.
- [x] Aligned every binary segmented default on the right: Dark, Floating,
  Pointer, and Efficient. Pointer focus is now the fresh-Workspace and
  missing/invalid-preference default while persisted explicit choices remain
  authoritative.
- [x] Squared the outer client surfaces, decorations, and title bars of
  supported GTK 3/4 windows so they meet the compositor's square border
  without exposing a rounded corner. Rounded buttons, menus, popovers, and
  shell panels retain their existing mineral geometry.
- [x] Separated rail hover tooltips from full workflow panels in the
  compositor popup contract. Only rail-owned popups satisfying the fixed panel
  geometry can receive workflow placement and activate the modal backdrop;
  small tooltips remain constrained to their control and never darken or blur
  the Workspace.
- [x] Returned rail-launched workflow panels from output-center placement to
  equal eight-pixel insets from the rail and top of the Workspace. Panels keep
  the shared backdrop, fixed geometry, crossfade, outside-click dismissal, and
  pointer-free treatment.
- [x] Removed the mineral-yellow tint from the workflow-panel backdrop. It now
  uses a neutral translucent black while retaining the accepted darkness,
  softening pass, and rail exclusion.
- [x] Made workflow-panel opening, dismissal, and rail-button replacement use
  the same quick 200-millisecond crossfade as Settings page transitions. The
  opening reveal waits for the first mapped frame so the fade remains visible.
- [x] Preserved the workflow-panel backdrop during rail-to-rail modal
  replacement. Direct rail clicks no longer trigger compositor outside-click
  dismissal before the shell crossfade begins; workspace clicks still dismiss.
- [x] Removed the branded direct-session splash. Initial DRM scanout now uses
  only the shared dark canvas token until the authoritative Workspace scene
  renders its first frame.
- [x] Added a compositor-owned one-pixel near-black trailing edge to the
  Workspace rail for subtle separation from the wallpaper without changing
  rail width, control geometry, or Overview.
- [x] Removed the redundant `Overview` heading and numbered captions beneath
  live Workspace views without changing their authoritative geometry or the
  footer action treatment.
- [x] Replaced the fixed two-Workspace compositor state with persisted dynamic
  collections, wired Overview's New Workspace action to create or reactivate a
  complete shell-owned Workspace, and added an initial Overview Settings
  surface for user-wide appearance, application scale, scrolling, and
  accessibility defaults. New Workspace shells accept every positive
  Workspace number; process forking, isolation, and managed overrides remain
  Gate 6 boundaries.
- [x] Corrected dynamic Overview geometry so grid selection, width, and height
  are solved together instead of clipping height after width selection. Every
  live Workspace view now retains the complete 16:10 framebuffer ratio.
- [x] Reclaimed the space formerly reserved for the removed Overview heading
  and Workspace captions. The maximum-area grid is vertically centered above
  the footer; three Workspaces use a centered two-plus-one arrangement and four
  use a balanced two-by-two grid, both with 432x270 live views at 1280x800.
  Search, New Workspace, and Settings now expose a restrained borderless
  mineral glow on hover using the same rectangles that own their click targets.
- [x] Normalized the Overview footer actions to one 48-pixel-high baseline and
  content-aware widths. Search, New Workspace, and Settings now center their
  icons and labels inside the same geometry used for hover and click ownership;
  the Settings label no longer overflows its outline.
- [x] Refined the shared rail UI for final review. Workflow panels now use the
  smaller of a 640-logical-pixel cap or 80 percent of the output and scroll
  vertical overflow; Settings has roomier navigation, rows, and wrapped copy.
  The lower rail uses centered 36-pixel controls with 19-pixel icons and
  two-pixel spacing. Audio, Wi-Fi, Battery, Date/Time, and Power use compact
  purpose-built popups without the workflow backdrop; Restart and Power Off
  require an explicit confirmation before the versioned logind-backed command
  is issued. All nine fixed rail icons use one embedded 24x24 symbolic SVG
  family with consistent thin-stroke geometry.
- [x] Corrected compact status-popover handoff so an open Audio, Wi-Fi,
  Battery, Power, or Date/Time popup does not consume the first click on a peer
  control. Status popovers now use the same non-grabbing rail coordination as
  workflow panels while compositor-owned outside dismissal remains intact.
- [x] Pinned every compact status popup to one shared bottom-left Workspace
  anchor, eight pixels beside the rail and eight pixels above the lower edge.
  Tooltips and full workflow panels retain their existing placement contracts.
- [x] Removed the Gate 4 demonstration workload from normal session startup.
  A fresh Outpost session now creates the configured empty Workspaces and their
  rails without automatically launching the counting Ptyxis terminal or
  animated Firefox page. Normal user-initiated application launching remains
  unchanged, and obsolete demo runtime files are removed during startup.

## Remaining work
- [x] Preserve the complete Workspace framebuffer aspect ratio for every
  dynamic Overview layout, including the three-Workspace layout reported by
  the project owner; validate it in Rocky QEMU and update pull request #4.
- [ ] Project owner reviews and accepts the corrected live dynamic Overview
  layout before pull request #4 is merged.
- [x] Refine the shared rail UI for final review: bounded-height scrollable
  workflow panels with improved Settings spacing; a compact, centered status
  cluster; purpose-built Audio, Wi-Fi, Battery, Date/Time, and confirmed
  power/restart popups; and one normalized professional symbolic icon family.
- [x] Complete workflow contracts and interactive behavior behind every
  accepted native surface.
- [x] Implement notifications, portals, permissions, and extension lifecycle.
- [x] Validate real GTK applications, failures, accessibility, and performance.

## Runnable checkpoints

1. **Workflow surfaces** — Applications filters and launches, Files navigation
   and activation, Workspace Search filtering and result activation, complete
   Settings navigation, and visible launch-failure recovery all work through a
   versioned shell contract with representative real applications.
2. **Platform decisions** — notifications and explicit portal/permission
   requests demonstrate allow, deny, unavailable, and retry behavior without
   granting ambient authority or disturbing unrelated Workspace applications.
3. **Extension lifecycle** — a versioned manifest and out-of-process example
   extension demonstrate discovery, start, stop, crash containment, disabled
   state, and recovery with no in-process privileged plugin path.
4. **Gate matrix** — the Rocky real-application, accessibility, failure,
   restart, resource, and visual-conformance matrix passes before final human
   Gate 5 acceptance is requested.

Each checkpoint is reviewed in the live Rocky QEMU desktop. Work does not
advance past a rejected interaction checkpoint until its findings are resolved.

## Acceptance criteria
- Applications, Files, Search, and Settings are distinct, discoverable, compact,
  and visually coherent.
- Workflow panels use one bounded height derived from the smaller of the shared
  pixel cap and output-relative limit, scroll overflowing content, and retain
  usable spacing. Bottom status controls are visually smaller and more compact
  than workflow controls, open purpose-built popups without a workflow
  backdrop, and expose restart or power-off only after explicit confirmation.
- Every fixed rail control uses a centered embedded symbolic SVG from one
  consistent geometry and stroke family.
- Core workflows complete with representative real applications.
- Newly mapped windows are raised and receive keyboard focus even under Pointer
  focus; the next pointer motion over another window transfers focus normally.
- Floating window drags expose upper-left quarter, top-center maximize,
  upper-right quarter, left-half, and right-half previews; the outline animates
  without resizing the client, cancels on drag-away, and the placement is
  applied only on release over the active target. Tiled mode is unchanged.
- Efficient placement is the default and deterministically minimizes overlap;
  Stacked placement produces a bounded card cascade. Both persist per
  Workspace and are available in Settings.
- All first-party UI resolves through shared tokens and components.
- Portals, permissions, notifications, and extensions fail closed and recover
  without collapsing unrelated work.
- Supported GTK behavior and unsupported limits are documented honestly.
- Input, visual, accessibility, startup, and resource budgets from prior gates pass.

## Verification plan
- Design/state audit -> every workflow and failure state has an accepted reference.
- Component conformance -> no one-off token/control implementation.
- Rail/panel contract tests -> bounded geometry, overflow scrolling, compact
  status targets/popups, centered icon resources, and confirmed session-action
  command encoding pass.
- Contract and integration tests -> portals, permissions, notifications, and extensions pass.
- Core and compositor placement/focus tests -> new-window focus, pointer-policy
  handoff, efficient minimum-overlap placement, bounded stacking, protocol,
  persistence, and safe defaults pass.
- Compositor snap-preview tests -> target geometry, animation endpoints,
  drag-away cancellation, release-only placement, and no Tiled-mode effect
  pass.
- Rocky QEMU real-application matrix -> success, crash, denial, offline, restart, recovery pass.
- Runnable QEMU demonstration -> terminal, browser, and any bounded example
  clients complete the accepted workflows and failure/recovery journeys.
- Human review -> workflow quality and visual conformance accepted.

## Evidence

- Dynamic Overview placement refinement -> the core regression covers one
  through twelve Workspaces, exact 16:10 geometry, output bounds, overlap, and
  exact three- and four-Workspace 432x270 layouts at 1280x800. Footer hover and
  click ownership share one geometry path, and chrome changes damage the full
  output so outlines cannot remain partially stale. All 18 core and 62
  compositor tests plus strict Clippy pass on Rocky; the optimized AArch64
  compositor is deployed in the shared VM with four persisted Workspace
  shells, two representative clients, zero pending surfaces, Overview active,
  and `NRestarts=0`.
- Overview footer alignment correction -> a deterministic 1280x800 regression
  fixes the three footer frames at 136x48, 220x48, and 160x48 on one baseline.
  The rejected rounded outline has been replaced by a soft elliptical radial
  glow that fades fully transparent without drawing a button boundary. Its
  vertical origin follows the visible glyph row rather than the taller click
  target, keeping the glow centered on each icon-and-label group. All 62
  compositor tests and strict Clippy pass on Rocky, the optimized AArch64
  compositor is deployed in the shared VM, and the session is active with
  `NRestarts=0` for project-owner visual review.
- Empty startup baseline -> the compositor startup application list is
  explicitly empty, with a regression test protecting that contract. The
  Gate 4 counter terminal, animated browser page, and their runtime artifacts
  are removed. All 62 compositor tests and strict Clippy pass on Rocky; the
  optimized AArch64 compositor is deployed, no Ptyxis or Firefox demo process
  is present, legacy runtime files are absent, and the service is active with
  `NRestarts=0`.
- Final rail and panel refinement -> 16 shared-token tests, 18 shell tests, and
  62 compositor tests pass; strict Clippy passes for the affected crates,
  formatting and diff checks are clean, and optimized AArch64 shell and
  compositor builds pass in Rocky. Deterministic coverage fixes the
  640-logical-pixel/80-percent workflow-panel height contract, vertical
  overflow scrolling, 36/19/2 status geometry, nine normalized embedded SVG
  resources, compact popup classification, explicit power-action command
  encoding, and exact `loginctl` verb mapping. The single shared QEMU review
  VM runs the verified release with both Workspace shells. A live 1280x800
  capture confirms the unchanged 64-pixel rail, full-size centered workflow
  controls, compact centered lower cluster, and new power control.
- Compact status one-click handoff -> the shared status contract explicitly
  disables GTK autohide input grabs, allowing the next rail control to receive
  the same click while the coordination layer crossfades the prior popup.
  Eighteen shell tests and strict Clippy pass locally and on Rocky; the
  optimized AArch64 shell is deployed in the single shared VM with two shells,
  Ptyxis, Firefox, an active session, and zero automatic restarts.
- Compact status placement -> all five lower-rail popups share the same
  bottom-left work-area anchor while small tooltips and workflow panels remain
  independently classified. Sixty-two Rocky compositor tests and strict
  Clippy pass; the optimized AArch64 compositor is live in the shared VM with
  two shells, both representative clients, and `NRestarts=0`.

- Gate 5 final platform matrix -> 17 core, 15 token, 16 shell, 6 platform,
  2 extension-control, and 59 compositor tests pass. Strict Clippy passes for
  every affected crate; the shell and compositor optimized ARM64 builds pass
  and are deployed in the single shared Rocky VM. The versioned live
  permission contract demonstrated pending, deny, allow-once, unavailable,
  and fresh-request retry states without granting ambient authority. Standard
  D-Bus notification delivery and both Rocky portal services are active. The
  out-of-process example extension demonstrated disabled-by-default discovery,
  refused start while disabled, enable/start, forced-process crash containment,
  failed status, retry to a fresh active process, stop, and return to disabled.
  Reduced Motion and High Contrast applied and restored through the live
  contract; an unsupported launch failed visibly and boundedly. Existing
  Ptyxis and Firefox clients remained registered, the compositor used 80,556
  KiB RSS and 14.5 percent of one vCPU during the review workload, and
  `outpost-session.service` remained active with `NRestarts=0`.
- Forced restart recovery -> killing the complete compositor service cgroup
  produced a fresh compositor, both Workspace shells, and both controlled real
  clients. The recovered session retained the persisted configuration, reached
  zero pending surfaces, reported a 49,805-microsecond absolute maximum render
  time, and remained active with the one expected restart.
- `make architecture-check && make runtime-check` -> the retained architecture
  model, all 17 production runtime contracts, shared tokens, platform model,
  and extension-control tests pass. The accepted Gate 4 performance harness
  and budgets remain authoritative; the Gate 5 changes do not add a rendering,
  preview, hit-test, scheduling, or frame path.
- Supported integration and limits are recorded in
  [`../../../docs/GATE-5-PLATFORM.md`](../../../docs/GATE-5-PLATFORM.md),
  including standard GTK behavior, notification/portal boundaries,
  fail-closed permissions, and the out-of-process extension contract.

- Overview copy cleanup -> the compositor no longer renders the page heading
  or per-Workspace captions. Fifty-five Rocky compositor tests, strict Clippy,
  and the optimized AArch64 build pass. The release is deployed in the shared
  review VM with the session active and `NRestarts=0`.

- Workspace rail divider -> one shared token supplies a near-black edge and a
  compositor regression fixes it at the trailing pixel of the 64-pixel rail.
  Fourteen Rocky token tests, 53 Rocky compositor tests, both strict Clippy
  checks, and the optimized AArch64 build pass. The deployed shared VM reached
  both Workspace shells with the session active and `NRestarts=0`.

- Splash removal -> the compositor no longer contains the branded card, text,
  or bitmap-font renderer. A deterministic scanout regression proves that the
  initial DRM buffer contains only the shared dark canvas token. All 52 Rocky
  compositor tests, strict Clippy, and the optimized AArch64 build pass; the
  deployed shared VM reached both Workspace shells with the session active and
  `NRestarts=0`.

- Settings default-direction correction -> 48 Rocky compositor tests, 14 Rocky
  shell tests, and 17 core runtime tests pass, both Rocky crates pass strict
  Clippy, and optimized compositor and shell builds are deployed in the single
  review VM. The shell regression fixes the right-hand default order, the core
  regression proves new Workspaces use Pointer focus, and compositor preference
  parsing proves invalid or absent focus data fails safe to Pointer. Both live
  Workspaces are set to Pointer, the session is active, and `NRestarts=0`.

- Complete Settings persistence audit -> the live authoritative Rocky VM was
  changed to non-default values for appearance, application scale, scroll
  speed, natural scrolling, notification location and duration, desktop zoom,
  and each Workspace's layout, focus, and placement. After restarting only
  `outpost-session.service`, `preferences.conf`, both restored shell process
  environments, and compositor runtime state retained every value exactly;
  the service remained active with `NRestarts=0`. The original configuration
  was restored byte-for-byte afterward. The observed focus difference was not
  data loss: Workspace 1 was persisted as Click while Workspace 2 was persisted
  as Pointer, consistent with the accepted per-Workspace preference contract.

- Settings dropdown correction -> all 12 shell tests and 12 shared-token tests
  pass with strict Clippy for both crates and clean formatting/diff checks. Three
  fresh Rocky QEMU launches built both optimized AArch64 binaries and reached
  the direct Outpost desktop, but the host Cocoa process then exited with status
  1 before a visual interaction review could be completed. The Rocky build is
  verified; live visual acceptance of the corrected dropdown geometry remains
  pending.

- Native notification-toast checkpoint -> 46 Rocky compositor tests and 12
  shell tests pass with strict Clippy for both crates, and optimized AArch64
  compositor/shell builds are deployed. Deterministic coverage verifies all
  four anchors, exact duration values, persisted safe defaults, hover-paused
  expiry, and versioned shell commands. The live protocol accepted every
  location and duration plus repeated test toasts, then restored Top Right and
  Standard in `preferences.conf`; `outpost-session.service` remained active
  with `NRestarts=0`. Standard application-facing notification/portal delivery
  remains part of the platform-decisions checkpoint.

- Compact notification-toast refinement -> 48 Rocky compositor tests pass with
  strict Clippy and a clean optimized AArch64 build. Deterministic coverage now
  fixes the 304x68 toast geometry, 28x28 close hit target, and 76-pixel stacked
  offset. The optimized compositor is deployed in the shared QEMU VM; a live
  notification request completed in 54 ms and the system-managed session stayed
  active with `NRestarts=0`.

- Settings dropdown overlay correction -> 14 shell tests and 14 token tests
  pass locally and on Rocky, with strict Clippy for both crates and an optimized
  Rocky shell build. The shared dropdown uses an anchored `GtkPopover` rather
  than an inline `GtkRevealer`; token coverage fixes the popover surface and
  secondary test-action geometry. The build is deployed in the shared QEMU VM,
  which reached two Workspace shells with `outpost-session.service` active and
  `NRestarts=0`.

- Animated floating snap checkpoint -> 43 Rocky compositor tests pass with
  strict Clippy and an optimized AArch64 build; 17 shared-model tests and its
  strict Clippy also pass. Deterministic tests cover the 16-pixel top strip's
  left-quarter, center-maximize, and right-quarter targets, a negative check at
  20 pixels, the unchanged 24-pixel side-half targets, placement geometry, the
  160-millisecond outline interpolation, and cancellation away from all target
  zones. The verified release is deployed in QEMU with `NRestarts=0`; top-edge
  interaction remains a project-owner live checkpoint.
- Natural-scrolling correction -> 41 Rocky compositor tests and 12 shell tests
  pass with strict Clippy. The live versioned protocol accepted both disabled
  and enabled states and persisted each immediately. Enabled was restored,
  survived a session restart, and the release service remains active with
  `NRestarts=0`; physical direction remains a project-owner interaction check.
- Configurable application-scale checkpoint -> 41 Rocky compositor tests and
  12 shell tests pass with strict Clippy. The versioned live protocol accepted
  Small 85 percent, Comfortable 100 percent, and Large 115 percent; after each
  command the persisted `application-scale-percent`, GTK
  `text-scaling-factor`, and both Workspace Firefox profile values matched. A
  previous 90-percent setting normalized to the new Comfortable default. The
  release session was restored to Comfortable and remains active with
  `NRestarts=0`. Existing Firefox processes retain their current profile scale
  until their next browser launch.
- Compact application-density checkpoint -> twelve token tests and 40 Rocky
  compositor tests pass with strict Clippy. The release compositor is active in
  QEMU with `NRestarts=0`; GNOME settings report `Cantarell 10`, `Monospace 10`,
  and `text-scaling-factor=0.9`, Firefox receives
  `layout.css.devPixelsPerPx=0.9`, the controlled Ptyxis terminal remains above
  the 80x24 requirement at 109x29, and the rail token remains 64 pixels. Human
  visual acceptance remains pending.
- Compact initial-window checkpoint -> 40 Rocky compositor tests and strict
  Clippy pass, including an exact 912x600 default inside the 1216x800 work area
  beside the unchanged 64-pixel rail, the same 912x600 default on a larger
  2130x1234 work area, and safe 32-pixel-margin clamping on a 736x480 area. The
  live Ptyxis workload reports an actual 124x32 terminal grid. The release build is active in QEMU with
  `NRestarts=0` for human visual review.
- `cargo test --manifest-path crates/outpost-core/Cargo.toml --locked` -> eight
  runtime contract tests pass.
- `cargo test --manifest-path crates/outpost-shell/Cargo.toml --locked` -> pass.
- `cargo clippy --manifest-path crates/outpost-shell/Cargo.toml --locked -- -D warnings`
  -> pass.
- Rocky Linux 10 AArch64 QEMU live comparison -> Applications panel landmarks,
  Files/Search/Settings geometry, Date/Time calendar, 64-pixel rail, and native
  Overview composition were iterated directly against all six accepted visual
  architecture references at 1280x800.
- Rocky Linux compositor tests -> 19 tests pass, including authoritative
  Overview scaling, input transform, damage, cursor, launch, tiling, and
  surface-geometry regressions.
- Rocky Linux strict compositor Clippy -> pass with `-D warnings`.
- Rocky Linux 10 AArch64 QEMU Overview refinement -> release build runs with
  two complete live Workspace views, accepted warm-gold background seams,
  equal strong yellow pane borders and broad back-glow, and close controls
  contained above rather than clipped by the live framebuffer.
- Refined compositor validation -> all 19 Rocky compositor tests and strict
  Clippy pass; eight local `outpost-core` tests and shell tests/Clippy pass.
- Rocky Linux compositor input validation -> 21 tests pass, including
  Workspace context-menu ownership and wheel/touchpad axis semantics; strict
  Clippy and the optimized AArch64 build pass. The deployed direct session is
  active with `NRestarts=0`; physical scrolling remains a human demonstration
  checkpoint.
- Rocky Linux Workspace lifecycle validation -> 25 compositor tests pass,
  including shared hover/close geometry, immediate-versus-confirmed deletion,
  modal button ownership, last-Workspace protection, live-view reflow, and
  inactive-Workspace routing. Strict Clippy and the optimized AArch64 build
  pass; the deployed direct session is active with `NRestarts=0` and awaits
  project-owner visual review.
- Rocky Linux mineral GTK validation -> five shared-token tests and 26
  compositor tests pass, including deterministic hover-border and launched
  client environment contracts; shell and compositor strict Clippy and both
  optimized ARM64 builds pass. A direct GTK client reports no theme lookup or
  CSS parser warnings. The deployed session is active with `NRestarts=0` and
  shows dark GTK client chrome, a subdued idle Workspace edge, and the gold
  perimeter/glow/close control only on the hovered Workspace.
- Rocky Linux application appearance validation -> 27 compositor tests and
  strict Clippy pass; the optimized ARM64 build is deployed. GSettings reports
  desktop `color-scheme='prefer-dark'` and Ptyxis `interface-style='dark'`;
  the live terminal canvas is dark without terminal escape-code styling, every
  client window has a one-pixel mineral border inside its authoritative scene
  rectangle, and the service remains active with `NRestarts=0`.
- Rocky Linux Settings validation -> 29 compositor tests, one shell protocol
  test, and strict compositor/shell Clippy pass. The live settings matrix
  changed application appearance between standard dark/light values, changed
  Workspace 1 between tiled/floating and click/pointer focus, persisted all
  choices across a systemd session restart, and restored the review session to
  dark, tiled, click focus with `NRestarts=0`.
- Rocky Linux Overview border refinement -> 29 compositor tests, strict
  compositor Clippy, and the optimized ARM64 build pass. A fresh live capture
  shows both idle Workspace cards with a thin subdued gold perimeter and no
  broad glow; the existing hover state retains the bright perimeter and glow.
- Rocky Linux Overview wallpaper refinement -> 29 compositor tests, strict
  compositor Clippy, and the optimized ARM64 build pass. The deployed release
  remains active with `NRestarts=0`; a fresh 1280x800 framebuffer capture shows
  softer edge folds and faint center mineral extensions behind both complete
  live Workspace views without reducing title, label, or action readability.
- Rocky Linux scrolling validation -> 29 compositor tests and one shell
  protocol test pass; compositor and shell strict Clippy and optimized ARM64
  builds pass. The live protocol changed Slow and Standard immediately,
  `scroll-speed=standard` survived a full session restart, and the deployed
  service remains active with `NRestarts=0`. Physical Mac trackpad/browser feel
  remains a project-owner demonstration checkpoint.
- Rocky Linux workflow correction validation -> 30 compositor tests, six
  shared-token tests, and two shell tests pass; all three strict Clippy checks
  and optimized compositor/shell ARM64 builds pass. The running session changed
  Dark to Light and back through the shell protocol without a restart;
  `color-scheme`, `gtk-theme`, Ptyxis `interface-style`, and the first-party
  shell palette changed together, and the service remained at `NRestarts=0`.
- Rocky Linux hover-glow refinement -> 30 compositor tests and strict Clippy
  pass; the optimized ARM64 compositor is deployed with a 16-pixel glow spread
  at reduced opacity, and the review service remains active with `NRestarts=0`.
- Rocky Linux Overview depth refinement -> 30 compositor tests and seven shared
  token tests pass; strict compositor/token Clippy and optimized compositor and
  shell ARM64 builds pass. The deployed session uses a 24-pixel quadratic glow
  falloff, an 8-pixel shared frame inset, and shadow-free rounded shell panels;
  the service is active with `NRestarts=0`.
- Rocky Linux Workspace presentation validation -> 31 compositor tests, nine
  core tests, eight shared-token tests, and three shell tests pass; every
  affected strict Clippy check and both optimized ARM64 builds pass. The live
  VM renders the mineral wallpaper from each authoritative Workspace scene,
  uses a 4.5% alternate crop for Workspace 2, anchors pointed panels directly
  to the rail, and runs both Workspaces in Floating mode with `NRestarts=0`.
- Rocky Linux rail-pointer validation -> the project owner rejected both
  native GTK pointing-rectangle attempts because every tall panel still
  pointed to its own midpoint. The replacement disables that native arrow and
  draws one shared mineral pointer. Project-owner review then showed every
  owned pointer at the panel top because direct conversion between separate GTK
  native surfaces failed. A second shell-side calculation also failed because
  Outpost rendered the popup at a constrained output position but sent GTK the
  original off-screen `xdg_popup.configure` geometry. The final bounded attempt
  makes the configure geometry match the rendered parent-relative position.
  Thirty-three Rocky compositor tests, including two coordinate regressions,
  and strict Clippy pass; the optimized compositor is deployed with
  `NRestarts=0`. The project owner confirmed every visible pointer is correctly
  aligned on 2026-12-08, so the pointer remains in the accepted design.
- Rocky Linux wheel-event correction -> QEMU may provide a zero continuous
  amount together with a valid `v120` wheel detent. Outpost now uses the
  nonzero detent as the continuous fallback. Project-owner review found the
  initial correction too fast and unaffected by Settings because applications
  could select the competing wheel-step metadata and QEMU's raw amount could
  exceed one normalized detent. The current path derives wheel movement from
  `v120` when present and emits one scaled continuous stream: Slow 6.75,
  Standard 10.5, and Fast 15 units per detent. Thirty-three compositor tests
  and strict Clippy pass; the optimized build is deployed with
  `scroll-speed=slow` and `NRestarts=0`. Physical browser confirmation remains
  pending.
- Rocky Linux floating-resize cursor validation -> the compositor selects
  horizontal, vertical, or diagonal cursors from the same edge/corner hit test
  that owns resize initiation and centers each cursor on the actual boundary.
  Thirty-five compositor tests, including direction and centering regressions,
  and strict Clippy pass; the optimized build is deployed with `NRestarts=0`.
- Rocky Linux rail refinement validation -> nine shared-token tests, four
  shell tests, and all 36 compositor tests pass with every affected strict
  Clippy check. The compiled resource bundle contains all eight symbolic SVGs;
  optimized shell and compositor ARM64 builds are deployed with a 64-pixel
  authoritative rail, 44-pixel targets, 24-pixel icons, 28-pixel shared GTK
  header bars, 22-pixel controls, Firefox compact density, the bordered
  Date/Time card, and `NRestarts=0`. The session journal contains no resource,
  icon, or CSS warning.
- Rocky Linux terminal-header refinement -> Ptyxis 47.13 identifies its title
  surface as `AdwHeaderBar.main-header-bar`, whose bundled libadwaita styling
  superseded the generic theme dimensions. A user-priority GTK 4 rule now
  targets only `window.ptyxis-window` and compacts that header, its title, and
  its controls without changing Firefox or the accepted Workspace rail. Ten
  shared-token tests, all 36 compositor tests, strict compositor Clippy, and
  the optimized ARM64 build pass. The build is deployed with `NRestarts=0` and
  no GTK/CSS parser warning; project-owner visual confirmation remains pending.
- Rocky Linux floating maximize/snap validation -> supported GTK 3/4 headers
  share a 40-pixel target with 28-pixel controls, raised from 30 pixels after
  the initial increase was not visually distinguishable in project-owner review,
  and the standard decoration layout publishes
  minimize, maximize, and close controls. Floating windows preserve their
  normal geometry across maximize/restore; top-center drag fills the Workspace
  work area, and left/right drag occupies the corresponding exact half. Ten
  core tests, ten token tests, all 37 compositor tests, every affected strict
  Clippy check, and the optimized ARM64 compositor build pass. The build is
  deployed with `button-layout=':minimize,maximize,close'`, an active service,
  `NRestarts=0`, and no GTK/CSS parser warning. Runnable interaction review is
  the project-owner checkpoint.
- Rocky Linux primary-workflow validation -> eight shell tests and all 37
  compositor tests pass with strict Clippy; optimized ARM64 shell and compositor
  builds pass. The versioned shell socket returns explicit success or bounded
  failure text. Live launches of Nautilus, GNOME Text Editor, and GNOME Software
  registered three additional Workspace-owned surfaces with zero pending
  surfaces, bringing the live Overview to five real client windows. The direct
  session remains active with `NRestarts=0`; interaction quality is the current
  project-owner checkpoint.
- Rocky Linux Browser launch correction -> all 37 compositor tests and strict
  Clippy pass; the optimized ARM64 compositor is deployed. A live Browser
  action increased registered client windows from two to three with zero
  pending surfaces, an active service, and `NRestarts=0`.
- Rocky Linux Text Editor appearance correction -> the standard desktop value
  was already `color-scheme='prefer-dark'` and Text Editor was configured to
  follow it, but the GTK portal backend could not open the Outpost display and
  the appearance portal returned `NotFound`. Outpost now publishes Text
  Editor's supported `style-variant` alongside Ptyxis and the desktop setting.
  All 37 compositor tests and strict Clippy pass; an optimized ARM64 build is
  deployed. The acknowledged live sequence Dark -> Light -> Dark changed the
  desktop value and Text Editor value together, retained a registered editor
  surface with zero pending surfaces, and left the service active with
  `NRestarts=0`.
- Rocky Linux zoom and per-window rail validation -> eleven core tests, ten
  shell tests, and all 39 compositor tests pass; strict shell and compositor
  Clippy pass. The optimized ARM64 compositor and shell build successfully.
  The live 1280x800 session exercised every supported zoom step and reported
  the expected logical sizes: 1280x800, 1024x640, 853x533, 731x457, 640x400,
  568x355, and 512x320. Two shell rails remained live with `NRestarts=0` at
  every step. A manual 175-percent choice survived a complete session restart,
  then the review desktop returned to 100 percent. Two Firefox windows appeared
  as distinct versioned rail-state entries; exact-window activation and preview
  show/clear commands all returned `ok` while the service stayed active.
- Rocky Linux focus-border validation -> ten shared-token tests and all 39
  compositor tests pass; strict token and compositor Clippy pass. With two real
  Firefox windows, explicit activation moved the muted gold border between the
  exact keyboard-focused windows in Click mode. A temporary libinput tablet
  then moved over each exposed window in Pointer mode and the same border
  followed the pointer-owned keyboard focus while the other window returned to
  gray. The review desktop is restored to Click mode with the service active
  and `NRestarts=0`.
- Rocky Linux Gate 5 regression correction -> eleven token tests, ten shell
  tests, and all 39 compositor tests pass. A real Applications-card action
  opens GNOME Text Editor from the declared Rocky base dependency; Settings
  changes directly to Applications with one click; running-window hover crops
  and their compositor protocol are removed; a real uinput wheel sequence
  through libinput and Smithay moved Ptyxis scrollback from lines 96-120 to
  78-103; and live Dark/Light Settings captures retain identical 891x539 panel
  bounds with no backing rectangle or stale border. The deployed release is
  active with `NRestarts=0`.
- Rocky Linux scrolling retune -> all 39 compositor tests and ten shell tests
  pass with strict Clippy. On the same 120-line Ptyxis workload, eight injected
  wheel detents moved approximately 4 lines on Slow, 8 on Standard, and 14 on
  Fast; the former Standard moved approximately 18. Toggling Natural Scrolling
  reversed the same injected gesture immediately through libinput. Standard
  plus Natural survived a complete service restart, both shell processes
  received the persisted values, and the service remained active with
  `NRestarts=0`.
- Rocky Linux shared-panel validation -> ten shell tests and all 39 compositor
  tests pass with strict Clippy and optimized ARM64 builds. A deterministic
  absolute-pointer sequence opened Applications (`popup_surfaces=1`), dismissed
  it by clicking outside (`popup_surfaces=0`), and replaced Applications with
  Settings in one click (`popup_surfaces=1`). The Applications close control
  also returned the count to zero. The final release remains active with
  `NRestarts=0`, and Applications is open for project-owner review.
- Rocky Linux minimize/restore validation -> fourteen core tests, ten shell
  tests, twelve shared-token tests, and all 39 compositor tests pass; strict
  compositor and shell Clippy pass and optimized ARM64 builds are deployed.
  Clicking Ptyxis's real XDG minimize control changed its versioned rail state
  from `visible` to `minimized`, removed it from the Workspace scene, revealed
  the empty state, and visibly muted its retained rail icon. Clicking that icon
  restored the same 912x600 window at its original 200,136 position with
  keyboard focus. During a second three-second minimized interval, Workspace
  commits, Workspace frames, and output frames remained unchanged despite the
  live terminal workload. The service remained active with `NRestarts=0`.
- Rocky Linux empty-Workspace refinement -> ten shell tests and strict shell
  Clippy pass locally and in Rocky; the optimized ARM64 shell is deployed. A
  live framebuffer capture with the terminal minimized shows only the mineral
  Workspace background and rail: no heading, guidance, Applications, Files,
  or Search cards remain. The minimized rail item remains present and the
  service reports `NRestarts=0`.
- Rocky Linux animated-panel validation -> eleven shell tests and twelve token
  tests pass locally and on Rocky with strict Clippy. Applications, its Work
  category, and Settings retain the same measured 855x592 live footprint; no
  rail panel renders a close control. Panel map and coordinated dismissal use
  the shared 200-millisecond crossfade, rapid category changes discard stale
  delayed updates, and the deployed release remains active with `NRestarts=0`.
- Rocky Linux new-window validation -> seventeen core tests, all 39 compositor
  tests, and eleven shell tests pass; strict Clippy and optimized ARM64 builds
  pass. Stacked persisted across a complete session restart, then both
  Workspaces were restored to Efficient. With Workspace 1 configured for
  Pointer focus, launching GNOME Text Editor changed actual Smithay keyboard
  focus to the new `WindowId 3` even though the pointer was elsewhere; the
  first controlled pointer motion over Ptyxis transferred focus to `WindowId
  1`. The review session is back on Overview with two clients, Efficient on
  both Workspaces, and `NRestarts=0`.
- Rocky Linux square-window validation -> all 15 shared-token tests and all 53
  compositor tests pass on ARM64 with strict Clippy and an optimized build.
  The live dark/light GTK 3/4 theme files and GTK 4 user-priority stylesheet
  all carry `border-radius: 0` for client windows, decorations, and title bars;
  the restarted shared VM reached both Workspace shells with the system
  service active and `NRestarts=0`.
- Rocky Linux rail-tooltip validation -> all 54 compositor tests pass on ARM64
  with strict Clippy and an optimized build. Regression coverage proves a
  rail-owned tooltip cannot qualify as a workflow panel while the fixed
  855x592 workflow popup still does. The deployed shared VM reached both
  Workspace shells with the system service active and `NRestarts=0`.
- Rocky Linux rail-adjacent panel validation -> all 15 token tests, 14 shell
  tests, and 54 compositor tests pass on ARM64 with strict Clippy and optimized
  builds. Deterministic geometry places the 855x592 panel at x=72 and y=8 on
  a 1280x800 output, using equal eight-pixel rail and top insets. The deployed
  shared VM reached both Workspace shells with the system service active and
  `NRestarts=0`.
- Rocky Linux workflow-panel transition validation -> all 14 shell tests pass
  on ARM64 with strict Clippy and an optimized build. The deployed shared VM
  reached both Workspace shells with the system service active and
  `NRestarts=0`.
- Rocky Linux backdrop-handoff validation -> all 55 compositor tests pass on
  ARM64 with strict Clippy and an optimized build. The deployed shared VM
  reached both Workspace shells with the system service active and
  `NRestarts=0`.
- Rocky Linux dynamic-Workspace validation -> all 17 core, 6 platform, 15
  token, 15 shell, and 58 compositor tests pass on ARM64. Strict Clippy passes
  for shell and compositor, both optimized binaries build, and the deployed
  shared VM reaches its persisted Workspace shells and representative clients
  with `outpost-session.service` active and `NRestarts=0`. Deterministic tests
  cover five-Workspace Overview geometry, footer action ownership, system
  Settings hit ownership, arbitrary positive shell Workspace numbers, and
  three-Workspace preference round trips.

## Decisions and limitations
- Permission creation never grants authority. Gate 5 exposes explicit
  allow-once and deny decisions, marks backend unavailability terminal and
  fail-closed, and requires retry to create a fresh request. Persistent grants,
  managed policy, and enforcement inside isolated Workspace process trees are
  Gate 6 work.
- Extensions remain disabled on discovery and execute only out of process in
  constrained transient user units. A crash cannot collapse the compositor,
  shell, or unrelated applications; recovery starts a fresh process after the
  failed unit is reset.
- The project owner accepted the design checkpoint. No additional static
  mockups are required; remaining states are reviewed in the runnable desktop.
- Replaceable shell experiences and theme modules remain deferred and are not
  part of Gate 5.
- Overview has no rail. It uses sparse transparent bottom commands, and each
  correctly proportioned complete live Workspace view has a shell-owned close
  control.
- The latest project-owner direction supersedes the neutral idle edge: every
  Workspace keeps a thin subdued yellow perimeter. Hover promotes that edge to
  bright yellow and adds a broad gold back-glow with opacity increasing
  smoothly toward the pane plus the larger circular close control. The close
  control remains integrated into the pane's tight top inset rather than
  detached from it.
- The Overview wallpaper keeps the accepted dark teal, emerald, cyan, and warm
  gold composition. Its fold transitions are intentionally soft and its center
  detail remains sparse and low contrast so live Workspace views stay primary.
- Closing an empty Workspace is immediate. Closing a Workspace with running
  applications requires explicit confirmation and sends those applications a
  Wayland close request. The final remaining Workspace cannot be deleted.
- A Workspace uses a narrow rail with Overview, Applications, Files, Search,
  and Settings at the top and Audio, Wi-Fi, Battery, and Date/Time at the
  bottom. The future agent control is omitted for now; Workspace-number and
  decorative status-dot controls are omitted. The authoritative width is 64
  pixels, while controls retain a 44-pixel target. Rail glyphs are embedded
  symbolic SVG resources so they remain sharp and palette-aware; Date/Time is
  a compact bordered card rather than unframed rail text.
- Each Workspace framebuffer owns its mineral wallpaper. Workspace variants use
  the same accepted source with a subtle crop difference; shell empty-state
  content remains transparent so it cannot replace or obscure that scene
  background. Floating is the default for new Workspaces and absent or invalid
  preferences, while Tiled remains an explicit persisted choice.
- Shell workflows use rail-adjacent, top-aligned dismissible modal panels with
  no rail pointer. Every panel begins eight pixels after the 64-pixel rail and
  eight pixels below the Workspace top, uses one fixed 855x592 live footprint
  and one 200-millisecond crossfade contract, and has no redundant close
  control. The compositor repositions only the rail-launched parent panel,
  softly blurs and darkens only the authoritative Workspace work area behind
  it with a neutral translucent-black layer; the persistent rail remains clear
  and unchanged. Nested dropdowns remain anchored to their fields. One rail
  click can still replace another panel, while an outside click dismisses the
  layer through the existing scene hit test. Panel opening, same-button
  dismissal, and peer replacement use the same quick 200-millisecond crossfade
  as Settings page transitions. Rail-to-rail replacement keeps the backdrop
  continuously active so the Workspace does not flash between panels. Blocking
  confirmation and
  permission semantics remain reserved for decisions that require them.
- The empty Workspace does not duplicate rail workflows. It remains visually
  empty apart from its background and rail, and Applications, Files, and Search
  are invoked only from their persistent rail controls.
- Supported Outpost-launched GTK 3/4 applications inherit the generated
  mineral dark theme and client-side window chrome from the shared token crate.
  They also receive the standard desktop appearance setting; representative
  applications with a separate supported preference, such as Ptyxis, receive
  the corresponding dark interface value. Web pages and unsupported
  third-party toolkit internals are not restyled. No terminal escape override
  or GTK, libadwaita, or application dependency patch is used.
- Application appearance is a session-wide user preference published through
  the standard desktop color-scheme setting and supported application-specific
  preferences. Layout and focus remain per-Workspace preferences. Every choice
  persists in the local Outpost user configuration; root and managed override
  precedence remains Gate 6 scope.
- Workspace count and active state persist alongside each Workspace's layout,
  focus, and placement. Overview may create any number representable by the
  runtime; closing retains an inactive record for safe reactivation. Gate 5
  launches one shell process per record, while forked per-Workspace process
  ownership, container-like isolation, and Ginux-backed capabilities remain
  explicitly deferred to Gate 6.
- Scrolling speed is a session-wide local preference with Slow, Standard, and
  Fast choices at 20%, 35%, and 60% of the normalized device rate. Standard is
  intentionally below the former raw device rate, and Natural Scrolling is a
  separate session-wide preference that defaults to enabled.
  Wheel detents provide a continuous-value fallback rather than a second
  client-facing event stream, so configuration cannot introduce an initial
  accumulation delay followed by a burst.
- A single cross-application decoration strategy remains an explicit product
  decision: either Outpost owns server-side title bars and controls for every
  application, or Outpost supplies a purpose-built native terminal while
  third-party applications use the shared supported GTK theme. No upstream
  application or toolkit will be patched for either approach.
- Supported GTK windows use square outer client surfaces, decorations, and
  title bars in floating, tiled, snapped, and maximized states. This matches
  the compositor-owned square border and avoids revealing the Workspace at a
  rounded client corner. Controls, menus, popovers, and shell panels keep their
  intentional rounded mineral geometry.
- Desktop zoom follows Mutter's logical-output model: client surfaces receive
  fractional preferred scale and viewport support while Outpost keeps one
  physical scanout framebuffer. Resolution-signature changes are detected at
  session startup and trigger recalculation plus notice; live DRM hotplug and
  multi-output topology changes remain part of the recorded Gate 8 display
  scope.
- Rail window discovery is event-driven through an atomically replaced,
  versioned per-Workspace state file. Each item represents one WindowId, not an
  application group. Its visible/minimized state is explicit; minimized items
  remain addressable but use a muted presentation. Hover previews are omitted
  because the authoritative
  framebuffer is a final composited scene and cannot provide an unoccluded
  individual-window image; creating one would violate the single-preview path
  and add avoidable rendering cost.
- Client focus indication is a one-pixel muted mineral-gold compositor border,
  not a glow or the bright Overview accent. It is derived from Smithay's actual
  keyboard focus, so Click and Pointer policies cannot disagree with the window
  that receives typing; shell overlays leave client borders gray while they own
  keyboard focus.
- New-window placement is per Workspace. Efficient is the default and scores
  bounded edge-aligned candidates by total overlap, largest individual overlap,
  then distance from the requested centered geometry. Stacked uses a bounded
  36-pixel cascade. Minimized windows do not reserve placement space. Mapping
  always raises and focuses the new window; Pointer focus resumes only on the
  next real pointer motion over another client.
- The accepted visual architecture is
  [`../../../design/architecture/overview.png`](../../../design/architecture/overview.png),
  [`../../../design/architecture/applications.png`](../../../design/architecture/applications.png),
  [`../../../design/architecture/files.png`](../../../design/architecture/files.png),
  [`../../../design/architecture/search.png`](../../../design/architecture/search.png),
  [`../../../design/architecture/settings.png`](../../../design/architecture/settings.png),
  and
  [`../../../design/architecture/notifications.png`](../../../design/architecture/notifications.png).
  The generated permission and recovery references are retained as supporting
  implementation inputs at
  [`mockups/permission-candidate.png`](mockups/permission-candidate.png) and
  [`mockups/recovery-candidate.png`](mockups/recovery-candidate.png). No more
  static mockups are required; final behavior is evaluated in the runnable
  implementation.

## Delivery strategy
- Working branch: `hdae/5-workflows-application-platform`
- Intended base: `main`
- Pull request: https://github.com/gmkurtzer/outpost/pull/4, accepted by the
  project owner and merged into `main` as `868f75f` on 2026-12-10
- Planned commits: design/contract, shared components, workflows, platform, evidence
- Actual commits: `01d75ab`, `16fa124`, `1e5c29e`, `7db11b7`, `20aaec8`,
  `46a22f1`, `ce9ad2c`, `f9ccc48`, `a26af73`, `a3ffd51`, `150c1e2`,
  `0825689`, `7bf2f1d`, `e5ea322`, `a7835a7`, `1958a90`, `c6d8e42`,
  `f5f2b88`, `48fbf61`, `c093ee6`, `0e01433`, `6715115`, `bb52405`,
  `f6834dd`, `baf33e0`, `24f1088`, `b813af7`, `f97ed50`, `918a986`,
  `a87c058`, `9e1344c`, `eb51a25`, `21243b3`, `27129de`, `40153c7`,
  `c2f0759`, `e2cf86b`, `c91562f`, `ecd8331`, `3de648e`, `6813674`,
  `5fa72d9`, `5c834b3`, `a5a114b`, `a9aa8ba`, `b7f041d`, `c715697`,
  `7f4b13c`, `db73b6f`, `a125497`, `53b254e`, `7e6f37f`, `704343c`,
  `00d58e4`, `740c194`, `380027d`, `1d9cfd7`, `e9bd99e`, `e8c605f`,
  `ed484a4`, `0b7a289`, `8af1504`, followed by the accepted refinement commits
  through `3284728`, the ratio correction `0a470aa`, and the placement
  refinement `b8f55ee`, followed by the empty-startup refinements through
  `bae90e4`

## Review policy and outcome
Human checkpoint at design and final implementation. Neither checkpoint is
delegated. Gate 5 technically passed its complete automated and live Rocky
matrix on 2026-12-09. The project owner accepted the final runnable checkpoint
and explicitly requested closure and pull-request delivery on 2026-12-10, then
reported a three-Workspace Overview aspect-ratio regression before merge and
explicitly requested correction on the same pull request. The correction was
deployed and reviewed. The project owner accepted the corrected runnable
checkpoint on 2026-12-10 and merged pull request #4 into `main` as `868f75f`.
Gate 5 is closed.

The fresh-session default now contains exactly one active, empty Workspace.
The Overview `New Workspace` action and arbitrary positive persisted Workspace
counts remain supported, so this changes only the clean starting point rather
than the dynamic Workspace contract. All 62 compositor tests pass on Rocky
Linux with strict Clippy and an optimized AArch64 build. The shared review VM
persists `workspace-count=1`, runs `outpost-session.service` with
`NRestarts=0`, and has no Firefox or Ptyxis demo process.
