# Core Outpost runtime

## Source
Consolidates legacy Gates 9 through 9.47 where they concern compositor, shell,
Workspace rendering, input, windows, Overview, and runtime correctness.

## Goal
Implement the minimal production Outpost runtime whose rendering, input, window
management, Workspace lifecycle, and Overview are truthful, responsive, and
owned by one clean architecture.

## Approved scope
- Implement compositor, native shell, session startup, outputs, and recovery.
- Implement one authoritative scene/framebuffer per Workspace.
- Implement Work and Overview as differently scaled views of that framebuffer.
  While Overview is visible, every Workspace view remains live as applications
  change; screenshots, snapshot caches, reconstructions, and independently
  rendered preview cards are prohibited.
- Implement rail, empty state, wallpaper, popups, overlays, scrims, and modals
  in the real scene order.
- Implement configurable tiled/floating modes and pointer-focus behavior,
  deterministic full-work-area tiling, live tile swapping, floating geometry and
  raising, keyboard focus, grabs, and lifecycle. Tiled layouts leave no
  wallpaper visible whenever an application exists and satisfy the accepted
  one-, two-, three-, and higher-window subdivision rules.
- Implement damage scheduling, frame callbacks, animation pacing, and bounded
  inactive Workspace updates.
- Add deterministic and real-client regression/performance tests.

## Non-goals
- Settings, chooser, portal, extension, agent, policy, or update platform.
- Independent Overview composition or cached snapshots.
- Manual resize in tiled mode unless a later accepted design changes it.
- Multi-monitor before Gate 8 returns it.

## Completed work
- [x] Project owner approved Gate 4 scope, dedicated-branch delivery, evidence,
  and the human QEMU demonstration stopping point on 2026-12-08.
- [x] Verified accepted Gate 2 and Gate 3 pull requests merged to `main` and
  created the Gate 4 branch from merge commit `8bc9e2b`.
- [x] Defined the production dependency direction and implemented the
  dependency-free `outpost-core` owner for Workspace/window state, persistent
  tiling, floating stacks, focus, scene order, shared views, and scheduling.
- [x] Added deterministic tests for exact full-area tiling through 64 windows,
  sibling collapse, tile swap, focus/raise behavior, modal order and hit
  testing, final close, shared Work/Overview identity, damage coalescing, and
  true idle behavior.
- [x] Replaced the Gate 3 adapter-owned model with `outpost-core` as the only
  owner of Workspace layout, scene order, focus, hit testing, live framebuffer
  identity, and scheduling in the production Smithay compositor.
- [x] Added the native GTK 4 shell rail and empty state, typed shell controls,
  configurable tiled/floating and click/pointer focus modes, exact client
  configuration, popup placement and grabs, modal scrim composition, floating
  move/resize, live tiled swapping, and authoritative client lifecycle cleanup.
- [x] Passed the full Rocky QEMU build, real-client, changing Overview,
  final-close, recovery, five-minute active, and five-minute idle matrix.
- [x] Reproduced the project-owner's later 48.32% active-CPU failure, retained
  failed snapshots, switched the installed runtime to locked release builds,
  and implemented exact scene/output damage instead of full-output redraws.
- [x] Recorded the project-owner-approved QEMU performance rule: active CPU is
  primary and remains capped at 35% of one vCPU; at least 99.9% of active frames
  complete within 33,333 us and none exceeds 100,000 us, without forced redraws
  or increased CPU use.
- [x] Split the human review launcher from exhaustive verification:
  `make qemu-test` builds and opens the current live desktop, while
  `make qemu-verify` runs regression, performance, lifecycle, and recovery
  evidence.
- [x] Removed the Mac/QEMU function-key dependency from human review: the
  session explicitly starts in Overview, clicking a live Workspace card enters
  it, `Control+Shift+Space` returns to Overview, and Overview-scoped
  `Control+1` through `Control+9` then `Control+Q` through `Control+P` select
  Workspaces 1 through 19. The visible `OV`, `1`, and `2` rail controls remain
  direct alternatives for the current two-Workspace runtime.

## Remaining work
- [x] Presented the runnable Rocky QEMU demonstration for project-owner review.
- [x] Received explicit project-owner acceptance of visual,
  interaction, live Overview, popup/modal, tiled/floating, and empty-state
  behavior on 2026-12-08.
- [x] Passed a fresh full `make qemu-verify` under the approved QEMU criterion.

## Acceptance criteria
- Overview displays every complete Workspace live and exactly as Work displays it.
- Changing terminal and browser content in every Workspace remains visibly live
  in Overview without navigation, capture, or refresh steps.
- Window maps, unmaps, motion, video, terminal output, focus, raise, popups,
  modals, and final close update correctly without navigation-boundary capture.
- Every additional toplevel from an already assigned Wayland application client
  remains in that client's Workspace; detaching a browser tab cannot move its
  new window into another Workspace.
- Pointer clicking and keyboard typing remain reliable under idle, motion,
  animation, and multiple-Workspace load.
- A visible pointer cursor follows pointer motion in Overview and Workspaces;
  Overview always uses the Outpost arrow, while client cursor surfaces and
  cursor hiding are honored inside Workspaces.
- Tiled and floating geometry, focus, rail icons, and input targets are exact.
- Tiled layouts cover the full work area with no visible wallpaper whenever one
  or more applications are present.
- Modal surfaces dim but do not replace the real scene beneath them.
- QEMU active CPU remains at or below 35% of one vCPU as the primary
  performance constraint; at least 99.9% of active frames complete within
  33,333 us and no render exceeds 100,000 us. Redraw behavior may not meet
  those limits by forcing extra work or increasing CPU utilization. Existing
  memory, idle, input-latency, wakeup, and no-progressive-slowdown budgets hold.
- Clean restart and component failure recover without corrupting Workspace state.
- No prohibited duplicate render/input/preview path exists.

## Verification plan
- Unit/property tests -> model, layout, transforms, stack, and state transitions.
- Scene/input golden tests -> rendered order equals hit-test/focus order.
- `make qemu-test` -> build the current production desktop and leave its direct
  Rocky QEMU session open for project-owner visual and interaction review,
  without replaying prior gate suites or the long automated matrix.
- `make qemu-verify` -> all regression journeys and the fixed Gate 4 automated
  matrix pass; active CPU is checked before the bounded frame-time allowance.
- Runnable QEMU demonstration -> project owner can change content concurrently
  in multiple Workspaces, observe every view live in Overview, switch focus and
  window modes, and approve or reject the behavior.
- Pixel parity tests -> Work and Overview differ only by accepted scale/filtering.
- Fixed performance and soak suite -> the approved QEMU CPU-primary rule plus
  existing memory, idle, input-latency, and wakeup thresholds pass.
- Human QEMU review -> visual and interaction conformance accepted.

## Evidence
- `./tests/check-runtime.sh` -> eight production core contract tests pass;
  strict Clippy and dependency-source audits pass.
- `./tests/check-foundation.sh`, `./tests/check-experience.sh`, and
  `./tests/check-architecture.sh` -> all accepted Gate 1-3 regressions pass
  after introducing the production core.
- Linux compositor suite -> five renderer, transform, floating move, and
  floating resize tests pass; strict Clippy passes for compositor and shell.
- Short Rocky smoke -> active workload, exact idle, shell controls, final
  close, and forced session recovery pass after every production integration
  milestone.
- Full default `make qemu-test` -> five active minutes pass at 16.03% of one
  vCPU, 64,548 KiB RSS with zero growth, 48.03 context switches/s, 59.54
  frames/s, 12,957 us maximum render time, and 2,867 us maximum
  input-to-present time. Five idle minutes pass at 0.02% CPU, zero RSS growth,
  0.99 context switches/s, and exact zero commit, Workspace-frame,
  output-frame, or callback changes.
- Controlled final close -> both native GTK Workspace empty states appear;
  forced session recovery replaces PID 7440 with PID 11552 and restores both
  changing clients and live Overview counters.
- Raw fixed-run evidence -> `evidence/PERFORMANCE.txt`.
- Performance regression investigation ->
  `evidence/PERFORMANCE-REGRESSION.txt`; the original 48.32% CPU failure was
  reproduced, exact damage reduced short-run CPU to 11.23%, but three full
  optimized runs produced 28.71%, 32.19%, and 37.84% CPU and repeatable
  cross-phase wall-clock render outliers above 33,333 us.
- `./tests/check-qemu-harness.sh` -> launcher/verification separation and the
  approved CPU-primary QEMU performance contract pass static enforcement.
- `make qemu-test` after the command split -> reused the prepared Rocky base,
  created a fresh ephemeral overlay, built only the current production
  compositor and shell, started the direct Outpost session, reached the exact
  two-live-Workspace readiness state, and remained open for project-owner
  review without running prior-gate suites or the automated soak matrix.
- The first modifier fallback passed synthetic QEMU injection but failed the
  project owner's physical Mac input review because Control-number and Shift-
  number combinations conflict with host behavior; it was replaced rather
  than treated as accepted evidence.
- The project owner's physical Mac screenshots invalidated the synthetic-input
  conclusion: the visible output remained on the boot splash, while
  `Control+Option+2` selected QEMU's `parallel0` console instead of Workspace
  2. Gate 4 remains open. The corrective implementation now uses two scanout
  buffers with vblank page-flip completion instead of modifying the displayed
  framebuffer, and uses host-safe letter shortcuts: `Control+Shift+O/J/K`.
- Fresh corrected QEMU evidence -> the service remains active while both live
  clients advance; a QEMU framebuffer capture shows two complete live
  Workspace renditions in Overview. Injected `Control+Shift+J/K/O` navigated
  Workspace 1, Workspace 2, then Overview. Project-owner motion/flicker and
  physical-keyboard confirmation remain pending.
- Project-owner restart review -> flicker remained during live updates.
  Twelve successive displayed-frame captures contained consistent Overview
  geometry and only expected application changes, while source inspection
  found the terminal workload deliberately issued `clear` before every 250 ms
  redraw. The workload now performs one startup clear and updates in place.
  Eight Rocky compositor tests pass, including a regression that rejects
  destructive per-frame clearing. The project owner confirmed the corrected
  live Overview no longer flickers.
- Project-owner pointer review -> motion and clicks worked but no mouse cursor
  was visible. Source inspection found the cursor-image callback empty and no
  cursor element in direct-output composition. The renderer now draws a
  default software cursor or the client's cursor surface above the same output,
  with bounded old/new cursor damage rather than full-output redraws. Ten Rocky
  compositor tests pass, the release service is active without journal errors,
  and human visual cursor confirmation remains pending.
- Project-owner cursor review -> the newly visible cursor left permanent trails
  over uncovered Overview background. Bounded cursor damage repainted the live
  Workspace elements but did not restore background pixels unless the whole
  output was dirty. The output renderer now clears every bounded damaged region
  to the canonical background before compositing its elements, preserving the
  small cursor-damage path. Ten Rocky compositor tests and strict Clippy pass;
  the corrected release is active for renewed human review.
- Project-owner Overview review -> Workspace cards were cropped despite the
  model carrying a complete-Workspace source transform. The Smithay render
  element received a reduced destination size but no explicit source, causing
  it to sample only an equally sized top-left source region. Rendering now
  supplies the complete 1280x800 Workspace source and the smaller 16:10 card as
  distinct rectangles. Eleven Rocky compositor tests and strict Clippy pass,
  including a full-source regression; renewed human visual review is pending.
- Project-owner physical-keyboard review -> `Control+Shift+O/J/K` did not
  navigate. The input filter compared evdev codes against XKB codes offset by
  eight, while synthetic tests supplied those incorrect XKB numbers and hid
  the defect. Navigation now uses layout-aware raw Latin XKB symbols; eleven
  Rocky compositor tests and strict Clippy pass, and physical Mac/QEMU
  confirmation remains pending.
- Project-owner follow-up -> the corrected symbol path works, but the requested
  final bindings are now `Control+Shift+Space` for Overview and Overview-only
  `Control+1` through `Control+9` then `Control+Q` through `Control+P` for
  Workspaces 1 through 19. The current two-Workspace runtime bounds unavailable
  targets. Rocky QEMU injection reached Overview and Workspace 2 through the
  replacement bindings; exact physical-keyboard confirmation remains pending.
- Project-owner tiled/floating clarification -> floating move/resize works.
  Tiled clients nevertheless appeared floating because the renderer aligned
  the outer Wayland surface, including client decoration offsets, to the core
  tile instead of aligning the client's declared XDG window geometry. Render
  and pointer origins now compensate for that offset. A fresh QEMU framebuffer
  capture shows the tiled Ptyxis window filling the complete 1208x800 work area
  beside the 72-pixel rail. The visible rail behavior control now opens a native
  popover and reports its current Tiled/Floating and Click/Pointer choices.
  Twelve Rocky compositor tests, strict compositor/shell Clippy, both release
  builds, runtime and QEMU harness checks pass; human review remains pending.
- Project-owner behavior-control review -> pressing the `T/C` button crashed
  the compositor and systemd restarted the desktop. The journal recorded five
  failures at Smithay's popup-grab root assertion: Outpost passed the popup
  surface itself where the owning XDG top-level rail surface was required.
  The compositor now resolves the root with Smithay's released
  `find_popup_root_surface` API; no dependency is patched. Twelve Rocky
  compositor tests, strict Clippy, and a release build pass. Repeated real
  pointer activation in the running QEMU guest leaves the service active with
  `NRestarts=0`; project-owner confirmation that the popover remains visible
  and its choices work is pending.
- Project-owner follow-up -> the crash was gone, but Tiled/Floating still did
  not toggle. Direct shell IPC changed the authoritative layout correctly,
  isolating the defect to popup presentation and input. The popup was mapped
  at `0,259` with a committed `149x310` buffer, but Outpost supplied its
  bottom-to-top scene order to Smithay's front-to-back occlusion API, so the
  opaque tiled client suppressed the popup. Rendering now reverses the one
  authoritative scene order while hit testing continues to consume that same
  order from the top. The released Smithay popup-grab pattern also transfers
  focus to the active popup and validates the initiating grabs. Thirteen Rocky
  compositor tests and strict Clippy pass. A real pointer journey opened the
  visible popover, selected Floating and then Tiled, changed the rail label and
  client geometry, reported the matching authoritative layout each time, and
  retained `NRestarts=0`; project-owner confirmation remains pending.
- Project-owner floating-window review -> after a tiled-to-floating transition
  with the behavior popover open and several Workspace switches, Firefox's
  previously committed tiled-size buffer remained visible to the right of its
  authoritative floating rectangle. The renderer now crops every Wayland
  surface-tree element to its one authoritative scene geometry, so a client
  may finish its asynchronous resize without exposing transitional pixels or
  creating a second geometry path. Fourteen Rocky compositor tests and strict
  Clippy pass, including an oversized-buffer regression. The deployed release
  repeated the reported sequence with the popover still mapped, no pixels
  outside the floating window, and `NRestarts=0`; project-owner confirmation
  remains pending.
- Project-owner detached-tab review -> detaching Firefox's active tab created a
  new unparented XDG toplevel, and the bootstrap compositor assigned it to the
  least-populated Workspace instead of Firefox's existing Workspace. Outpost
  now retains a Workspace affinity for each application Wayland client until
  disconnect and applies it before any first-window bootstrap assignment.
  Fifteen Rocky compositor tests and strict Clippy pass. A controlled real
  Firefox tab drag produced three client windows; Overview showed Ptyxis alone
  in Workspace 1 and both Firefox windows tiled in Workspace 2 with
  `NRestarts=0`.
- Project-owner tiled-close review -> after closing one of two tiled Firefox
  windows, the authoritative layout collapsed correctly but the compositor did
  not send the surviving toplevel its new full-work-area configure. Every
  client-removal path now reconfigures each affected Workspace after all
  removals, covering normal XDG destruction, explicit client cleanup, and dead
  client pruning. The deterministic sibling-collapse contract, fifteen Rocky
  compositor tests, and strict Clippy pass. In the real QEMU journey, closing
  the left tiled Firefox window immediately expanded the survivor from half
  width to the complete 1208x800 work area beside the rail with `NRestarts=0`.
- Project-owner visual review -> GTK's explicit focus rule drew a changing
  yellow outline around the last-clicked rail control, and the fallback cursor
  combined overlapping triangle and stem masks into a lightning-like shape.
  Rail buttons now suppress border, outline, and shadow styling for every
  interaction state while preserving the selected fill, and the fallback is a
  single classic arrow glyph. Sixteen Rocky compositor tests, two token tests,
  strict compositor/shell Clippy, both release builds, runtime and QEMU harness
  checks pass. A real Workspace 2 -> OV pointer journey leaves the service
  active with `NRestarts=0`; the captured Overview shows the conventional arrow
  and no outline on the clicked OV control. Project-owner confirmation remains
  pending.
- Project-owner Overview cursor review -> moving over the live terminal card
  exposed the terminal's text cursor in Overview. Overview composition now
  always selects the Outpost arrow while full-size Workspace composition still
  honors client cursor surfaces and hiding. Seventeen Rocky compositor tests
  and strict Clippy pass; a real hover over the terminal card shows the arrow,
  with the service active and `NRestarts=0`.
- Overview thumbnail filtering assessment -> Smithay 0.7's released Pixman
  renderer already applies bilinear texture filtering by default. The visible
  softness/pixel structure is minification of a 1280x800 raster into a roughly
  half-size card, not an unfiltered nearest-neighbor path. Higher-quality area
  or mipmap filtering is not exposed by the released renderer API; adding a
  software intermediate or rendering clients at higher scale would increase
  CPU/memory and conflict with the CPU-primary rule unless separately approved
  and measured. No duplicate preview path or dependency patch was added.
- Project-owner decision -> retain the released renderer's bilinear Overview
  filtering for Gate 4. Higher-quality thumbnail minification is deferred unless
  later actual-hardware evidence justifies its CPU and memory cost.
- Fresh closure `make qemu-verify` -> all Gate 1-4 regressions, 18 compositor
  tests, strict Linux Clippy, release builds, real-client live Overview,
  accepted keyboard navigation, final close, and forced recovery pass. The
  five-minute active soak uses 9.05% of one vCPU, 53,372 KiB RSS with zero
  growth, 93.26 context switches/s, and 26.97 frames/s; zero frames exceed
  33,333 us, maximum render time is 8,726 us, and maximum input-to-present is
  13,256 us. The five-minute idle soak uses 0.01% CPU, zero RSS growth, 1.00
  context switch/s, and exact zero commit, Workspace-frame, output-frame, or
  callback changes. Raw retained evidence is in `evidence/PERFORMANCE.txt`.
- The project owner stated that everything looked really good for Gate 4 and
  explicitly requested Gate 4 closure and a pull request on 2026-12-08.

## Decisions and limitations
- Only Gate 2 and Gate 3 accepted contracts may shape implementation.
- A defect requiring a parallel path fails this gate; it does not justify one.
- Prototype crates remain retained evidence; production adapters depend only on
  `outpost-core` and do not import a prototype model.
- Production Smithay, GTK, direct-session, real-client, performance, lifecycle,
  and recovery integration are implemented and verified. The project owner
  accepted the visual and interaction result on 2026-12-08.
- The final committed verification path separates the live Cocoa review window
  from headless automated timing while retaining the same Rocky guest,
  virtio-gpu DRM framebuffer, real clients, input injection, lifecycle, and
  recovery workload. This removes host-window scheduling stalls from automated
  render evidence without weakening the human visual checkpoint.
- On 2026-12-08 the project owner approved a QEMU-only bounded-outlier rule
  while explicitly prioritizing CPU overhead and utilization. This does not
  relax the 35% active CPU ceiling and does not authorize redraw work merely to
  improve frame timing. Actual-hardware performance remains Gate 8 work.
- `make qemu-test` is intentionally a fast human-review path. Exhaustive gate
  evidence is explicit through `make qemu-verify`, so routine visual review
  does not repeatedly execute accepted gate suites and ten-minute soaks.
- Gate 4 client affinity is a compositor placement invariant, not the security
  boundary promised by Workspace isolation. Per-Workspace process/container,
  namespace, cgroup, SELinux, resource, and sharing enforcement remains Gate 6
  work and must not be represented as implemented here.

## Delivery strategy
- Working branch: `hdae/4-core-desktop-runtime`
- Intended base: `main` at accepted Gate 3 merge commit `8bc9e2b`
- Pull request: https://github.com/gmkurtzer/outpost/pull/3, created with
  project-owner authorization on 2026-12-08; merge not authorized
- Planned commits: gate alignment and production boundaries; model/scene and
  deterministic tests; renderer and authoritative Workspace framebuffers;
  input/window management; native shell and session recovery; integration,
  performance, and evidence checkpoint
- Actual commits: `d523046` (authorization), `996e6d6` (runtime model),
  `56d970c` (Smithay runtime), `93bd0c4` (native GTK shell), `22886b9`
  (scene surface lifecycle), and `c797304` (native window interactions),
  followed by the accepted-keyboard verifier, CPU-first content coalescing,
  headless verification isolation, and evidence checkpoint commits

## Review policy and outcome
Gate 4 execution and a human QEMU demonstration checkpoint were approved by the
project owner on 2026-12-08. The project owner accepted the visual, input,
always-live Overview, popup/modal, tiled/floating, empty-state, and runtime
behavior and explicitly requested closure. The fresh full automated criterion
also passed. Gate 4 is accepted and closed. Pull request #3 records the accepted
branch for human review; it remains open and unmerged.
