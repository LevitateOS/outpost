# Secure playful screensavers

## Source
Project-owner request on 2026-12-21 following accepted and merged appearance
Gate 6.56.

## Goal
Give users original, enjoyable screensavers with configurable idle and lock
timing while preserving a compositor-owned security boundary and PAM-backed
current-user unlock through OLM.

## Approved scope

- Owner requires fixed label positions: no vertical or sideways avoidance.
  Hide overlapping rear labels until their fixed positions are clear. Resolve
  collisions by camera depth before destination/display priority; retain body
  silhouette occlusion. Remove displacement leader lines. Verify suppression,
  identical reappearance anchors and front-to-back ordering; deploy retained VM.


- Owner approved extending the tour to 12–14 minutes for earlier braking and
  near-full orbits. Implement a 13-minute loop: 20-second transfers (6.5-second
  turn, 13.5-second flight), 32-second visits with 56 seconds at Earth, and the
  existing 80-second overhead finale. Aim at the destination center throughout
  flight, with collinear arrival points and no final correction. Each stop makes
  a 330-degree centered sweep before preparing departure. Labels remain centered
  above their own objects; crowding can move them upward, never sideways.
  Verify coverage, braking, centered approaches, continuity/clearance and label
  anchors; deploy retained Rocky for owner visual review.


- Owner reports missing labels and abrupt approaches. Restore visible planet
  candidates within the existing three-name limit, prioritize the transfer
  destination (including unresolved destination moons), and try clear label
  positions around the body. Use body-scale logarithmic travel pacing to slow
  departure/arrival while retaining straight flight, turn-first motion and the
  ten-minute loop. Verify destination labels, occlusion and route continuity;
  deploy retained Rocky for owner review.


- Owner approved quieter labels: prioritize resolved nearby bodies, limit secondary
  names, reject overlapping labels and labels covering foreground silhouettes.
  Preserve whole-system overview labels. Transfers turn toward the destination
  before direct flight and ease into the next visit. Verify collision clearance,
  continuity, label geometry and Rocky rendering; deploy for owner review.


- Owner replaces the reverse planet visits with a whole-system finale: leave
  Neptune, rise perpendicular to the ecliptic, pull back to frame all planets,
  hold a labeled overview for 15 seconds, then withdraw and return directly to
  the opening Sun approach. Keep the ten-minute loop and outbound route.
  The overhead finale explicitly supersedes level-flight restrictions there.
  Verify joins/roll, clearance, complete planet visibility and no return visits;
  export frames/profile and deploy retained Rocky for owner visual review.

- Owner clarified moon visibility: omit labels for unresolved distant moons
  (e.g. Jupiter's moons from Earth). Require at least 3px apparent diameter
  plus viewport visibility and no occlusion; planet labels retain no size cutoff.

- Owner supersedes contextual label suppression: label every visible planet
  and moon, omit only off-screen/occluded bodies. Raise minimum label size to
  14px with brighter text, keep clustered labels within view and connect
  displaced names to bodies. Keep primary subject caption when visible.
  Replace direction-dependent sky exposure with constant 7.5 (midpoint of the
  prior range), preserving the 55% Milky Way multiplier. Verify label visibility,
  placement, rendered brightness and regression suite; deploy for owner review.

- Owner requests clearer planet surfaces, proportionate/contextual labels,
  moon labels only near their parent, and smoother paired-body travel. Add
  area-filtered texture levels with continuous blending to remove minification
  shimmer; suppress opening label clusters and unresolved planet labels, scale
  label fonts by apparent size, retain local moon labels. Make Earth daylight,
  Moon and Sun viewpoints one continuous sweep without a midpoint stop. Verify
  anti-aliasing, label context, continuity, clearance and CPU cost; deploy for
  owner visual review. Keep 25% spacing, dimmer Milky Way and existing lock path.

- Owner requests further compression and a dimmer Milky Way. Set heliocentric
  spacing to 25% (from 60%), making the Sun about 2.4x wider than the last
  revision from each planet. Keep radii, local moon spacing, dated directions,
  level flight and persistent labels. Reduce only galactic backdrop brightness
  to 55% of the last revision, preserving point-star brightness. Verify full
  route clearance/continuity, apparent size and rendering, then deploy retained
  Rocky VM for visual review. No gate closure or publication authorized.

- Owner approved modest cinematic distance compression after checking physical
  perspective, persistent labels (superseding fading), and much more visible
  Milky Way/stars, especially away from the Sun. Current epoch physical Sun
  diameters: Mercury 1.142 degrees, Earth 0.542 degrees. Use 60% heliocentric
  spacing with unchanged body sizes/local moon distances and dated directions;
  expose the galactic texture 5x toward Sun, 10x away with highlight rolloff,
  and brighten point stars. Verify scale/route/labels/exposure and CPU cost,
  then deploy for owner review. Planned commits: readability; deployment.

- Owner requested level Solar Journey flight, bottom primary-body captions that
  fade in/out, removal of the corner map, and a visible Milky Way behind all
  bodies. Remove artificial camera altitude, preserve dated orbital positions
  and physical scale, repeat captions during longer visits, expose the existing
  galactic texture, and retain only secondary visible-body labels. Verify plane,
  joins, clearance, captions, rendering and CPU cost; deploy to retained Rocky
  for visual review. Planned commits: scene revision; deployment evidence.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after context
  shift required. Implementation and regressions complete; owner review remains.

- Owner approved current-date JPL approximate planetary positions frozen per
  tour, restored physical distances/apparent sizes, a ten-minute tour giving
  Earth/Moon about two minutes, gentler continuous flight, small fading labels
  on visible planets, restrained point stars, and an upper-right orbital map
  showing camera position/direction with map-only compressed scale. This
  supersedes the cinematic spacing revision. Keep native renderer and security
  behavior. Verify ephemerides against independent published reference vectors,
  angular solar size, camera joins/clearance across dates, visible-label masking,
  map projection, timing and exported frames; deploy for owner visual review.
  Planned commits: ephemeris/navigation/camera revision; deployment evidence.


- Owner accepted rendering smoothness and approved a shorter, dramatic ten-minute
  cinematic tour with compressed orbital gaps, proportional body sizes, paired
  planet/moon/Sun compositions, and small bottom captions fading in/out.
  This supersedes the earlier physical-distance/30-minute requirement. Keep the
  native photographic renderer and existing lock/settings behavior. Verify route
  continuity/clearance, paired visibility, caption timing and frame cost, export
  frames, then deploy to retained Rocky for owner visual review. Planned commits:
  camera/composition/caption revision; deployment evidence. Gate remains open.


- Owner supplied four Earth realism references during implementation: detailed
  clouds, oceans/terrain, atmospheric limb, city-lit night side and low orbital
  perspective. They are visual targets, not assets to redistribute. Revise the
  photographic material and camera quality against these references; do not
  equate texture provenance alone with visual acceptance.

- Owner approved a 30-minute Solar Journey: 0–2 minutes approach the central
  Sun from a starfield and inspect it; 2–26 minutes visit Mercury through
  Neptune in order with Earth/Moon, Jupiter moon, and Saturn ring exploration;
  26–30 minutes return past the planets, pass the Sun, retreat and loop.
  Use continuous original spaceship camera choreography, photographic surfaces,
  many varied stars/Milky Way, correct relative sizes/distances, and compressed
  travel time. Saturn includes a close pass adjacent to its rings. The Sun may
  leave the frame during close exploration to show illuminated surfaces.
  Preserve all other scenes, preferences, policy and native rendering paths.
  Planned commits: expedition camera/materials and regressions; verified Rocky
  deployment checkpoint. Test all joins, complete route clearance, physical
  scale and 1800-second repeat; inspect exported key shots and profile CPU cost.
  Human visual/live-motion review remains required before gate closure.

- Owner requests photographic planets from a flying spacecraft perspective,
  near moon/ring passes, and super-smooth motion. Improve surface presentation,
  continuous camera travel and frame cost; include licensed spacecraft moon
  mosaics with credits. Verify every visit and transition before Rocky review.

- Owner requested no Gravity Field trails and substantially more dots. Remove
  trail storage/rendering and increase tracers within the measured CPU budget.
  Replace Solar Journey's independent flybys with one Sun-centered system,
  NASA-based radius/orbit ratios, higher-resolution photographic maps, Earth
  cloud/night layers, Milky Way backdrop and stars. Camera alternates slow close
  inspections with fast transfers and whole-system views. Preserve policy,
  reduced motion, same render/preview path and explicit scientific limitations.

- Owner accepted fine Tide mist and authorized both replacements directly,
  without mockups: Solar Journey replaces Orbit Garden with textured planets,
  moons, stars, rings and continuous travel; Gravity Field replaces Ember Field
  with mutually attracting massive bodies, tracer particles and moving viewpoint.
  Preserve persisted identifiers, root policy, reduced motion and shared native
  preview/render paths. Use licensed NASA-derived textures with credits, bounded
  CPU work and deterministic physics/render checks. Deploy both to Rocky in this
  pass, then stop for owner review. Planned commits: licensed scene assets and
  native render/physics implementation; verification and deployment checkpoint.

- Owner rejected Tide fog as too thick and poorly meeting the road. Reduce
  bank opacity to fine translucent mist and trace the near road with a narrow
  feather, replacing the coarse diagonal boundary and wide empty margin.

- Owner requested Tide fog across more water up to the road. Expand its
  textured banks to the near shoreline, feather along the road, and keep
  the foreground beyond it clear. Verify coverage and deploy for review.

- Owner requested irregular rolling fog for Tide and visible Relay ship-light
  changes. Reuse the cloud texture over the far shore, protect foreground
  terraces, and target prominent existing Relay lamps with stronger independent
  flicker and shorter on/off cycles. Verify render behavior and deploy to Rocky.

- Owner rejected the denser fog bands as too consistent. Replace the band
  construction with domain-warped turbulent patches, large gaps, uneven opacity,
  and density-dependent shading. Keep the mountain/ridge masks and slow cycle.

- Owner found Aurora fog too thin. Increase brightness and density, shape it
  into irregular curling wisps, and raise the banks into the lower mountain
  valleys. Trace the upper fog boundary beneath mountain peaks; preserve the
  clearing/return cycle and feathered near-ridge boundary.

- Owner requested thick rolling valley fog in Aurora. Two cached textured
  banks drift independently behind the near ridge, fade in over 40 seconds,
  linger for 25, clear over 30, remain absent for 15, and repeat. Lower distant
  slopes can be submerged; peaks and sky remain clear. Reduced-motion stays still.

- Owner requested ship-light activity in Relay. Eight selected groups of
  existing amber window/deck/mast pixels now flicker or independently dim off
  for a few seconds on staggered cycles. No new lights or changes to other
  scenes; reduced-motion remains static.

- Owner requested more visible starfield dynamics. Stars now cycle deeply in
  brightness at independent roughly 2-4.5 second periods, with small shimmering
  variation and occasional soft flares. Core radius responds to brightness.
  Positions, foreground occlusion, density, and reduced-motion stills are retained.

- Owner requested more stars and stronger pulsation plus a recognizable Relay
  nebula. Increase candidate stars to 1,300 for landscapes/Grid and 2,000 for
  Relay, preserving foreground masking and varied brightness. Replace circular
  cloud/light sprites with cached multiscale gas filaments and dark dust lanes;
  illumination travels through the nebula texture itself.

- Owner approved replacing rectangular sky regions with traced foreground
  occlusion, fewer stars with a steep brightness distribution, mostly steady
  light and independently subtle twinkle, atmosphere attenuation, and diffuse
  distant galaxies. A shared cached mask covers terrain, planets, and Relay
  structures for all celestial effects; source illumination attenuates stars
  in haze and aurora. This supersedes the dense uniform star-field revision.

- Owner rejected the sparse star field. Increase each scene from 145 to 1,200
  stars, with varied larger points, brighter visibility, and stronger independent
  twinkling. Preserve the established sky masks and foreground exclusion.

- Owner requested starry skies, twinkling stars, distant slowly rotating
  galaxies, and a Relay nebula with drifting internal lights. Implemented via
  the existing Cairo scene path in conservative sky-only regions, with faded
  star-field edges and roughly twenty-minute galaxy rotations. Reduced-motion
  presentation retains the approved still artwork.

- Owner requested natural dynamics in existing image lights. Grid beacon glows
  and road lights, plus Tide/Aurora/Relay masked illumination, now combine slow
  brightness drift with smaller irregular flicker and spatially varied phases.
  No new lamps are added; reduced-motion stills remain unchanged.
- Latest owner refinement: make local motion clearly visible in Tide, Aurora,
  and Relay; restore at most one moving dot per Grid ring, aligned to the sky
  arcs and never crossing foreground terrain.
- Owner approved all three additional scenes: Outpost Tide, Outpost Aurora,
  and Outpost Relay. Integrate their approved artwork into the existing native
  scene/preview path with CPU-backed local motion, reduced-motion stills,
  persisted selection, and restrict-only administrator policy. Keep all six
  scenes available, with Outpost Grid first and default. Remove the three
  diamond markers from Grid without changing its established presentation.
- Default to Outpost after five minutes idle, requiring authentication on wake
  after thirty seconds of screensaver activity; retain other selectable scenes
  and existing saved user preferences.
- Add three original built-in compositor-owned scenes: an atmospheric particle
  field, geometric orbital motion, and a playful drifting Outpost four-square
  mark.
- Revise the drifting-mark scene into **Outpost**, a calm modern abstract survey
  field using the owner's approved artwork with a slow CPU-rendered pan and
  zoom. Preserve `outpost-drift` as a
  saved preference and machine-policy compatibility alias without retaining the
  old visual treatment.
- Add a reduced-motion-safe static or gently changing presentation for every
  scene without a second rendering path.
- Let users select a screensaver, choose an idle-start delay, and choose when
  locking begins after the screensaver: immediately, 5 seconds, 30 seconds,
  5 minutes, or never.
- Keep manual Lock immediate and PAM-backed through the existing OLM unlock
  socket and current-user-only greeter flow.
- Add root-owned restrict-only policy for allowed screensavers, mandatory
  locking, maximum idle-start delay, and maximum post-screensaver lock delay.
  Administrator limits override user choices without destroying them.
- Render through the authoritative compositor output after the normal scene and
  intercept input before ordinary Workspace hit testing. The first permitted
  wake input dismisses an unlocked screensaver or reveals the lock surface; it
  is never delivered to an application.
- Stop animation when inactive, use bounded frame pacing while active, and
  preserve the existing idle zero-work contract before the configured delay.
- Persist user choices atomically and expose effective administrator restrictions
  truthfully in Overview-owned native Settings. Screen lock is session-wide and
  must not appear as an individual Workspace setting.
- Present screensavers through a visual tile chooser with explicit selection
  and a full-screen, input-dismissed preview. Timing choices use styled,
  directional controls rather than implicit row cycling.
- Recover fail-closed from screensaver or lock-surface failure, session restart,
  and suspend/resume time discontinuities without revealing a protected session.
- Add deterministic state-machine, persistence, policy, input, rendering,
  reduced-motion, PAM/OLM, recovery, performance, and Rocky QEMU evidence.

## Non-goals
- Downloadable or executable third-party screensavers, plugins, scripts, video,
  remote content, or arbitrary shader packages.
- Power, suspend, lid, display-blanking, or DPMS policy; those remain separate
  system power work.
- User switching from the lock screen.
- Fingerprint, disk-unlock integration, or new authentication methods.
- Multi-output choreography before the Gate 8 display model.

## Completed work
- [x] Add approved Tide, Aurora, and Relay artwork and local animation, retain
  all existing choices, and lay out six tiles with shared hit-test geometry.
- [x] Remove Grid's diamond markers and orbital dots; obscure sky arcs behind
  foreground terrain and remove runtime orbital-light overlays.
- [x] Confirm the Gate 6.57 outcome, timing choices, OLM unlock boundary, and
  final human checkpoint.
- [x] Create a dedicated branch from current merged `main`.
- [x] Define deterministic idle/screensaver/lock and policy-precedence models.
- [x] Add persisted user preferences and native Settings controls.
- [x] Add root-owned restrict-only screensaver and timing policy.
- [x] Implement the three authoritative compositor-owned screensaver scenes.
- [x] Integrate wake interception, immediate manual lock, delayed lock, reduced
  motion, and fail-closed recovery with the existing OLM lock flow.
- [x] Pass host and Rocky functional, policy, recovery, performance, and visual
  verification.
- [x] Move Screen Lock configuration from the Workspace rail to Overview-owned
  System Settings and repeat deterministic and Rocky visual verification.
- [x] Replace implicit Screen Lock row cycling with a styled timing layout,
  thumbnail chooser, and safe full-screen preview.
- [x] Replace the rejected Outpost diorama with a continuously moving,
  CPU-rendered abstract survey field through the authoritative compositor path.

## Remaining work
- [x] Project owner accepted the retained-VM result and requested PR submission.

## Acceptance criteria
- Each built-in screensaver is original, selectable, deterministic under an
  injected clock/seed, visually distinct, and rendered only by the compositor.
- Outpost preserves the approved scene's terrain, lighting, texture, and
  atmosphere while slow pan and zoom move the composition across the output.
- Screensaver start and delayed lock follow the persisted effective policy
  exactly. Crossing the lock threshold keeps the screensaver visible and marks
  the session as requiring authentication; the consumed wake input reveals the
  lock surface. `Never` may prevent automatic locking only when administrator
  policy permits it; manual Lock always locks immediately.
- The first wake input never reaches a Workspace application. An unlocked
  screensaver dismisses to the previous view; a locked session shows only the
  current-user OLM unlock surface and returns only after successful PAM.
- Root policy can restrict selection and tighten timing but cannot be weakened
  by user preferences. Removing policy restores the saved user choices.
- Overview System Settings is the sole user-facing home for session-wide Screen
  Lock controls; the Workspace rail retains only Workspace-local configuration.
- Screensaver selection is visual and explicit. Preview covers the complete
  output, ignores its launch-button release, and consumes the next user input
  before returning to Settings.
- Reduced motion disables rapid travel and flashing while preserving a clear,
  attractive idle presentation.
- No screensaver work occurs before idle activation. Active animation is frame
  paced and bounded, and stopping it returns the compositor to damage-driven
  idle with no retained timer loop.
- Screensaver, lock client, OLM, compositor, and session failures never expose
  Workspace contents while the effective policy requires locking.
- Existing Overview, Workspace, input, appearance, OLM, administrator policy,
  architecture, and QEMU contracts remain green.

## Verification plan
- Pure state-machine tests -> injected activity and time produce exact inactive,
  screensaver, lock-pending, and locked transitions for every timing choice.
- Preference and policy tests -> atomic persistence, invalid-input fallback,
  restrict-only precedence, restoration after unlock, and truthful effective
  state pass.
- Render-model tests -> each scene emits bounded deterministic geometry and
  palette data; reduced motion satisfies its motion limits.
- Input tests -> the first key, pointer, button, touch, or wheel wake event is
  consumed and cannot activate, type into, or move a Workspace client.
- OLM tests -> immediate and idle locks use the existing same-user PAM path,
  respect failed-attempt policy, restart after lock-client failure, and never
  offer user switching.
- Performance tests -> inactive state schedules no screensaver frame; active
  pacing remains bounded; dismissal stops the animation deadline.
- Existing component suites, formatting, strict Clippy, architecture 6/6, and
  QEMU harness contract -> no regression.
- Rocky QEMU journey -> configure each scene and timing, wake before/after lock,
  deny bad credentials, unlock successfully, enforce/remove root policy,
  restart components, and retain visual evidence.
- Final retained visual journey -> project owner accepts or rejects all three
  scenes, reduced-motion treatment, Settings, wake, and unlock transitions.

## Evidence
- Dated physical-scale revision: 150 compositor tests passed. Independent JPL
  Horizons barycenter vectors for Earth/Mars/Jupiter at J2000 and 2026-12-22
  validate the offline elements within declared approximate accuracy. Tests
  cover date conversion/range, physical solar angular size (Mars smaller than
  Earth), 130-second Earth/Moon allocation, Earth/Moon/Sun framing, hidden-body
  label rejection, map direction, and continuous camera/clearance across three
  epochs. The transfer turn is spread over the whole flight; sampled angular
  changes stay below one radian/second without single-frame roll snaps.
  Strict release Clippy, production build, formatting/diff checks and
  architecture 6/6 passed. The 22-position guest timing probe passed: means
  4.796–14.774 ms, worst p95 14.955 ms, maximum 15.019 ms. These are render costs,
  not measured live presentation FPS. Inspected same-renderer Earth daylight,
  Earth/Sun and Mars/Sun frames with navigation overlays. Revision `c3e191f`
  deployed in retained Rocky VM; production and installed SHA-256 both
  `08a512fd6b9a7c775ea87211b66679f07b6fd40461d730ebf6372f9740cdac16`.
  All three source hashes match. OLM restarted active. Production frame exporter
  passed; guest frames `/tmp/outpost-dated-tour/`, local reviewed Earth frames
  `/private/tmp/outpost-cinematic/orbit-garden-115.png` and `orbit-garden-185.png`.
  Owner visual/live-motion acceptance remains pending; gate stays open.
  Planet positions use the frozen UTC day; moon phases remain illustrative,
  with physical radii and distances. Only the map compresses distance.
- Cinematic revision: 145 compositor tests passed, including comparison-view
  framing/separate silhouettes, caption fade timing, continuous route joins,
  full-route clearance and exact ten-minute repeat. Strict release Clippy,
  formatting/diff checks and architecture 6/6 passed. Production build passed.
  The 21-position guest timing probe passed: means 4.636–14.400 ms, worst p95
  18.267 ms and maximum 18.713 ms (Saturn/Enceladus view); not a live FPS claim.
  Same-renderer frames in `/private/tmp/outpost-cinematic/` inspected for
  Mercury/Sun, Earth/Moon and Europa/Jupiter composition and fading captions.
  Original physical-distance camera assertions were replaced only where the
  owner's approved cinematic spacing changes them; body size ratios, collision
  clearance and projection safety remain verified. Revision `b459580` installed
  in retained Rocky VM; release/installed SHA-256 both
  `f6b92e09748041e8561e212569bf124db8da3c1a00579e2789f7a686dec4a560`.
  Source hashes match, scene attribution updated, OLM restarted active.
  Owner review of pacing, compositions and captions remains pending.
- Foreground follow-up: after the owner acknowledged the request to foreground
  QEMU, reran `cargo test --release --manifest-path
  crates/outpost-compositor/Cargo.toml --locked flight_frame_cost_across_route
  -- --ignored --nocapture` in the retained guest. Passed in 12.01 seconds.
  Collected output for samples 60–1790 seconds: mean 4.369–13.076 ms,
  worst p95 13.629 ms, maximum 14.683 ms at 1280x800. The initial 0-second
  output was not retained in the collected tool chunk, so excluded from this
  range. The broad slowdown below was absent without code/runtime changes.
  This supports an execution-condition explanation but does not prove host
  background throttling. Live presentation FPS and owner visual acceptance
  remain unverified. No VM restart or host setting changes were made.
- Expedition revision `1e22077` is installed in the retained Rocky VM. The
  installed/release SHA-256 matches
  `dd029793853d10b229d39396d7ac50ad90593b9db3a3848ac86861c0fdd46053`.
  Source and all three updated Earth-map hashes also match the checkout.
  Attribution is installed; OLM restarted active. 143 tests, strict Clippy,
  formatting, architecture 6/6 and QEMU readiness passed. Production exports
  completed and corrected Earth/Enceladus/Saturn frames were inspected.
- Performance acceptance remains partial: the post-restart guest run averaged
  16.5–100.1 ms per frame across the route, so the slowdown was not eliminated
  by returning to idle login. An offline macOS harness importing the exact
  production `cosmic.rs` (same Cairo version, no alternate rendering code)
  measured 5.0, 14.6, 12.9, 13.9 and 10.5 ms at 0, 60, 400, 1090 and 1230 seconds.
  Earlier unchanged guest scenes slowed similarly. This establishes a VM/host
  execution difference but does not attribute it to App Nap or another cause.
  The UI inventory cannot target the command-line QEMU window. Asked the owner
  to foreground the existing VM for a controlled follow-up; no VM restart,
  host setting change, gate closure or push was performed.
- Final frames are in guest `/tmp/outpost-expedition-final/` and selected local
  files under `/private/tmp/outpost-expedition-review/`. Earth 430 seconds is
  the current realism review image. Owner visual and live-motion acceptance
  remains pending; do not claim a verified live frame rate.
- Thirty-minute expedition implementation: 143 compositor tests and strict
  Clippy passed. New tests cover ordered planetary visits, exact 1800-second
  camera/render repeat, continuous velocity/orientation at all joins, physical
  Earth/Moon scale, full-route collision clearance, Saturn ring clearance and
  world-space frustum culling. A near-side parent planet outside the view could
  previously project to an enormous dark billboard; the Enceladus shot now
  rejects it before division, with full-route regression coverage.
- Earth uses 4096-wide licensed photographic day/cloud/night maps; clouds and
  occluded city lights are composited once for bounded CPU cost. Thinner
  atmospheric scattering and a stronger terminator replace the earlier flat
  globe. Sharp world-space stars replace enlarged blurry stars in the backdrop;
  filtered Milky Way light remains. Saturn casts a shadow on its rings and the
  rings shade its cloud tops. The native renderer and persisted IDs are unchanged.
- Full-scene samples before the visibility fix averaged 4.6–17.5 ms at 1280x800;
  the Enceladus projection bug was the slowest shot. A later full-route run
  slowed across every shot to 34–129 ms under a concurrently active guest
  compositor. Guest had ample memory and no swap; host thermal status showed no
  warning. The timing difference is not yet attributed. Repeat after deployment
  with the guest idle at login; do not claim live 60 FPS from these measurements.
- Flight revision `76b1551` installed in retained Rocky VM; compositor release
  and installed SHA-256 match `cddb1783656bcfb18bac85457d1271aa9717d6d5cbe993c2ff4df1ccea85b06e`.
  Attribution installed; OLM restarted active. VM at login, owner visual and
  live-motion review pending. No push, merge or gate closure.
- Spaceship refinement: 12-stop route visits all eight planets plus Moon,
  Europa, Ganymede and Enceladus. Close views use lateral motion and perspective
  ray/sphere texture projection, Sun-facing shading and restrained ocean glint.
  Orbital time is slowed 100-fold from the previous revision; camera direction
  uses spherical interpolation and all stage joins have matching velocity.
  Small body render sizes follow projected diameter rather than coarse jumps.
- New NASA-hosted USGS/JPL/Caltech Voyager moon mosaics and the licensed Solar
  System Scope ring profile are credited. The partial Triton mosaic was rejected
  after visual inspection exposed its missing coverage; Ganymede replaces it.
  Saturn's many annular drawing calls cost about 46 ms per frame during this
  revision's first profile. One projected ring texture with sphere occlusion and
  planet shadow reduced that pass to about 9.5 ms before the final quality pass.
- New regressions cover camera velocity/angular continuity at every stage,
  collision clearance through the full route, texture-projection angular error,
  and ring silhouette/occlusion. Existing reduced-motion, persistence, policy,
  wake and gravity behavior remain unchanged. 140 tests passed; strict Clippy,
  architecture 6/6, formatting, diff checks and QEMU host readiness passed.
  Both ignored manual tests were explicitly run: full-route timing and actual
  production-renderer export. Route timing at 1280x800 across 16 windows of 60
  frames: means 3.2-14.1 ms; worst window p95 14.6 ms, maximum 14.8 ms. Full scene
  wrapper averaged 13.7 ms near Earth. These are CPU render costs, not delivered
  live FPS. Live smoothness and photographic appearance need owner review.
- Final ring projection matches the planet equator, uses a bounded image sized
  to visible area and a once-prefiltered radial profile to suppress shimmer.
  Camera positions use physical radii/distances and simplified orbital phases;
  scene-time acceleration and photographic mosaic coverage remain documented
  limitations. Final images retained in Rocky `/tmp/outpost-flight/`; every
  planet and moon stop was exported, and representative close compositions,
  parent planets, ring shadows and source imagery were visually inspected.
- Revision `83e2b13` deployed to retained Rocky VM. Installed compositor matches
  release SHA-256 `f9f0c429ee6bc94e75720bc440fd164d39f8a2aa4768cdf4a803f9a2db609177`;
  credits installed and OLM restarted active. VM at login; owner preview review
  is the next action. No push or gate closure.
- Latest refinement supersedes the earlier independent flybys and gravity trails:
  Gravity Field now renders 3,200 tracers with no history lines. Solar Journey
  uses physical planet radii and AU distances in one Sun-centered coordinate
  system, 2048-pixel photographic maps, Earth cloud/night layers, a mapped
  Milky Way and world-space stars. Camera spends 24 seconds near each planet,
  retreats for eight, transfers for six and approaches for eight; Mars/Neptune
  departures include whole-system views. Saturn is framed farther away to fit
  its rings; filled annular strips avoid seams. Distant inner labels are hidden
  to avoid overlap. Simplified circular coplanar orbits, arbitrary initial phases
  and accelerated time are explicitly documented, not represented as ephemeris.
- Latest checks: 137 compositor tests passed, one manual exporter ignored by
  default; strict Clippy passed. Scale ratios, camera continuity, camera staying
  outside bodies, real production planet silhouettes, physics and reduced-motion
  regressions passed. Architecture 6/6, host QEMU readiness, formatting and diff
  checks passed. Explicit production-renderer export passed; Earth, Saturn,
  whole-system framing and trail-free gravity were inspected. Evidence is in
  Rocky `/tmp/outpost-cosmic-system/` at 0/8/16/44/78/96/146/170 seconds.
  Warm 90-frame 1280x800 render means: Gravity 6.9 ms, Solar 17.3 ms. Solar is
  slightly above the 16.7 ms render target; live delivered FPS is unmeasured.
  No claim of sustained 60 FPS. Owner motion/visual acceptance remains pending.
- Solar Journey / Gravity Field: 136 compositor tests passed (one manual export
  ignored by default), strict Clippy and explicit production renderer export
  passed. New tests cover attractive softened gravity, mutual-force momentum
  conservation, stability/retained tracer population through 179 seconds,
  deterministic backwards seeking, all nine texture decodes, opaque planetary
  silhouettes, exact reduced-motion stills, and animated differences.
- Solar Journey includes all eight planets, NASA Blue Marble Earth, credited
  Solar System Scope CC BY 4.0 maps, original Saturn rings, and Moon-textured
  companions. Bilinear spherical texture sampling, sunlight shading, continuous
  overlapping flybys and far/near moon ordering run in the shared native path.
  Distances, sizes, order, rotation/travel times, gas-giant moon appearance and
  trajectories are illustrative, not ephemeris-accurate. Credits accompany the
  assets, appear in the chooser description, and install with the compositor.
- Gravity Field uses three mutually attracting massive bodies and 640 massless
  tracers, softened inverse-square acceleration and 120 Hz leapfrog integration.
  Interpolated rendering and 16-sample trails reveal the motion under a slowly
  rotating perspective. Tracers do not attract each other. The simulation fades
  and reseeds every three minutes to bound seeking cost and keep the display
  populated; it is not a scientific arbitrary-duration simulation.
- Actual rendered frames at 8/16/44/96/170 seconds retained in Rocky under
  `/tmp/outpost-cosmic-final/`. Earth/Moon, Saturn/rings, early gravity and late
  gravity frames were inspected. Warm means at 1280x800: Gravity 13.4 ms,
  Solar 5.3 ms. Live delivered FPS remains unmeasured; old Aurora still exceeds
  16.7 ms. Existing policy/default/selection aliases are preserved (`ember-field`
  and `orbit-garden`), and Outpost Grid remains default. Commit `72d63d0`
  deployed to Rocky with matching release/installed SHA-256, installed credits
  and active restarted OLM. Architecture 6/6, QEMU harness and formatting passed.
  VM is at login; owner visual review remains pending.
- Fine Tide mist revision: full compositor suite passed 132 tests; after a
  test-only Clippy syntax correction, targeted fog test and strict Clippy passed.
  Explicit export passed and `/private/tmp/outpost-tide-fine.png` was inspected.
  Bank opacity reduced from 0.85/0.70 to 0.16/0.12; a detailed near-road trace
  with 10-pixel feather replaces the coarse diagonal and 55-pixel empty margin.
  Regression bounds composited fog alpha at 65/255 and checks coverage adjacent
  to the road and absence beyond it. Tide warm render mean is 15.9 ms; this is
  not delivered FPS. Installed/release hashes match and OLM restarted active.
  Visual/motion acceptance remains pending.
- Expanded Tide fog: 132 compositor tests, strict Clippy, formatting and explicit
  renderer export passed. The regression checks substantial near-water coverage
  plus protected sky and foreground; its old shore sample was updated because
  that point now intentionally lies inside the requested fog coverage.
  Inspected `/private/tmp/outpost-tide-wide.png`: irregular banks extend across
  the water to the near road. Warm mean Tide render cost is 16.6 ms at 1280x800,
  leaving little margin for 60 Hz; delivered FPS remains unmeasured.
  Release installed with matching hashes; OLM restarted active. Owner review
  remains pending.
- Tide fog / Relay lamps revision: 132 compositor tests passed, one manual
  exporter ignored by default; strict Clippy, formatting, and explicit export
  passed. Tide fog regression proves drift, clearing, and protected sky/near
  terraces. Relay regression verifies over 100 existing lamp pixels change by
  more than 40 channel levels between rendered frames. Replaced tiny lamp
  regions with prominent deck lamps, windows, mast and hull lights; stronger
  independent flicker and 7-14 second switching cycles improve visibility.
  Final Tide image inspected at `/private/tmp/outpost-tide-fog-final.png` after
  feathering a hard shore boundary. Warm 1280x800 means: Tide 13.9 ms, Relay
  14.4 ms, Aurora 20.6 ms. These are render costs, not delivered FPS. Rocky
  release installed, matching binary hashes verified, and OLM restarted active.
  Owner visual review remains pending; the VM is at login.
- Irregular fog correction: 131 compositor tests and strict Clippy passed;
  explicit production render export passed. Inspected
  `/private/tmp/outpost-irregular-fog.png`: uneven cloud banks and gaps replace
  repeated bands. Release installed and OLM restarted in Rocky. Aurora warm
  mean render cost is 19.6 ms, above the 16.7 ms target; live FPS and owner
  visual acceptance remain unverified.
- Denser wispy fog: 131 compositor tests, strict Clippy, formatting, and explicit
  export passed. Visual inspection caught a sharp upper boundary; a cached
  feathered A8 mask now blends along mountain slopes and the near ridge. Final
  preview: `/private/tmp/outpost-wispy-fog-final.png`. Aurora mean render cost
  is 20.0 ms, still above the 16.7 ms target; owner motion review remains pending.
- Aurora valley fog: 131 compositor tests passed, one manual export ignored;
  strict Clippy, formatting, and explicit export passed. Regression verifies
  complete clearing, return, smooth timing, drift, and protected peaks/foreground.
  Initial hard ridge edge found during visual inspection was feathered; corrected
  evidence is `/private/tmp/outpost-valley-fog-final.png`. Final warm render
  means: Grid 10.1 ms, Tide 12.4 ms, Aurora 20.4 ms, Relay 14.4 ms. Aurora
  remains above the 16.7 ms target; these are render costs, not live FPS.
- Relay ship lights: 130 compositor tests passed, one manual export ignored;
  strict Clippy and formatting passed. Regression confirms all eight sampled
  light groups are nonempty, bounded, and independently reach on/off states.
  Existing reduced-motion and deterministic rendering regressions passed.
- Stronger star dynamics: 129 compositor tests passed, one manual exporter
  ignored; strict Clippy, formatting, and explicit render export passed. New
  regression checks substantial brightness variation across independent cycles
  while bounding frame-to-frame changes. Warm means: Grid 9.8 ms, Tide 12.1 ms,
  Aurora 17.4 ms, Relay 13.8 ms; Aurora remains slightly over 16.7 ms.
- Nebula/star refinement: 128 compositor tests passed (one manual exporter
  ignored), strict Clippy and formatting passed, explicit renderer export passed.
  Nebula regression verifies deterministic varied alpha texture and time-dependent
  illumination. Rendered Relay frame inspected at
  `/private/tmp/outpost-nebula-review/outpost-relay-8.png`. Mean warm render costs:
  Grid 9.6 ms, Tide 11.9 ms, Aurora 17.3 ms, Relay 13.5 ms. Aurora remains
  slightly above the 16.7 ms target; live frame delivery remains unmeasured.
- Foreground-mask correction: 127 compositor tests passed, one exporter ignored
  by default; strict Clippy, formatting, and explicit render export passed.
  Tests cover planets, station, mountains, open image edges, deterministic
  motion, opaque interior pixels, and reduced-motion compatibility. Rendered
  frames inspected at `/private/tmp/outpost-masked-sky/` show distributed sky
  coverage and diffuse galaxies. Traced silhouettes are artwork-specific, not
  general image segmentation; fine-edge visual acceptance remains with owner.
  Cached A8 masks and sky-bounded compositing reduce per-frame work. Warm mean
  render timings: Grid 9.8 ms, Tide 12.1 ms, Aurora 17.4 ms, Relay 12.7 ms.
  Aurora exceeds the 16.7 ms target slightly; these isolated costs are not
  delivered-frame-rate evidence.
- Dense-star revision: 126 tests, strict Clippy, formatting, and explicit
  renderer export passed. Final release installed and OLM restarted in Rocky.
  Natural scatter replaces the regular placement pattern found in visual review.
  Mean warm render costs: Grid 8.6 ms, Tide 11.5 ms, Aurora 16.3 ms, Relay
  10.3 ms; live delivered frame rate is not established by this benchmark.
  Final review frame: `/private/tmp/outpost-dense-stars-final.png`.
- Celestial sky revision: Rocky compositor 126 tests passed, one exporter
  ignored by default; strict Clippy and formatting passed. Explicit exporter
  passed and frames were visually inspected at `/private/tmp/outpost-sky-review/`.
  Regression verifies deterministic animation confined to sky regions. Warm
  90-frame mean CPU render costs at 1280x800: Grid 8.1 ms, Tide 10.9 ms, Aurora
  15.7 ms, Relay 9.6 ms; these are not live frame-delivery measurements.
- Natural light revision: 125 compositor tests passed, one manual export test
  ignored; strict Clippy and formatting passed. New regression checks bounded,
  continuous, deterministic, independently phased lighting. Release deployment
  via `make qemu-redeploy` succeeded. Owner visual review remains pending.

- Final motion revision rebuilt and deployed successfully with `make qemu-redeploy`.
- Latest motion revision: 124 compositor tests passed (one manual exporter
  ignored by default), strict Clippy and formatting passed on the final code.
  Grid path regression checks continuity, sky-only bounds, and moving-dot
  positions; existing scenic tests prove animation independent of camera
  motion and exact reduced-motion stills. The explicit ignored production
  renderer export test passed and retained 8/16-second frames in
  `/private/tmp/outpost-motion-review/`. Warm 90-frame 1280x800 mean render
  costs: Grid 7624 us, Tide 9819 us, Aurora 13756 us, Relay 8194 us. These
  isolated render timings do not establish live delivered frame rate.
- Six-scene revision: Rocky compositor passes 123 tests, platform passes 23,
  and strict compositor Clippy passes. New tests check the three scenes against
  decoded still artwork with reduced motion, independent local animation with
  a stationary camera, selection persistence, and every tile's bounds and
  hit-test at 1280x800, 1024x768, and 800x600. Release build redeployed.
  Live click-through of all new previews is not verified: QEMU monitor pointer
  input produced no visible action and native app lookup did not find QEMU.
- New embedded scene assets: `design/backgrounds/outpost-tide-scene.png`,
  `outpost-aurora-scene.png`, and `outpost-relay-scene.png`. The approved
  concept images are used directly. Tide animates small water refraction and
  low haze, Aurora modulates existing lit curtain pixels with a traveling
  brightness wave plus haze, Relay varies existing lighting and adds sparse
  distant flights. Reduced motion disables all effects and camera travel.
- Built-in image editing removed Grid's three diamond markers, then orbital
  beads and foreground arc segments, then the remaining lower diagonal dotted
  arc. The edited image is `design/backgrounds/outpost-survey-scene.png`.
  Final edit prompt: remove the lower diagonal dotted arc from the lower-left
  beacon toward the lower right; retain the upward winding beacon roads and
  keep sky arcs dot-free and behind terrain. Runtime orbital lights are gone.
- Owner found estimated road overlays misaligned. They are removed; the existing
  artwork's amber road pixels are sampled once and gently dimmed in place with
  offset phases. Regression checks verify that only sampled existing pixels
  change and no pixel is brightened; reduced-motion reference equality remains
  covered. Rocky passes 121 compositor tests and strict Clippy; release deployed.
- Default-scene revision: preference regression verifies Outpost, 300 seconds
  idle, and 30 seconds lock delay while preserving saved selections. Rocky
  passes 120 compositor tests, 23 platform tests, and strict compositor Clippy;
  release build redeployed successfully.
- Traffic revision adds sparse cycle-varied drone flights, traveling road-dot
  pulses, and moving orbital lights through the same Cairo renderer. A stationary
  camera regression checks independent sky and ground animation and deterministic
  output. Rocky passes 120 tests and strict Clippy. Live traffic sample produced
  590 frames in 10.001 seconds with no renders over 16 ms and final render 9119 us.
  Retained image: `/private/tmp/outpost-traffic.png`; orbital curve alignment was
  refined afterward. Existing baked-in planets remain in the reference image;
  moving orbital lights are overlays, not individually extracted image layers.
- Smooth dynamic revision: camera slowed by approximately threefold; four
  independently pulsing beacon lights, rising sparks, and drifting amber
  illumination now animate in image coordinates. Reduced motion stays exact.
  Pacing changes from 50 ms after render to a 16.667 ms frame-start deadline.
  Rocky passes 119 tests and strict Clippy. At 1280x800, a ten-second live sample
  produced 565 frames with zero renders exceeding 16 ms and a final 9747 us
  render. `/private/tmp/outpost-dynamic.png` records the running presentation.
- Owner requested more visible permanent motion: camera travel now starts
  immediately with 106–118% zoom and independent approximately 37/48/52-second
  pan/zoom cycles. The renderer regression compares frames two seconds apart;
  the reduced-motion reference equality remains enforced. Rocky passes all
  119 tests and strict Clippy after removing the obsolete procedural-state test.
- Approved-artwork revision: Rocky passes 120 compositor tests and strict
  Clippy. At the reference dimensions the reduced-motion output is byte-for-byte
  identical to the decoded reference, remains identical after 120 seconds,
  and differs from the animated 120-second output. The release renderer is
  deployed. Live idle capture was deferred because the owner was using apps.
- Current compositor already owns authoritative output composition, monotonic
  user-activity tracking, manual and idle lock entry, and fail-closed lock-client
  restart.
- OLM already owns the authenticated same-user unlock socket and PAM policy;
  Gate 6.57 extends timing and presentation without adding a system service or
  authentication path.
- Gate 6.56 provides the shared background-derived palette and native Settings
  patterns needed for coherent screensaver controls.
- `cargo test --manifest-path crates/outpost-platform/Cargo.toml --locked` ->
  23 platform and extension-controller tests passed, including versioned
  restrict-only screensaver selection and timing policy.
- `cargo clippy --manifest-path crates/outpost-platform/Cargo.toml --locked
  --all-targets -- -D warnings` -> passed.
- The pure compositor screensaver controller now models monotonic idle start,
  exact immediate/delayed/never locking, consumed first wake input, manual lock,
  and unlock reset.
- Rocky passed the exact branch compositor suite (115/115) and strict Clippy;
  host Shell passed 48/48, platform passed 23/23, OLM passed 21/21, Greeter
  passed 4/4, architecture passed 6/6, formatting passed, and the QEMU harness
  contract passed.
- Overview System Settings is now the sole Screen Lock settings path. Rocky
  passed the compositor suite (116/116), including direct rendering of the
  Screen Lock and background subpages, plus strict Clippy. Shell passed 48/48
  and strict Clippy with Screen Lock absent from Workspace Settings.
- The initial Screen Lock subpage exposed a Cairo surface while its drawing
  context still owned it, terminating the compositor with `Error:
  NonExclusive`. Both early-return subpages now release the context before
  reading the surface, with a deterministic regression test covering the exact
  failure.
- The redesigned Screen Lock page renders a visual current-scene card and two
  styled timing cards. Its nested chooser renders all three compositor scenes
  as thumbnails, reports policy-disabled choices, and provides a full-screen
  Preview action. Rocky passed compositor tests 117/117 and strict Clippy,
  including tile hit targets, all subpage render paths, and launch-release-safe
  preview dismissal.
- Rapid pointer motion during the Workspace-to-Overview zoom exposed a static
  final-card hover overlay while the selected card was still moving. Overview
  hover is now suppressed during either transition direction and recomputed
  from the current pointer after the final geometry settles. Rocky passed the
  compositor suite 118/118 and strict Clippy, including a deterministic
  regression test for the transition boundary; the release build is deployed.
- The retained Rocky journey rendered Ember Field, Orbit Garden, Outpost Drift,
  and reduced-motion Outpost Drift; verified first-wake consumption, exact
  five-second locking, denied bad credentials, accepted current-user PAM
  credentials, and returned to the same session.
- Root policy live-restricted the selection to Orbit Garden, required immediate
  locking, and tightened idle timing without changing the saved Ember Field
  preference. Removing the policy restored the saved user choice.
- A five-second pre-idle sample left `output_frames` unchanged. Animated Orbit
  Garden produced 90 frames in five seconds under the 20 Hz cap. Reduced-motion
  Outpost Drift produced zero frames and three process CPU ticks in five
  seconds after settling.
- Retained visual evidence:
  `/private/tmp/outpost-gate657-ember.png`,
  `/private/tmp/outpost-gate657-orbit.png`,
  `/private/tmp/outpost-gate657-drift.png`,
  `/private/tmp/outpost-gate657-screen-lock-settings.png`,
  `/private/tmp/outpost-gate657-lock.png`, and
  `/private/tmp/outpost-gate657-reduced-motion-final.png`.
- The owner rejected both an over-busy concept and a polished-landscape
  direction in favor of the original stylized scene. The final Outpost revision
  uses four smoothly interpolated camera shots over a 320-second loop. Far
  ridges, middle terrain, the settlement, and foreground move at separate
  parallax depths. Its worker builds, tends a campfire, pilots a drone, repairs
  equipment, patrols, or rests; rover and shuttle events remain mutually
  exclusive.
- Rocky passed compositor tests 119/119 and strict Clippy for the vignette
  revision. The exact release build is deployed in the authenticated review VM.
  Retained live captures are `/private/tmp/outpost-episode-1.png`,
  `/private/tmp/outpost-episode-2.png`, and
  `/private/tmp/outpost-episode-3.png`.
- A live review exposed that the lock-delay deadline immediately replaced the
  screensaver with authentication UI. Commit `7cc20ee` keeps the active scene
  visible after the threshold and evaluates elapsed lock time only when wake
  input arrives. Rocky compositor tests pass 119/119 and strict Clippy passes.
  With a five-second threshold, the live scene remained visible well past the
  deadline with no greeter process; the first wake key was consumed and only
  then started `outpost-greeter` and logged `session lock started`.
- Commit `de5819f` replaces the flat vignette staging with the compositor-native
  2.5D diorama. The settlement now includes rooflines, structural bracing,
  catwalk supports, a water tower, solar equipment, roads, layered terrain,
  atmospheric haze, and continuous pan/zoom without a second renderer. Rocky
  compositor tests pass 119/119 and strict Clippy passes. Retained live camera
  positions are `/private/tmp/outpost-25d-final-wide.png`,
  `/private/tmp/outpost-25d-final-close.png`, and
  `/private/tmp/outpost-25d-final-opposite.png`.
- Owner review rejected the 2.5D diorama and selected the modern abstract
  direction. Commit `90516d9` replaces it with compositor-native Cairo geometry:
  drifting topographic contours, animated dashed survey routes, orbital arcs,
  migrating amber beacons, and sparse particles. The `outpost-drift` persisted
  identifier and policy contract remain unchanged. Rocky compositor tests pass
  119/119 and strict Clippy passes. Two live frames captured four seconds apart
  have distinct hashes and are retained at
  `/private/tmp/outpost-abstract-live-a.png` and
  `/private/tmp/outpost-abstract-live-b.png`.
- Owner review rejected that first abstract pass because its sparse parallel
  line art did not match the approved mockup. Commit `fb93168` rebuilds the same
  compositor-owned CPU renderer around the reference composition: layered dark
  terrain, localized topographic nests, illuminated ridge lines, four fixed
  survey beacons, dotted moving routes, crossing orbital arcs, a crescent
  planet, moon, and sparse field markers. Rocky compositor tests pass 119/119,
  strict Clippy passes, architecture passes 6/6, and the QEMU harness contract
  passes. Two live frames four seconds apart have distinct hashes and are
  retained at `/private/tmp/outpost-abstract-mockup-match-a.png` and
  `/private/tmp/outpost-abstract-mockup-match-b.png`.

## Visible labels and steady sky evidence

- Revision `52910f5` deployed to retained Rocky; OLM restarted active.
  Installed/release SHA-256 matches:
  `270a4d3282253dd0ea9dfc9761346f58b724d46e7711119bf69b3f4fd00c2464`.
  Changed source host/guest hashes match. Final 156 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and production scene export passed
  (`/tmp/outpost-visible-labels-final`). Readable visible planet labels, resolved
  moon labels (>=3px diameter), and fixed sky exposure are installed. Native
  Earth render confirms distant Jupiter moons omitted while Jupiter stays named.
  Next: owner visual review. Gate 6.57 open; no push, closure or live FPS claim.
- Removed opening/distance/parent-system suppression. Every on-screen,
  unoccluded body is labeled, with the primary subject at the bottom. Labels
  have a 14px minimum, higher contrast, size scaling, bounded placement and
  subtle connectors when displaced by overlap. Small preview bounds are safe.
- Sky exposure is constant 7.5, retaining the 55% Milky Way multiplier.
  A pixel-exact regression renders the same sky with the Sun on opposite sides
  of the camera and confirms identical output. Visibility and thirteen-label
  layout checks pass; reviewed Earth render has readable Moon/Mars/Jupiter
  labels. Final suite 156 passed, including small-preview bounds and the
  owner clarification: moon labels require 3px apparent diameter. Jupiter
  remains labeled from Earth while Europa/Ganymede do not. Strict Clippy/build,
  architecture 6/6 and formatting/diff pass. Deployed for review; no closure.

## Surface and composition polish evidence

- Revision `e4d1dfc` deployed to retained Rocky. Installed/release SHA-256
  `b973c9a4a51c21ff82b117583553b825669d2237b67ff7191051fb6bee456367`
  and changed source hashes match; OLM restarted active. Final production build
  and full-scene export passed (`/tmp/outpost-filtered-tour`); Earth/Sun frame
  inspected at `/private/tmp/outpost-filtered-earth-sun.png`. 155 tests, strict
  Clippy, architecture 6/6 and formatting/diff passed. Sampled CPU means
  5.265–18.444ms, worst p95 18.740ms; no live 60fps claim. Next: owner reviews
  surface clarity, contextual labels and continuous Earth/Moon/Sun sweep.
  Gate 6.57 remains open; no push or closure.
- Added cached area-filtered mip levels for photographic surfaces, Sun and
  night lights, with continuous trilinear sampling based on sphere resolution.
  Corrected interpolation rounding (constant gray could lose a level under
  fractional weights). Checkerboard reduction and level-boundary continuity
  regressions pass. Close Earth frames inspected for surface clarity.
- Secondary labels scale 8–22px with apparent size. Opening wide view omits
  secondary labels, unresolved distant planets are omitted, and moon labels
  require the current parent system. Subject bottom captions stay visible.
- Earth daylight, Moon-facing and Sun-facing poses now use a normalized cubic
  path with a continuous midpoint tangent, instead of stopping at the Moon
  view. Level flight, clearances, endpoint continuity and paired visibility
  regressions pass across the existing three-date route suite.
- Rocky: 155 tests passed, strict release Clippy passed; architecture 6/6,
  formatting/diff passed. Route timings: sampled means 5.265–18.444ms, worst
  p95 18.740ms, max 22.197ms. Filtering costs more than the prior point sampling;
  these CPU costs do not prove live 60fps. Full production export/build and
  deployment passed. Owner live clarity/motion acceptance remains open.

## Solar readability revision evidence

- Revision `4ac3137` deployed to retained Rocky, OLM restarted active. Release
  and installed SHA-256 match:
  `0e2b887e262a78fdd6d3bbba024270bef0436270770b122030b957ef802ae61c`.
  Host/guest changed source hashes match. 152 tests, strict Clippy/build,
  architecture 6/6, formatting/diff checks and route timing passed. Sampled
  means 5.145–15.441 ms, worst p95 15.698 ms; one maximum 38.209 ms, not live
  FPS. Native Mercury (64s) and Earth (140s) renders reviewed: larger Sun,
  dimmer Milky Way, unchanged bright point stars and persistent captions.
  Next: owner visual review of 25% spacing and 55% galactic brightness.
  Gate 6.57 remains open; no push or closure.
- Verified original apparent solar diameter at UTC epoch 2461397.5: Mercury
  0.4665 AU / 1.142 degrees / 15.2 px at 800px height; Earth 0.9837 AU /
  0.542 degrees / 7.2 px. NASA Mercury facts and lithograph corroborate the
  orbital-size variation: https://science.nasa.gov/mercury/facts/ and
  https://www.nasa.gov/wp-content/uploads/2009/12/mercury_lithograph.pdf .
- Owner-authorized artistic spacing is 60% of heliocentric vectors, preserving
  dated directions, physical body radii and local moon distances. Physical
  ephemeris reference tests remain unchanged; apparent-size tests distinguish
  physical and displayed scale. Main captions persist; secondary labels no
  longer pulse or disappear for overlap, instead stacking within the view.
- Milky Way exposure occurs before quantization/filtering to avoid amplified
  bands. 10x exposure with highlight rolloff, dimmed by up to half toward the
  Sun; brighter varied point stars. Same world-space background/render path.
- Initial revised suite: 152 tests passed, strict release Clippy/build and
  architecture 6/6 passed. Route timing passed: sampled means 5.028–17.055 ms;
  one Sun sample p95 37.489 ms/max 37.561 ms, other p95 values <=15.332 ms.
  This is CPU cost, not measured live FPS. Final label-edge adjustment passed
  all 152 tests, strict Clippy and production build; full scene export passed
  in `/tmp/outpost-readable-tour`. Native Earth frame reviewed with smoother
  visible galactic detail, brighter stars and persistent labels.
- Revision `f0be884` deployed; release/installed SHA-256
  `43c3838ec38afff77fc0166d781c6e806d1d807ad87a45a95bd36389d3899a38`
  matches and changed source hashes match host/guest. OLM restarted active.
  Owner visual/live review remains required. No push or closure.

## Level-flight revision evidence
- Removed the transfer lift, Sun opening pitch, elevated comparison poses and
  Saturn climb. Close visits stay in planes parallel to the ecliptic at each
  body's true height; only distant transfers change between orbital heights.
  Moon approaches start outward from their parent. This fixed a regression
  caught at 422.65 seconds for the 2030 epoch (Saturn approach collision).
- Removed the corner map and its unused orbit metadata. Primary body names
  appear at bottom center, fade, and repeat every 24 seconds on longer visits;
  secondary labels retain visibility/occultation checks.
- Exposed the existing licensed Milky Way texture threefold in the world-space
  backdrop. Black remains black; all planets/rings still render in front.
- Rocky release suite: 152 passed, 2 intentionally ignored manual evidence
  tests. Strict all-target release Clippy, production build, host architecture
  6/6, formatting and diff checks passed. Route timing manual test passed:
  22 sampled means 4.502–14.608 ms, worst p95 14.788 ms, max 16.632 ms.
  These are CPU rendering costs, not live display FPS. Native exported Earth
  and Saturn frames reviewed for backdrop, captions and removal of the map.
- Full-scene export passed (`/tmp/outpost-level-tour` in guest); production Earth
  frame retrieved to `/private/tmp/outpost-level-earth.png` and reviewed.
  Revision `03be81b` installed in the retained VM; release/installed SHA-256
  `a4b1caa5e666b3600f1a2b785e054f70b943a05e74449ab002306709b382b79c`
  matches, as do host/guest changed source hashes. OLM restarted active.
  Gate remains open for owner visual/live-motion review; tests do not establish
  subjective smoothness. No push, publication or closure.

## Whole-system finale verification
- Revision `69aaa08` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `06d6931e55ccf4d25308198da111a64ed617521de4ed298c2a6927f2c8f704ac`.
  Host/guest cosmic source hashes match. Next: owner visual review of the
  overhead finale and loop transition. Gate 6.57 stays open; no push or closure.

- Replaced reverse planet visits with Neptune retreat, overhead centering,
  a 15-second perpendicular overview, and a smooth withdrawal to the Sun approach.
- Rocky release suite: 157 passed, 2 manual tests ignored. Strict release
  Clippy/build, architecture 6/6, formatting/diff and production scene export
  passed (`/tmp/outpost-overhead-finale`). Three dated route fixtures verify
  clearance, continuous camera orientation, all eight visible planets and no
  return visits. Native overview frame inspected.
- Route CPU sampling: means 5.199–18.370 ms, worst p95 18.674 ms; maximum
  29.290 ms. These are render costs, not live FPS. Owner motion review remains.

## Direct navigation and quieter labels
- Final revision `f8a33da` (with `69cce06`) deployed to retained Rocky; OLM
  restarted active. Release/installed SHA-256 matches:
  `19bd6b8eaa0bf3f072583d79a79329373d55a4d394aa4337980377672724f9fb`.
  Host/guest cosmic source hashes match. Final 161 tests and strict Clippy/build
  passed. Next: owner review of quieter labels and turn-then-direct navigation.
  Gate 6.57 remains open; no push, closure or live FPS claim.

- Final overview inspection caught unresolved points masking nearby names.
  Ignore their nonexistent disc silhouettes; regression and native overview
  render confirm all eight planetary names remain. Final suite: 161 passed;
  strict Clippy/build passed. This supersedes the 160-test preliminary build.
- Owner approved replacing persistent labels for every visible planet with a
  maximum of three secondary names for resolved nearby bodies, largest apparent
  bodies first. Primary bottom caption remains. Moon labels still require 3px
  diameter. Overlapping text and text crossing foreground body silhouettes are
  suppressed; the whole-system hold retains its planetary labels.
- Transfers turn in place toward the destination, travel along a straight eased
  segment, then settle into the next view. Departure/arrival hemispheres align
  with the route; Saturn departure stays inside Enceladus's orbit. Outbound
  visits and overhead finale retain the ten-minute loop.
- Initial checks caught fast short sweeps and a Saturn/Enceladus crossing.
  Corrected with spherical sweeps, level yaw turns and bounded departure radius.
  Final Rocky release suite: 160 passed, 2 manual tests ignored; strict Clippy,
  release build, architecture 6/6, formatting/diff passed. New tests cover text
  rectangles near foreground bodies, unresolved labels and turn-before-direct
  travel; dated route clearance and join tests pass. Paired-body view assertions
  now search each visit because the viewing times changed.
- Production scene export passed (`/tmp/outpost-direct-flight`); native Earth
  frame reviewed. Route render means 4.921–16.576ms, worst p95 17.283ms,
  one maximum 39.685ms. Render cost is not live FPS. Owner visual review remains.

## Destination labels and gentler approaches
- Revision `362cbd3` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `bf8c1c97cfbaaa96d4302cdac503cf90d02e270ddcfdf55ab0b45a727c9d9d06`.
  Host/guest changed source hashes match. 162 tests, strict Clippy/build,
  architecture 6/6 and formatting/diff passed. Production export succeeded at
  `/tmp/outpost-gentle-approach`; transient load slowed several unchanged scenes,
  then route timing returned to means 4.978–16.397ms, worst p95 16.837ms.
  These are render costs, not live FPS. Next: owner reviews destination labels
  and approach pacing. Gate 6.57 remains open; no push or closure.

- Owner reported labels had effectively disappeared and requested a named next
  destination plus more gradual acceleration/deceleration. Removed the planet
  size cutoff while retaining the three-name limit; destination takes priority,
  including unresolved destination moons. Other moons retain the 3px rule.
- Labels search alternate positions around silhouettes instead of immediately
  disappearing. Saturn's actual ray/ring intersection is shared with rendering;
  its rings no longer incorrectly mask a solid disc of sky.
- Straight flight progress now uses the departure/arrival body scales in a
  normalized logarithmic curve, preserving zero endpoint speed/acceleration
  while slowing the last few radii. Turn-first motion and ten-minute overview
  finale remain. Native Moon approach confirms a readable destination label.
- Rocky release suite: 162 passed, 2 manual tests ignored. Strict release
  Clippy/build, architecture 6/6, formatting/diff passed. Regression checks cover
  destination priority/placement for every transfer, monotonic travel pacing,
  slower endpoints, visibility/occlusion and the existing dated route checks.

## Centered approaches, near-full orbits and fixed label anchors
- Revision `54da16d` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `68d080b6afc8701480730a54945004427f7f5b4cfa384ea4bdcfc72e57f2cf3a`.
  Both changed source hashes match host/guest. 164 tests, strict Clippy/build,
  architecture 6/6 and formatting/diff passed. Production export succeeded at
  `/tmp/outpost-centered-orbits`. Timing was variable across unchanged scenes
  as well: route means 4.875–115.116ms, worst p95 134.910ms, max 202.665ms;
  later samples returned to 4.875–15.080ms. This is not a live FPS acceptance.
  Next: owner review of braking, centered orbits and above-object labels.
  Gate 6.57 remains open; no push or closure.

- Owner approved a 12–14 minute loop. The route is now 780 seconds: 32-second
  visits (56 at Earth), 20-second transfers with 6.5-second turns and 13.5-second
  flights, followed by the unchanged 80-second overhead finale.
- Each visit makes a centered 330-degree sweep before preparing departure.
  Arrival points are collinear with the destination center, so the flight has
  no final heading correction. Logarithmic travel pacing begins braking earlier;
  regression checks require progressively decreasing speed over the final half.
- Floating labels remain horizontally centered above their bodies. Crowding
  shifts them upward only; no left/right placement alternatives remain. Native
  Mercury approach and whole-system frames reviewed for anchoring/composition.
- Replaced obsolete sightseeing curves with the orbital route; departure arcs
  interpolate in the solar-system plane. Updated route-dependent fixtures and
  the exact repeat test from 600 to 780 seconds. Ring occlusion uses an explicit
  camera fixture; current orbit clearance is checked separately.
- Final Rocky suite: 164 passed, 2 manual evidence tests ignored; strict release
  Clippy and architecture 6/6 passed. Formatting/diff passed. Tests cover 330-degree
  sweeps, exact screen-center approaches, progressive braking, fixed label
  anchors, dated clearance/turn continuity, paired views and the full loop.

## Stable labels with front-to-back overlap
- Revision `7a73445` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `31e39e0666c8977a1e14457f5533466fe4f9370477a3c509736f3ec3eaaf13e0`.
  Changed source hashes match host/guest. 165 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native visual check passed. Next:
  owner review of fixed labels and front-to-back suppression. Gate 6.57 open;
  no push or closure.

- Removed vertical avoidance and leader lines. Each label has one fixed anchor
  centered above its object. If occupied or covered by a foreground silhouette,
  it is suppressed until that same anchor is clear.
- Resolve eligible label rectangles in camera-depth order before applying the
  destination/display priority and name budget. An overlapping nearer name wins
  even when the farther object is the next destination. The same rule applies
  to the overview; crowded planet names can be hidden there.
- Rocky release suite: 165 passed, 2 manual evidence tests ignored. Strict release
  Clippy/build, architecture 6/6, formatting/diff passed. Regressions verify
  depth ordering, overlap suppression and identical anchors after reappearance.
  Native overview render reviewed: no stacked or displaced names. Orbit timing
  and camera paths are unchanged. Next: deploy and owner visual review.

## Decisions and limitations
- Owner accepted the corrected existing-light twinkle, named this scene
  **Outpost Grid**, and requested first position in the chooser. The saved
  `outpost-drift` identifier is retained. New scene concepts are preview-only,
  pending owner selection: Tide (dark tidal terraces, amber reflections, mist),
  Aurora (frozen terrain, teal aurora, amber beacons), Relay (orbital station,
  planet limb, sparse navigation lights). These concepts were subsequently
  approved and implemented; the latest motion revision supersedes the initial
  subtle effects.
  Generated previews under
  `/Users/gmk/.codex/generated_images/01a253e0-4b07-7aa2-bfae-b0dd5f961cf1/`:
  `exec-1a0108fa-7003-4159-8a7d-503c1b247ee2.png` (Tide),
  `exec-fe540e8b-1762-48fc-b02a-67885eea8a77.png` (Aurora),
  `exec-7d745a30-48a2-4e63-b163-ab933ea816db.png` (Relay).
- The owner rejected the `fb93168` visual match. The follow-up replaces parallel
  bands and floating contour nests with a shared terrain height field, occluded
  ridges, slope lighting, and routes attached to station coordinates. Fine
  texture and atmospheric fidelity to the concept remain review limitations.
- Screensavers are trusted compiled compositor scenes, never external programs.
- The configured post-screensaver delay measures from screensaver activation,
  not from the most recent frame or display state.
- The owner's request for exact visual fidelity supersedes the procedural
  approximations. The approved image is embedded and decoded once per rendering
  thread. Cairo performs slow pan and zoom, with independent beacon pulses,
  sparks, and terrain lighting. Reduced motion shows the still reference. No video or second
  rendering path is used.
- Wake input is consumed as a security and accidental-action boundary.
- Gate 6.57 proves the current single-output model; multi-output behavior remains
  deferred to Gate 8.

## Delivery strategy
- Working branch: `hdae/6.57-secure-screensavers`
- Intended base: merged `main` at `72a64cd`
- Pull request: intended only after technical passage, project-owner review,
  and explicit publication authorization
- Planned commits: gate and architecture contract; preference/policy model;
  compositor scenes and state machine; Settings controls; OLM/recovery wiring;
  Rocky evidence and checkpoint
- Actual commits: `a159eea`, `b8895ff`, `6a6c816`, `f43a7b4`, `7ace51c`,
  `d1ae5f2`, `75d9d4d`, `ba4c4bf`, `22204a5`, and `fa9de5a`
  plus `7cc20ee`, `de5819f`, `90516d9`, and `fb93168`

## Review policy and outcome
Human checkpoint. The agent may implement and iterate through deterministic and
Rocky verification inside this gate. It stops for project-owner visual,
interaction, and policy review before closure, Gate 6.58 or later work, or
publication.

## Pending shorter viewing passes and caption handoff
- Owner requests short gentle passes instead of full orbits, no forced backward
  departure turn, then straight travel with the acquired destination named at the
  bottom until the next acquisition. The Sun and moons must still be shown during
  viewing passes. Clarify whether slow wider arcs are allowed when dated geometry
  cannot fit those views into a short pass.
- Preliminary cosmic.rs edits are uncommitted and undeployed. Rocky tests: 164
  passed, 1 failed, 2 manual tests ignored. Saturn near-plane regression at 601.2s
  must be fixed before deployment. Paired-body composition tests must be restored
  for the agreed viewing behavior; prior 330-degree evidence does not validate
  the new route. Keep installed revision 7a73445 until final verification.
- Planned commit: verified viewing-path and caption changes plus updated route
  documentation; follow with retained-VM deployment evidence. No publication or
  gate closure authorized.

- Owner explicitly approved slow wider arcs where needed for Sun/moon framing,
  while avoiding full circuits and abrupt reversals. Verify paired-body views
  at representative epochs, smooth joins, clearance, straight centered flights,
  and the destination-caption handoff before deployment.

## Contextual viewing revision verification
- Replaced prescribed full circuits with shortest arcs to a Sun view and, where
  included, a moon view. Moon visits frame their parent; real occultation and
  moon size are retained rather than forcing the Sun through a parent planet.
  Native Earth/Sun and Earth/Moon views inspected at 192s and 210s.
- Departure aims ahead while clearing the old body, then follows a centered
  straight 20-second leg. Moon clearance endpoints avoid a close Saturn skim.
  The acquired destination replaces its floating name with the bottom caption,
  retained through arrival and viewing until the next acquisition.
- 166 Rocky release tests passed, 2 manual evidence tests ignored. Strict
  release Clippy/build, architecture 6/6, formatting/diff passed. Tests cover
  contextual framing at three epochs, joins including viewing holds, physical
  clearance, centered travel, gradual braking and caption ownership. The earlier
  near-plane failure is fixed. No production rendering-path changes.
- Keep the 13-minute loop and overhead finale. Owner motion/visual review is
  still required; no gate closure or publication.

## Contextual viewing deployment
- Revision `7434a22` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `b66aa7c49d0939df570eee3c85f640c423d300f0e186ccd06313b617cdb08073`.
  Changed source hash matches host/guest. 166 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native paired-view inspection passed.
  Bounded route timing probe completed: means 5.426–122.454ms, worst p95
  175.621ms, max 547.877ms. Variable timing is not live smoothness acceptance.
  Next: owner review of contextual passes, departures and bottom-caption handoff.
  Gate 6.57 remains open; no push or closure.

## Disc-triggered caption and travel pacing revision
- Owner requests keeping the destination label above it until its rendered disc
  reaches a visible size, then handing it to the bottom caption. Implement a
  shared 4px-diameter threshold and verify one-way handoff on every approach.
  Strengthen the smooth travel speed peak while retaining gradual body-scale
  departure and early braking. Earth–Moon spacing is currently physical
  (384400 km); planet orbits alone use 25% spacing. Await owner choice on any
  lunar-spacing change and on an optional cinematic Impulse/Warp indicator.
  Verify/deploy the authorized label and pacing changes independently.

- Owner approved the speed indicator and clarified inverse scaling of the current
  scene. Planet centers use true AU coordinates; all body radii, local moon
  systems and the opening distance increase fourfold, preserving geometry.
  This preserves the apparent Earth–Moon gap, as explained to the owner, rather
  than pretending its enlarged orbit is a physically accurate lunar distance.
- Speed is measured from camera displacement in AU/sec and displayed at bottom
  right in multiples of c: Impulse below c, Warp at/above c. No invented warp
  factor is presented as a physical speed. Verify scale identities, units,
  smooth endpoints, disc-based handoff, and existing route clearance/joins.

## Disc handoff, inverse-scale and speed verification
- Final combined regression suite: 168 Rocky tests passed, 2 manual evidence
  tests ignored; strict Clippy, architecture 6/6, formatting/diff passed. Release
  build is finishing. Native Mercury point/disc frames confirm the above-body
  name persists while unresolved, then hands off to the bottom caption. The
  speed readout transitions from Warp during cruise to Impulse near arrival.
  Planet centers match dated AU positions and uniform body/local-moon scaling
  preserves the prior apparent sizes. Commit then install after build succeeds;
  retain owner review and the open Gate 6.57 boundary.

## Disc handoff and speed-readout deployment
- Revision `04d01a2` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `b7c47ddadc5223d92b8568e19162f4e2551fb2dc004a27b114ede5e5786efc89`.
  Host/guest cosmic source hashes match. 168 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native approach-frame checks passed.
  Next: owner visual review of disk-triggered label handoff, stronger smooth
  cruise pacing and the corner Impulse/Warp readout. Inverse scaling restores
  true planetary AU positions while retaining enlarged local moon geometry.
  Gate 6.57 remains open; no push, closure or live FPS claim.

## TNG warp scale, earlier departure and translucent labels
- Owner requests real TNG warp factors, faster initial departure and translucent
  overlapping floating labels. Use W=(v/c)^(3/10) through Warp 9; interpolate
  published higher-speed reference points below 10, documenting approximation.
  Advance clearance/flight progress earlier while keeping eased endpoints and
  early braking. Remove label-label suppression, retain fixed anchors, body
  occlusion and existing name budget; use 55% text opacity and a light shadow.
  Verify warp anchors/monotonicity, route joins and overlap, then deploy retained
  Rocky. Gate 6.57 remains open for owner review.

## Warp conversion and translucent-label verification
- TNG conversion, earlier departure and translucent overlap verified: 169
  Rocky tests, strict Clippy, architecture 6/6 and formatting/diff passed.
  Native cruise and overhead frames inspected. Tests cover published warp
  anchors, monotonic factors below 10, earlier departure progress, fixed
  overlapping label rectangles and all existing camera joins/clearances.
  High-warp interpolation is explicitly documented as approximate. The existing
  13-minute route, disc-triggered caption handoff and body occlusion remain.
  Release build is finishing; next install and restart retained Rocky, then
  owner visual review. Gate 6.57 remains open, with no publication authorized.

## Warp conversion and translucent-label deployment
- Revision `32d1477` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `68751dab66adf59836aa25eb677c95cb361fff3d4df5cfb66024ca75eb80b9ec`.
  Changed source hash matches host/guest. 169 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native visual checks passed. Next:
  owner reviews TNG-style warp factors, quicker departure acceleration and
  translucent overlapping names. Gate 6.57 remains open; no push or closure.

## Sun rotation, simpler readout and shorter moon flights
- Owner requests visible Sun rotation, quarter-step impulse labels without c
  or delimiter, one-decimal Warp labels, and quicker moon navigation. Animate
  the Sun texture at one turn per 130s (six per loop), preserving the stationary
  Sun camera. Format 0/quarter/half/three-quarter/full impulse and one-decimal
  Warp capped at 9.9 to avoid rounding to 10. Shorten moon flights from 20s to
  12s, giving the saved time to contextual viewing within the existing loop.
  Quarter impulse is not a new speed cap: existing moon legs can exceed it;
  the long eased approach is being shortened. Verify texture-frame changes,
  rounding, camera joins and moon arrival braking, then deploy for review.

- Owner requested less than eight seconds for moon travel; set moon flights
  to six seconds with the same eased departure/arrival curve. Keep the overall
  route timing by spending saved transit time in the preceding viewing pass.
  The 12-second iteration passed 172 tests and native Sun-rotation/readout checks;
  rerun with the new six-second duration before building/installing.

## Sun motion and six-second moon-flight verification
- Final six-second moon-flight revision verified: 172 Rocky tests, strict
  Clippy/release build, architecture 6/6 and formatting/diff passed. Native
  Sun frames ten seconds apart show surface rotation with a stationary camera;
  lunar approach and rounded readouts inspected. Tests cover actual rendered
  Sun-frame differences, quarter-impulse rounding, one-decimal Warp below 10,
  six-second transfers and gentle arrivals. Updated the duration-dependent
  Earth-view fixture from 64 to 70 seconds after shortening flights; fixed the
  test-only strict lint finding. Next: install and restart retained Rocky for
  owner review. Gate 6.57 remains open; no push or closure.

## Sun rotation and shorter moon-flight deployment
- Revision `e696f71` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `c2bbf318b9c0f0d418fac012b41fc18b78d4f2b71ba5410725de5f4919b5dc13`.
  Changed source hash matches host/guest. 172 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native visual checks passed. Next:
  owner review of visible Sun rotation, quarter-impulse/one-decimal Warp labels
  and six-second moon flights. Gate 6.57 remains open; no push or closure.

## Remove the post-turn departure pause
- Owner reports a pause after aiming. Align acquisition with the end of
  clearance/flight start (previously aiming ended 40% before clearance did).
  Add an eased body-scale launch to eliminate the cruise curve's barely moving
  initial tail, retaining the original arrival braking. Verify forward movement
  within 0.5s of acquisition at three epochs, six-second moon legs, straight
  heading and smooth joins; deploy retained Rocky for owner review.

## Immediate-launch verification
- Immediate-launch revision verified: 173 Rocky tests, strict Clippy,
  architecture 6/6, formatting/diff passed. Native half-second departure frame
  shows the rising speed readout. Acquisition now coincides with flight start;
  each tested departure travels over 0.15 departure-body radii in its first
  0.5 seconds at three epochs. Added the launch-ramp join to continuity tests.
  Updated the previous ultra-slow 0.1s launch expectation to check the instant
  endpoint at 0.001s; the new half-second test protects the requested faster
  start. Arrival braking and six-second moon transfers remain covered.
  Release build finishing; next deploy retained Rocky for owner review.
  Gate 6.57 remains open; no publication or closure.

## Immediate-launch deployment
- Revision `b0e33fc` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `1bf1d149f1722d3ffeef4fa5d381809fb6bb0c4e53a002764e4be8e5ef0b505b`.
  Changed source hash matches host/guest. 173 tests, strict Clippy/build,
  architecture 6/6, formatting/diff and native launch-frame check passed.
  Next: owner review of immediate acceleration after aiming. Gate 6.57 remains
  open; no push or closure.

## Sun camera, destination caption and departure correction
- Owner correction: move the Sun camera through a gentle 45-degree arc and
  restore subtle surface rotation. Switch the bottom caption to the destination
  at turn start, keeping its floating name until resolved. Bound moving
  clearance/aiming to six seconds and halve the initial launch ramp to remove
  perceived departure delay. Show fractional low impulse instead of rounded
  zero, and Full stop only when stationary. Verify camera joins/clearance at
  three epochs, caption timing, speed text and existing regressions; deploy
  retained Rocky for owner review. Gate 6.57 remains open.

## Camera, caption and departure verification
- Verified the Sun camera arc, immediate destination captions, six-second
  moving clearance and faster launch ramp, and nonzero fractional low-speed
  readout: 173 Rocky tests passed (2 manual probes ignored), architecture 6/6,
  formatting and diff checks passed. Native frames at 25s/35s show the changing
  Sun viewpoint and background; 49s announces Mercury during the turn, and
  71.9s shows <0.001 Impulse during final approach. Three-epoch route tests
  retain collision clearance and smooth joins. Next: install the release in
  retained Rocky and leave Gate 6.57 open for owner visual review.

## Camera, caption and speed deployment
- Revision `286ccea` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `158eeacac58fdf2dc1515db83cfba874414ab429341a83e2e4a4322b4f7d66d9`.
  Source SHA-256 matches host/guest. 173 tests, strict Clippy/release build,
  architecture 6/6, formatting/diff and native frame inspection passed.
  Next: owner reviews Sun camera motion, destination caption at turn start,
  shorter moving clearance/faster launch, fractional low impulse and Full stop.
  Gate 6.57 stays open; no push or closure. Active skill remains
  `.agents/skills/hdae-development/SKILL.md`; reload it and project records
  after a context shift.

## Continuous departure velocity correction
- Owner reports turn speed dropping nearly to zero before accelerating again.
  Root cause: clearance eased to zero; the separate launch pulse also faded
  before cruise. Replace both with a shared nonzero departure velocity and
  continuous cruise baseline. Use the nearer departure flank and bound speed
  by remaining distance for short moon hops. Keep endpoint acceleration smooth
  and arrival braking. Treat speed below 0.01 impulse as Full stop.
  Three-epoch regressions check handoff velocity, no near-stop trough, onward
  cruise acceleration, body clearance, level flight and all existing joins.
  Gate 6.57 remains open; deploy retained Rocky for owner visual review.

## Continuous departure verification
- Continuous-departure verification passed: 174 Rocky tests, strict Clippy
  and release build; architecture 6/6, formatting and diff checks passed.
  Three-epoch tests cover nonzero matched velocity at the turn/flight join,
  bounded handoff speed variation, no cruise acceleration trough before peak,
  collision clearance, straight flight and smooth arrival. The prior zero-speed
  launch expectation is replaced by carry-through velocity coverage. Clearance
  may begin following the actual inclined outgoing ray, with no artificial
  altitude excursion. Native Mercury-departure frames at 103.5s and 105s retain
  quarter impulse through the handoff. Next: install retained Rocky for review.

## Continuous departure deployment
- Revision `12263a2` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `106e08b27df5549a426f7dd45a40b332afd3a61ddbf1b8ff62190c490a93fec2`.
  Source hash matches host/guest. 174 tests, strict Clippy/build, architecture,
  formatting/diff and native departure-frame checks passed. Next: owner reviews
  continuous departure and Full stop below 0.01 impulse. Gate 6.57 remains open;
  no push or closure. Reload `.agents/skills/hdae-development/SKILL.md` and
  authoritative HDAE records after context shifts.

## Persistent planet names and larger Moon
- Owner requests persistent visible planet labels and moon labels only in
  their parent system. Remove primary-subject suppression and the three-name
  cap; retain offscreen/body occlusion and fixed translucent anchors. Moon
  close-ups retain the current parent system. Owner explicitly chose enlarging
  the Moon relative to Earth: apply 1.5x visual radius (about 41% Earth diameter)
  without moving its orbit. Verify label lifetime/system filtering, radius and
  orbital distance, camera clearances and smoothness, then deploy retained Rocky.
  Gate 6.57 remains open for visual review.

- Additional owner request: fade labels at foreground-body occlusion. Use a
  deterministic smooth limb/ring clearance alpha, zero behind bodies, with
  fade/occlusion regression coverage.

## Moon and persistent-label verification
- Verified enlarged Moon, persistent visible planet names, parent-system
  moon labels and smooth occlusion fades: 178 Rocky tests passed (2 manual
  probes ignored), strict Clippy/release build, architecture 6/6, formatting
  and diff checks passed. Native Earth, Moon, lunar approach and overview
  frames inspected. Tests cover 1.5x Moon radius with unchanged orbit, visible
  planet-name lifetime, parent-system filtering, fade endpoints/intermediate
  opacity, and existing three-epoch camera clearance/continuity. Next install
  retained Rocky, then owner review. Gate 6.57 remains open.

## Moon and persistent-label deployment
- Revision `2fb301c` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `93c365421810cd77888fdae287dfa4c219c44b00a80b919213a9a87bd05999d3`.
  Source hash matches host/guest. 178 tests, strict Clippy/build, architecture
  6/6, formatting/diff and native frame checks passed. Next: owner visual
  review of 50% larger Moon, persistent planet names, parent-system moon names
  and occlusion fades. Gate 6.57 stays open; no push or closure. Reload active
  `.agents/skills/hdae-development/SKILL.md` and HDAE records after context shifts.

## Immediate cruise acceleration
- Owner requests rapid acceleration instead of lingering at quarter impulse
  after departure. Reduce the cruise curve's departure-tail exponent from 1.35
  to 0.6; retain the shared nonzero clearance velocity and arrival-side curve.
  New three-epoch regression requires low-impulse planet departures to exceed
  1.5x handoff speed within 0.5s and 3x within 1s. All 179 Rocky tests passed,
  including continuous handoffs, progressive braking and camera clearance.
  Next lint/build, native departure frames and retained-VM deployment; Gate
  6.57 stays open for visual review.

## Immediate acceleration deployment
- Revision `003de62` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `cff0a52ec07a9a6b625a52947d2a0d0de3eb67d644fa2d672a274e58801ca1e8`.
  Source hash matches host/guest. 179 tests, strict Clippy/release build,
  architecture 6/6, formatting and diff checks passed. Native Mercury departure
  frame at 105s shows Warp 1.4 after one second of straight flight, replacing
  the prior quarter-impulse plateau. Next: owner visual review. Gate 6.57 remains
  open; no push or closure. Reload the active HDAE skill and project records
  after context shifts.

## Above-body labels only and viewport fades
- Owner prefers the persistent above-body names: remove the bottom subject
  caption entirely. Add a smooth 32-pixel fade at all four screen edges while
  retaining fixed label anchors and body/ring occlusion fades. Keep the speed
  readout and parent-system moon filtering. Verify edge-alpha endpoints and
  intermediate values, navigation regressions and native frames, then deploy
  retained Rocky for review. Gate 6.57 remains open.

## Above-body labels and edge-fade deployment
- Revision `b89b698` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `05b15eda3749ec615689ab2f8302c6e5ae00d36d306004ae9afe9a8bde9ad7f9`.
  Source hash matches host/guest. 179 tests, strict Clippy/release build and
  formatting/diff checks passed. Native frame confirms no bottom subject
  caption, with above-body names and the speed readout retained. Edge regression
  covers all four boundaries, half-opacity and full-opacity margins. Next:
  owner visual review. Gate 6.57 stays open; no push or closure. Reload active
  HDAE skill and authoritative project records after context shifts.

## Uniform body scale, real moon distances and warp during turns
- Owner requests uniform 4x sizes for Sun, planets and moons, confirmed real
  moon orbital distances instead of the previous 4x orbital spacing. The Moon
  is currently 6x due to its approved extra 1.5x multiplier. Pending decision:
  Enceladus real orbit (238000 km) intersects the 4x Saturn (241072 km radius);
  asked whether to move it outward safely or skip its hidden close-up.
  Independent authorized motion work: engage long-flight cruise acceleration
  during the latter half of clearance/aiming, preserving smooth joins. Tests
  must show warp before aiming ends at three epochs and retain safe paths.
  Do not deploy orbital changes until the Enceladus decision arrives. Gate
  6.57 remains open; active skill is `.agents/skills/hdae-development/SKILL.md`.

## Real-size framing decision supersedes enlargement
- Owner chose real body sizes and real moon distances, resolving the enlarged
  Saturn/Enceladus overlap. Begin at 20,000 km above each surface; pull back
  enough to keep large full discs within 90% of frame height, indexing the
  maximum framing on the Sun. Preserve smaller apparent moons. Retain the
  authorized acceleration into warp during turns. Verify and deploy for review.

## Real-size camera verification
- Real-size revision verified: 181 Rocky tests passed (2 manual probes ignored),
  architecture checks 6/6, formatting and diff checks passed. Native Sun,
  Earth, Moon and Saturn frames inspected. Sun disc is 90% of frame height;
  terrestrial bodies/moons use 20,000 km altitude, giants pull back to fit,
  Saturn retains ring clearance. Departure flank motion finishes before the
  final acceleration handoff, removing the Saturn-to-Enceladus speed dip.
  Three-epoch tests confirm warp during interplanetary turns, clear paths and
  continuous velocity. Next: finish lint/build, install in retained Rocky and
  return for owner review. Gate 6.57 remains open.

## Real-size framing deployment
- Revision `a165a5f` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches:
  `234257abbee830e0fb27cfeebe323faf86723d3b5c2db61bbde2f7805c2ae045`.
  Source hash matches host/guest. 181 tests, strict Clippy/release build,
  architecture 6/6, formatting/diff and native framing checks passed.
  Next: owner visual review of real sizes, 20,000 km baseline/full-disc
  pullback, and warp acceleration during turns. Gate 6.57 remains open;
  no push or closure. Reload active HDAE skill and project records after
  context shifts.

## Dated Moon and fixed-altitude tour
- Approved follow-up: fixed 40,000 km surface altitude (including the Sun),
  live destination altitude beside speed, no gravity readout, a distant narrow-FOV
  Earth–Moon comparison, and soft solar glare. Replace the Moon's illustrative
  circle with a dated perturbed elliptical orbit, using fractional UTC and a
  frozen epoch refreshed each tour. Body information panel remains future work.
  Verify ephemeris reference, loop refresh, framing/projection, paths and HUD;
  deploy retained Rocky for review. Gate 6.57 remains open; active skill is
  `.agents/skills/hdae-development/SKILL.md`, reload after context shifts.

## Grazing solar horizon
- Owner requested a Sun flyby beside its curved horizon rather than looking
  straight at the surface. Keep 40,000 km altitude, roughly half surface and
  half space, with eased approach/departure. Near-body viewport rays reuse the
  same photographic surface shader; no new assets, renderer, or dependencies.
  Add a surface-coverage regression and retain route continuity checks.

## Solar activity follow-up
- Owner requests visible solar eruptions and a more realistic close surface. Add
  restrained, anchored prominence loops with gradual motion and fine cellular
  convection over the photographic map. Preserve bounded CPU rendering, surface
  occlusion, and the grazing view. Verify deterministic animation and inspect
  native frames before installing. Gate remains open for owner review.

## Fixed-altitude lunar and solar activity verification
- Fixed-altitude/lunar/solar-activity revision verified: 187 Rocky tests passed
  (2 manual probes ignored in the normal suite), strict Clippy and release build
  passed; architecture 6/6, formatting and diff checks passed. Native frames
  confirm the grazing Sun horizon, active surface/prominences and full Earth–Moon
  comparison. Three-epoch tests cover clear paths and continuous camera motion.
  Explicit 1280x800 route benchmark passed: sampled Sun approach mean 15.9 ms,
  p95 16.2 ms; heaviest sampled Saturn view mean 20.7 ms, p95 21.4 ms. This is
  rendering cost, not an end-to-end frame-rate guarantee. Surface detail uses
  a small cached tile; near-body rays share the existing photographic shader.
  Next: install and verify hashes in retained Rocky, then owner visual review.
  Gate 6.57 remains open. Active skill `.agents/skills/hdae-development/SKILL.md`;
  reload skill and project checkpoint after context shifts. No push or closure.

## Fixed-altitude and solar activity deployment
- Revision `71859ac` installed in retained Rocky; Outpost Login Manager restarted
  and reports active. Release/installed SHA-256 matches
  `bf95bd0915e7c9bd1a5b40d57e600be0f129d775078ac074ce87a251ec231429`.
  Both cosmic and lunar ephemeris source hashes match host/guest. Verification:
  187 tests, strict Clippy/release build, architecture 6/6, formatting/diff and
  explicit route timing probe passed. Next: owner visual review of grazing Sun,
  prominence/surface activity, 40,000 km passes, live altitude and dated Moon.
  Gate 6.57 remains open; no push or closure. Reload active HDAE skill and
  project records after context shifts.

## Giant-planet flybys
- Owner requests Jupiter below the camera during a horizon flyby, and a close
  Saturn ring pass. Add a gently blended Jupiter horizon segment, retaining later
  Sun/moon context. Keep Saturn at 40,000 km surface altitude while passing
  4,000 km above/below its tilted ring plane, on the arrival side. Do not cross
  dense bands. Verify clearance, smooth route joins and native framing; deploy
  retained Rocky for visual review. Gate 6.57 remains open.

## Illuminated views and brief Sun context
- Owner prefers the illuminated hemisphere for viewing, with a passing Sun
  glimpse rather than a held dark-side composition. Place solar-context viewing
  positions on the lit side of the terminator and use a smoothly peaked camera
  pan without a dwell. Preserve Sun/companion visibility. Transport the finale
  camera basis explicitly so changed arrival bearings cannot cause a pole flip.
  Validate day-side geometry and continuous orientation across dated tours.

## Giant-planet and daylight verification
- Giant-planet/daylight revision verified: 189 Rocky tests passed (2 manual
  timing probes ignored), strict Clippy passed. New regressions require Jupiter's
  horizon below the gaze, Saturn's 4,000 km ring-plane skim at 40,000 km surface
  altitude, and illuminated solar-context positions. Existing three-date tests
  retain clear paths, Sun/moon visibility and smooth velocity/orientation joins.
  Native Jupiter/Saturn frames inspected. Next: finish release build, install
  retained Rocky and verify hashes; owner visual acceptance remains pending.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after context
  shifts. Gate 6.57 remains open; no push or closure.

## Giant-planet and daylight deployment
- Revision `0b17395` deployed to retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches
  `33400ec0e8484e5c11ac149b21c965b811703109975cc450cf9451d441d40e4f`;
  host/guest cosmic source hashes match. 189 tests, strict Clippy, release build,
  formatting/diff and native framing checks passed. Next: owner review of the
  Jupiter horizon, Saturn ring skim and illuminated views with brief Sun pans.
  Gate 6.57 remains open; no push or closure. Reload active HDAE skill and records
  after context shifts.

## Full-disc framing revision
- Owner supersedes fixed 20k/40k altitude and horizon flybys: fit every subject
  fully on screen, with logarithmic height from smallest visited moon 12% to
  Sun 90%. Saturn includes rings. Keep real radii/orbits and report actual
  surface distance. One restrained continuous viewing arc replaces separate
  look-away/look-back poses. Upgrade Sun to photographic SDO white-light detail.
- In progress: run framing, clearance and continuity tests, inspect native
  images, then deploy retained Rocky. Gate remains open for owner review.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Full-disc framing verification
- 187 Rocky compositor tests passed (two manual probes ignored), strict Clippy
  and release build passed. New tests cover logarithmic framing including rings,
  centered monotonic viewing arcs, and live distance; existing three-date
  clearance and camera-continuity checks pass. Obsolete fixed-altitude/horizon
  assertions were replaced to match the owner's new direction.
- Native Sun, Mercury, Earth, Moon, Jupiter, Saturn and Enceladus frames inspected.
  Photographic SDO Sun replaces generated surface cells. Architecture 6/6,
  formatting and diff checks pass. Explicit 1280x800 route timing probe passed:
  sampled Sun approach mean 24.5 ms / p95 24.9 ms; other samples mean 5–13.5 ms.
  These are rendering costs, not end-to-end frame-rate guarantees.
- Next: install the release into retained Rocky and verify source/binary hashes;
  owner visual acceptance remains pending. No push or gate closure.

## Full-disc framing deployment
- Revision `a8bba1b` installed in retained Rocky; OLM restarted and reports active.
  Release/installed SHA-256 matches:
  `ce7c82c01600bd8eda4881d2e28cfcfaa569dde960397b9387eb04860716038b`.
  Host/guest renderer and SDO asset hashes match. 187 tests, strict Clippy,
  release build, explicit timing probe and architecture 6/6 passed.
- Next: owner review of full-disc size progression, photographic Sun and single
  continuous viewing arcs. Gate 6.57 remains open. No push or closure.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload skill and
  authoritative checkpoint after context shifts.

## Context orbit refinement
- Owner requests no flares, no Earth–Moon telephoto cutaway, and continuous
  subject-centered orbits until Sun and system companions have come into view.
  Preserve full-disc framing and starfield. Rename distance to Target Altitude;
  show small nonzero impulse speeds rather than rounding to Full stop.
- Implementing and validating three-date visibility, monotonic arcs, clear paths,
  joins, HUD precision and render cost; then redeploy retained Rocky for review.
  Gate 6.57 remains open, no push or closure.

## Context orbit verification
- Removed solar prominence drawing and the Earth–Moon zoom cutaway. Cached,
  dated orbit plans choose a continuous direction that reveals companions and
  finishes with the Sun in view. Full-disc framing and fixed field of view remain.
  Real parent eclipses retain occlusion and finish available context without
  a futile lap. HUD now says Target Altitude and resolves tiny impulse speeds.
- New viewing angles exposed two departure regressions; restored visible initial
  clearance and sufficient carried speed into short-hop cruise. Existing tests
  retain their speed, continuity and collision thresholds.
- Rocky: 186 tests passed (two manual probes ignored), strict Clippy and release
  build passed. Three-date tests cover available Sun/companion visibility,
  genuine eclipse exceptions, centered monotonic orbits, constant Earth FOV,
  clearance, heading and velocity joins. Native frames inspected: no flares,
  continuous Earth stars, Sun at the edge after context, precise low-speed HUD.
- Explicit 1280x800 route timing probe passed: sampled Sun mean 19.6 ms/p95
  19.8 ms; other sampled means 4.8–13.6 ms. Architecture 6/6, formatting and
  diff checks passed. Next: retained Rocky install and hash verification,
  then owner visual review. Gate 6.57 remains open, no push or closure.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Context orbit deployment
- Revision `9ae806c` installed in retained Rocky; OLM restarted active.
  Release and installed SHA-256 match:
  `72d097bf0e0d3ee9a74ff34fb7e04441285285485f0967492f51031b385f0626`.
  Host/guest renderer source hashes match. 186 tests, strict Clippy, release,
  bounded timing, architecture and formatting checks passed.
- Next: owner visual review of continuous Sun/moon context, no flare/cutaway,
  Target Altitude and precise impulse speeds. Gate 6.57 remains open.
  No push or closure. Reload active HDAE skill and records after context shifts.

## UTC Earth and steady target readout
- Owner requests Earth aligned to actual time of day, fixed arrival Target
  Altitude, two-decimal impulse, and a shorter arrival-to-orbit pause.
- Implement UTC sidereal orientation and correct ecliptic/equatorial Earth tilt;
  show planned surface altitude, use <0.01 for moving below rounding precision,
  and bound orbit acceleration/braking to one second. Validate dated orientation,
  seasonal lighting, constant target HUD, smooth immediate orbit and route joins.
  Then deploy retained Rocky for owner review. Gate remains open.

## UTC Earth and target HUD verification
- Earth now uses UTC-based Greenwich mean sidereal rotation, advancing in real
  time from the loop epoch, and corrected ecliptic-to-equatorial obliquity.
  GMST substitutes UTC for UT1 and omits precession/nutation refinements; this
  remains a visual approximation, not a precision navigation model.
- Target Altitude is the planned viewing altitude and stays constant through
  approach and orbit. Impulse uses two decimals, <0.01 for tiny motion, Full stop
  only for effectively zero speed. Orbit acceleration/braking lasts one second
  instead of being stretched over the whole viewing period.
- Rocky: 188 tests, strict Clippy and release build passed. New checks cover
  J2000 sidereal reference, Greenwich noon/midnight, real-time spin rate, solstice
  illumination, constant target altitude and prompt smooth orbit speed. Existing
  three-date visibility, clearance and route continuity checks pass. Architecture
  6/6, formatting/diff and native frame inspection passed.
- Next: retained Rocky installation and hash comparison, then owner visual review.
  Gate 6.57 remains open; no push or closure. Reload active HDAE skill and records
  after context shifts.

## UTC Earth and target HUD deployment
- Revision `64dbf2b` installed in retained Rocky; OLM restarted active.
  Release/installed SHA-256 matches
  `599d1d26be653e9422676eeef35534609f2eeae639547c3ed629dafe9b4d748b`;
  both renderer and ephemeris source hashes match host/guest. 188 tests,
  strict Clippy, release, architecture and formatting checks passed.
- Next: owner visual review of UTC Earth orientation, steady Target Altitude,
  two-decimal impulse and earlier orbit motion. Gate remains open; no push or
  closure. Reload active HDAE skill and records after context shifts.

## Earth–Moon circles and major moons (in progress)
- Owner approved full Earth and Moon viewing circles, followed by a shared
  elliptical orbit in the orbital plane with brief overlap allowed. Extend the
  tour as needed and minimize stationary pauses. Preserve the existing sky.
- Verify Earth obliquity, add photographic major moons and parent-focused moon
  viewing, and validate route clearance, continuous movement, framing and cost.
- Next: implement and test the expanded catalog and camera route, then deploy
  the retained Rocky VM for owner review. No push or gate closure.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload it and the
  authoritative HDAE records after context shifts.

## Major-moon route verification in progress
- Earth obliquity regression confirms 23.43928 degrees with no doubled tilt.
  Earth and Moon each have a 90-second full circle, followed by an 80-second
  shared in-plane ellipse with smooth connecting paths and unchanged sky/FOV.
- Catalog contains 20 moons. Ten receive close visits: Moon, Io, Europa,
  Ganymede, Callisto, Enceladus, Rhea, Titan (explicit infrared view), Iapetus,
  and Triton. Uranus's five major moons retain visibility-based labels, but
  close visits are omitted by explicit owner decision due to poor imagery.
  Phobos/Deimos and smaller Saturn moons remain context objects.
- Route lasts 1338 seconds (22m18s). No stationary planet/moon viewing holds;
  short bounded ramps preserve smooth motion. Parent-first moon passes also
  include a lit hemisphere. The shared Earth/Moon ellipse allows real overlap.
- Asset commit `b551f5d`; all maps are bundled, credited spacecraft mosaics.
  Titan's map is real Cassini near-infrared, not a visible-light photograph.
  Other satellite phases remain illustrative; only Earth's Moon has the dated
  perturbation model. Coverage limitations remain documented in solar credits.
- Host production-module suite: 58 passed, 1 manual timing probe ignored.
  Architecture contract: 6 passed. Native frames inspected. Final Rocky suite,
  strict Clippy, release build and timing probe are next, then install/hash-check
  in the retained VM. Gate 6.57 stays open for owner visual review; no push.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload skill and
  authoritative HDAE files after context shifts.

## Major-moon route verified
- Rocky: 191 automated compositor tests passed; two manual probes excluded from
  the normal run. Strict Clippy and release build passed. Explicit route timing
  probe passed at 1280x800: Sun mean 21.6 ms/p95 22.0 ms, other sampled means
  5.2–14.4 ms. These are render costs, not end-to-end frame-rate guarantees.
- Host production-module tests: 58 passed. Architecture: 6 passed. Formatting
  and diff checks pass. Native Earth/Moon, joint ellipse and new moon frames
  inspected. Three-date tests cover full circles, shared framing, real-distance
  catalog, parent visibility, lit terrain, clearance, continuity and speed.
- Fixed a short-hop departure regression exposed by the expanded catalog.
  No stationary viewing holds were added. Sun/sky/exposure remain unchanged.
- Next: install and verify retained Rocky binary/source hashes, then owner
  visual review. Gate stays open; no push, merge or closure.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Major-moon route deployed
- Revision `20bfa6a` installed in retained Rocky; OLM restarted and remains active.
  Release, installed and running compositor hashes all match:
  `7a2f25abee15a37ea047b2a720175d495082b4a4e3758b9ebdc63b4b156175e1`.
  Host/guest cosmic.rs, main.rs and solar_ephemeris.rs hashes match. Updated
  credits installed. Startup journal shows the new greeter without errors.
- 191 automated tests, strict Clippy, release build, explicit render timing,
  host renderer tests and architecture checks passed. Next: owner visual review
  of full Earth/Moon circles, shared in-plane ellipse and ten moon close visits.
  Gate 6.57 remains open. No push, merge, closure, or VM reboot.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload skill and
  authoritative records after a context shift.

## Spacecraft, Mimas and Earth rim follow-up
- Owner requests photorealistic ISS and Discovery One visits, a Mimas close
  visit, and a quieter Earth night-side blue rim. No other spacecraft added.
- Mimas uses the existing credited spacecraft mosaic. Night-side atmosphere
  follows sunlight without altering city lights or sky exposure. Verify route
  clearance/continuity, lit terrain, rendering and regression tests.
- Spacecraft geometry in the shared CPU renderer is awaiting owner direction;
  do not introduce an independent preview or runtime render path.
- Planned commits: Mimas/rim correction; spacecraft assets/rendering/route once
  aligned; retained Rocky verification and deployment. Gate stays open.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Mimas and night-side atmosphere verification
- Mimas close visit added after Saturn using its existing photographic mosaic;
  native frame inspection shows Herschel crater. Tour is now 1384 seconds.
- Earth outer atmosphere follows projected sunlight: night-side strength is 5%
  of the prior uniform rim. City lights and the galactic sky are unchanged.
- Host production-module tests: 59 passed, one manual probe ignored. Architecture
  6/6; formatting/diff checks pass. Native Earth and Mimas frames inspected.
- Rocky compositor suite: 192 passed, two manual probes ignored. Strict Clippy
  and release build passed; deployment is next.
- Spacecraft remain pending owner confirmation of detailed geometry support in
  the same CPU renderer. No substitute or unapproved additional craft added.

## Mimas and Earth rim deployed; spacecraft decision pending
- Installed revision `c731d8f` in retained Rocky and restarted OLM successfully.
  Release, installed and running compositor SHA-256:
  `79ead8bffe8a508e4424528e583f578c615f014dbff96ee35393f45dd7076f1a`.
  Host and guest renderer hashes match. Startup journal shows a clean greeter.
- Rocky: 192 tests, strict Clippy and release build passed. Host: 59 renderer
  tests and six architecture checks passed; native Earth/Mimas images inspected.
- Next: owner direction on detailed spacecraft geometry in the existing CPU
  renderer, then ISS and Discovery One asset/rendering/route work. These craft
  are not implemented or deployed. Hubble/Voyager/Cassini are suggestions only.
- Gate 6.57 remains open; no push, merge, closure or VM reboot. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.

## Spacecraft geometry and tighter visits approved
- Owner explicitly approves detailed ISS, Discovery One, Hubble and Voyager
  geometry in the existing CPU renderer. Cassini is excluded. Reuse camera,
  lighting, depth/occlusion, labels, asset loading and preview/output entrypoint.
- Remove Mercury's apparent stationary pause, retaining its viewing duration;
  replace complete moon circles with a brief parent-framing
  pass. Tighten the shared in-plane Earth/Moon ellipse for closer passes of both;
  brief overlap is allowed and the existing sky remains unchanged.
- Implement bounded bundled meshes/textures and deterministic camera/render
  tests. Inspect native close-up frames, profile CPU cost, run Rocky regression
  tests/Clippy/release, deploy and verify the running binary. Human visual review
  remains required. No push, merge or closure authorized.
- Planned commits: spacecraft asset preparation; geometry and route integration;
  verified deployment. Active skill `.agents/skills/hdae-development/SKILL.md`;
  reload after context shifts.

## Spacecraft and route integration checkpoint
- Asset commit `8bc0c29` bundles NASA ISS, Hubble and Voyager geometry/materials,
  with source URLs/checksums and attribution, plus original Discovery One tribute
  geometry labeled fictional. Spacecraft positions are illustrative, not dated
  telemetry. Cassini is excluded. No runtime downloads or new dependencies.
- Shared CPU scene now rasterizes bounded perspective-correct textured meshes;
  camera-relative coordinates preserve metre-scale craft precision at AU scales.
  Close Earth rays reuse the existing surface shader and cached camera geometry.
  Native spacecraft frames inspected; Earth texture detail remains limited at
  low orbit and Discovery is a modeled tribute, not a film-derived asset.
- Moon stops now take a shortest parent-framing arc, not a complete circle.
  Physical phases can leave the final portrait dark. Earth's full circle remains;
  shared ellipse passes within 40,000 km of both bodies and tracks the near body.
  Brief overlap is allowed; the distant companion can leave a close-pass frame.
  Same sky/FOV throughout. Tour is 22m14s including four spacecraft visits.
- Owner clarified Mercury's problem is an apparent stationary interval, not a
  long viewing pass. Its original timing is retained. Reproduced an over-eased
  arrival tail, then removed the double easing and reduced body-scale saturation.
  Three-epoch regression requires >0.1 Mercury radius movement per three seconds
  through the final approach and viewing interval. Short spacecraft targets keep
  stronger braking. Existing continuity/clearance thresholds remain intact.
- Host: 63 tests passed, one manual timing probe excluded; architecture 6/6,
  formatting and diff checks passed. Final Rocky verification/deployment pending.
  Gate remains open for visual review; no push, merge or closure.

## Spacecraft and continuous-approach deployment
- Renderer revision `3fef839`, credits `3d5258a`, and asset preparation `8bc0c29`
  installed in retained Rocky. OLM restarted active at 2026-12-23 17:05:14 UTC;
  clean greeter startup, running compositor PID 159452. Release, installed and
  running executable SHA-256 all match:
  `783b6922c797d7baee704259ba0f8b149227696d87f1b5262fea1edfd4590f9d`.
- Host/guest renderer, mesh module and every spacecraft asset hash match.
  Final Rocky suite: 196 passed, two manual probes excluded; strict Clippy and
  release passed. Explicit full-route CPU probe passed at 1280x800: ISS mean
  26.9 ms/p95 27.2 ms; Hubble mean 32.0 ms/p95 32.2 ms; Discovery mean 18.3 ms;
  Voyager mean 8.5 ms. Close Earth rendering is the main added cost. These are
  render costs, not a 60fps or end-to-end smoothness guarantee.
- Mercury keeps its original viewing duration; the over-eased approach stall
  is fixed. Four spacecraft visits, short parent-framing moon passes and the
  tighter Earth/Moon ellipse are available for owner review. Native frames
  inspected. No Cassini spacecraft, live spacecraft ephemerides or film assets.
- Next: owner visual review in the retained VM. Gate 6.57 remains open; no push,
  merge, closure or VM reboot. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.

## Earth close-pass detail revision
- Owner requests finer photographic Earth surface detail. Replace reduced 4K
  terrain with higher-resolution NASA Blue Marble imagery, retain finer clouds,
  and increase close-view sampling in the same CPU surface shader. Preserve
  camera paths, real scale, dated orientation, night lighting and quiet atmosphere.
- Verify texture detail, seam/filter behavior, native Earth/ISS/Hubble frames,
  bounded memory and CPU timing; run compositor tests, Clippy and release before
  installing in retained Rocky. Human visual review remains pending.

## Earth detail verified and deployed
- Revisions `05187b7` and `2e4ab7e`: NASA January Blue Marble terrain at
  16384x8192; original cloud/night layers at 8192x4096; exact Earth projection;
  near-Earth raster width 960 instead of 640. Four bounded shared-data CPU
  stripes handle close shading and one-time cloud preparation. Native ISS,
  Hubble and whole-Earth frames inspected: finer coastlines/terrain, unchanged
  paths and physical geometry. Cloud source detail remains finite at low orbit.
- Host: 64 module tests plus the new close-Earth deterministic/motion test
  passed, architecture 6/6, formatting and diff checks passed. Rocky: all 198
  tests passed (two manual probes excluded), strict Clippy and release passed.
  Tests ran with one test thread to bound simultaneous high-resolution fixtures.
- Explicit 1280x800 route timing passed. ISS Earth frame mean 33.2 ms/p95 35.6;
  Hubble mean 37.5 ms/p95 39.7. An earlier 1280-wide near-body raster cost
  40.4/44.0 ms mean, so 960 retains 2.25x the old pixels while limiting cost.
  Benchmark peak RSS 1,599,292 KiB. Jupiter/Discovery samples had transient
  85–100 ms means during this run, unlike prior unchanged-scene samples;
  no end-to-end frame-rate guarantee is claimed. Added textures increase memory.
- Installed in retained Rocky; OLM restarted active at 2026-12-23 17:17:28 UTC.
  Clean greeter startup; runtime PID 162231. Release/installed/running SHA-256:
  `008321c57b92d22b52aa52a6222081ea58cba00642727fcc2a1a214954517297`.
  Host/guest renderer and all three Earth asset hashes match. Credits installed.
- Next: owner visual review. Gate 6.57 remains open; no push, merge or closure.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Rapid cruise and visible approach revision
- Owner requests faster acceleration to high warp during visually empty travel,
  followed by a longer visible, progressive slowdown. Keep physical positions,
  actual-motion speed readout, smooth joins and existing viewing passes.
- Owner approves subtle speed-dependent tunnel-like bending near the sky edges.
  Apply one invertible distortion to Milky Way and stars; preserve the center,
  planetary geometry, labels, steady brightness and foreground occlusion. This
  is an artistic warp-inspired effect, not a verified prediction of FTL optics.
- Verify early peak speed, resolved-disc approach time, no Mercury pause,
  short-hop handoffs, route continuity/clearance, invertible sky registration,
  bounded edge displacement and native frames. Run Rocky tests/Clippy/release,
  install in the retained VM and stop for visual review. No push or closure.
- Planned commit: pacing and edge lensing with tests and deployment evidence.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Rapid cruise and edge lensing deployed
- Interplanetary flights now front-load acceleration, retaining nonzero launch
  velocity and smooth braking/arrival joins. Three fixed epochs peak in 1.4s
  for ordinary 20s flights and 2.7–2.8s for the 40s Sun/Mercury flight. Targets
  reach 6px diameter by 39–55% of flight time at 1280x800. Short six-second
  moon/craft hops retain their prior pacing. Viewing durations are unchanged.
- One invertible radial mapping bends both stars and Milky Way increasingly
  toward the edges with actual camera speed, bounded and smooth at light speed.
  Center, planetary geometry, labels and exposure remain stable. This is an
  owner-approved artistic tunnel effect, not physical FTL ray tracing.
- Initial aggressive curves regressed short-hop handoffs and Mercury's final
  no-pause check; adjusted long-flight clock and preserved short-hop pacing.
  Existing regression thresholds retained. Host: 67 passed/one manual probe
  excluded; architecture 6/6; native 1280x800 flight frames inspected, 6.6–9.8ms
  host render samples (not a VM frame-rate guarantee). Final Rocky: 200 passed,
  two manual probes excluded; strict Clippy and release passed. Formatting and
  diff checks passed. Added early-peak/visible-approach and sky registration tests.
- Installed and restarted OLM at 2026-12-23 17:38:50 UTC; active, clean greeter,
  running compositor PID 181077. Release/installed/running SHA-256 all match:
  `3cb7c62d4e6cf6cb17ce21deaa1c906d668c998c720668bbaa3ab2b3b1de8def`.
  Host/guest renderer hash matches. No VM reboot, push, merge or gate closure.
- Owner asks why Sun/Mercury is longer than farther legs. Explained that its
  fixed 40s allocation remains versus ordinary 20s, not distance-based timing;
  only the acceleration profile changed. Duration correction remains pending
  direction. Gate 6.57 stays open for visual review. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.

## Uniform planetary transfer timing approved
- Owner selects 20-second travel for all planets and faster moon transfers.
  Remove the special 40-second Sun/Mercury allocation; retain six-second moon
  and nearby craft transfers. Shift subsequent visits/finale earlier by 20s,
  preserving viewing passes, clearance turns, acceleration curve and sky lensing.
- Add timing/contiguous-schedule regression, rerun camera continuity, clearance,
  braking and rendering tests, then Rocky Clippy/release and retained-VM deploy.
  Gate 6.57 stays open for visual review; no push or closure. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.

## Uniform transfer timing deployed
- All planetary transfers use 20s, including Sun/Mercury. Moon and nearby
  spacecraft hops retain 6s. Shifted later visit/finale times by 20s while
  preserving viewing passes, turns, rapid acceleration and edge lensing.
  Full tour is now 21m54s. Added contiguous-schedule and duration assertions.
- Host camera/renderer checks passed after replacing stale absolute test times
  with visit-relative samples. Native 1280x800 Mercury approach inspected.
  Rocky exposed a wall-clock-dependent pixel comparison across tour resets;
  tests now inject a fixed epoch, while production still refreshes real UTC
  once per loop. Final Rocky: 201 tests passed, two manual probes excluded;
  strict Clippy, release build, formatting and diff checks passed.
- Installed in retained Rocky and restarted OLM active at 2026-12-23 17:45:26 UTC.
  Clean greeter, compositor PID 182417. Release/installed/running SHA-256 match:
  `6f071cbe3771aea7baab1282afd10b12a83d6b4b91c854bb60e0689e551236bf`.
  Host/guest renderer hashes match. No VM reboot, push, merge or closure.
- Next: owner visual review; Gate 6.57 remains open. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.

## Continuous spacecraft approaches and shared-body framing
- Owner requests perfectly smooth ISS/Hubble approaches (remove those close
  visits if smoothness cannot be achieved), no isolated dark-side viewing
  pauses, and both Earth/Moon bodies continuously visible on the shared ellipse.
- Owner explicitly approves tilting/elevating that ellipse; this supersedes
  the prior level path and permitted overlap. Preserve actual sizes/distances,
  shared background and projection, 20s planetary/6s moon transfers.
- Diagnose Earth sprite/viewport projection handoff, keep one existing
  perspective shader through spacecraft approaches; revise lunar parent offset
  and bridges, and frame the full elevated pair through its ellipse. Planet
  viewing endpoints must retain Sun context; moon endpoints retain parents.
- Verify camera joins/clearance, parent endpoint visibility, full paired-body
  visibility across frames/aspects/epochs, native spacecraft approach images and
  bounded render cost. Run host/Rocky regressions, Clippy and release, deploy
  retained VM, then stop for owner visual review. No push or gate closure.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Shared framing verified; close spacecraft visits superseded
- Native Earth/ISS and shared Earth/Moon frames inspected. Shared ellipse and
  bridges keep both complete discs unoccluded at three epochs and 4:3, 16:10,
  16:9; Sun/parent viewing endpoints and continuous camera joins pass. Host
  70 tests plus six architecture checks passed. Rocky 203 tests, strict Clippy
  and release passed. CPU probe completed; Earth viewing mean 9.1ms, ISS/Hubble
  36.1/39.9ms, with later system-wide timing variability; no frame-rate guarantee.
- Not deployed: owner now removes dedicated ISS/Hubble/Discovery close stops.
  Keep their geometry and parent-system presence labels in Earth/Jupiter passes;
  retain Voyager. Recompute schedule while preserving 20s planet/6s moon hops
  and viewing intervals. Revalidate final route before deployment.

## Spacecraft presence only, including Voyager
- Owner extends the no-close-stop direction to Voyager. Remove all four
  spacecraft visits while retaining their geometry and unobscured labels.
  ISS/Hubble/Discovery are marked during their parent-system passes even when
  unresolved; Voyager is marked when in view. No tight zoom or dedicated dwell.
- Preserve each retained body's viewing interval, 20s planet/6s moon transfer
  timing and shared Earth/Moon framing. End at Triton before the existing
  overhead finale; remove its obsolete Voyager turn/flight allocation. Tour
  becomes 18m56s. Revalidate final schedule, framing, labels and render path
  before installing. Earlier 203-test evidence predates this final route edit.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Visible spacecraft flybys approved
- Owner clarifies that ISS, Hubble, Discovery and Voyager must be visibly rendered
  as their real 3D meshes, not merely distant presence markers. Include brief
  moving passes without hovering, tightly framing or orbiting the spacecraft.
- Supersedes removal of spacecraft from the route. Use four-second lateral
  passes at about 12% screen height, with short velocity ramps; preserve planetary
  and moon viewing intervals and previously approved shared Earth/Moon framing.
- Verify all four meshes are resolved and unobscured during their actual routes,
  camera continuity/clearance and bounded pass time; inspect native frames, run
  host/Rocky regressions, deploy retained VM and stop for visual review.
- Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Spacecraft flybys verified on host
- All four encounters now make four-second lateral passes at approximately
  12% screen height, retaining real mesh geometry and labels. The pass uses
  0.2-second velocity ramps with no stationary viewing interval or orbit.
- Clearance around Earth uses Earth-centered arcs for spacecraft departures;
  the first craft-centered attempt cut inside the clearance boundary and was
  rejected by regression tests. Stable unit look directions avoid cancellation
  at Voyager's astronomical coordinates. Parent-framing checks remain mandatory
  for moons; spacecraft instead have visible-mesh and moving-pass checks.
- Host: 72 tests passed, one manual timing probe excluded; six architecture
  checks passed. Native ISS/Hubble/Discovery/Voyager frames inspected; actual
  mesh silhouettes and labels visible. Host frame samples 7.2–13.2 ms, not a
  Rocky frame-rate guarantee. Earth projection continuity, dated route clearance,
  shared Earth/Moon full framing and Sun/parent endpoint checks pass.
- Tour is 20m14s; ordinary planetary/moon intervals preserved. Planned signed
  commit: brief visible spacecraft flybys with route tests and deployment proof.
- Rocky tests/Clippy/release running; do not claim deployed yet. Gate stays open.

## Brief visible spacecraft flybys deployed
- ISS, Hubble, Discovery One and Voyager retain real 3D meshes and labels in
  four-second moving passes, at about 12% screen height, without a stationary
  viewing hold. Earth-centered spacecraft departures avoid clipping Earth.
- Host: 72 tests and six architecture checks passed. Rocky: 205 tests passed,
  two manual probes excluded; strict Clippy and release build passed. Formatting
  and diff checks passed. Native frames for all four encounters inspected.
- Installed and restarted OLM at 2026-12-23 18:23:26 UTC. Active, clean greeter;
  compositor PID 201984. Release/installed/running SHA-256 all match:
  `5bdc9cc668449c2fdb3a1e4bae449336bb4fc271714acee5c2c4c07f3103df00`.
  Host/guest renderer SHA-256 matches:
  `6ba831e71a6670c0fea36eb49c716a899896c7898546339acb035adaf2be77ad`.
- Includes prior verified Earth projection continuity, Sun/parent endpoint
  framing and elevated shared Earth/Moon ellipse. No VM reboot or remote push.
- Next: owner visual review of the passes; Gate 6.57 remains open. Active skill
  `.agents/skills/hdae-development/SKILL.md`; reload required after shifts.

## Companion labels wait for arrival
- Owner reports ISS/Hubble/Moon labels overlapping Earth during approach.
  Planet names remain visible, but their companions must wait until arrival.
- Separate label-system eligibility from the early navigation destination:
  enable moons/satellites only in the arrived system, retain them on local hops,
  and hide them when departing for another system. Camera and mesh paths unchanged.
- Add arrival/departure regression coverage, run compositor checks and deploy
  retained Rocky VM. Gate remains open for owner review.

- Host renderer/camera suite: 73 passed, one manual probe excluded. Native
  Earth-approach frame inspected: Earth remains labeled without companions.
  Unoptimized Rocky full-suite rendering was stopped due to excessive runtime;
  optimized full-suite validation is running instead. Do not claim debug passage.

## Arrival-only companion labels deployed
- Planet names remain visible in transit. Moon and planet-associated spacecraft
  labels activate only after arrival in their parent system, remain eligible on
  local hops, and hide on inter-system departure. Navigation targets no longer
  prematurely enable companion labels. Camera and geometry unchanged.
- Host 73 tests passed; optimized Rocky 206 tests passed, two manual probes
  excluded. Strict Clippy, release, formatting and diff checks passed. Native
  Earth-approach image confirms the companion-label cluster is absent.
- Installed/restarted OLM 2026-12-23 18:44:58 UTC; active, clean greeter; PID
  230284. Release/installed/running SHA-256:
  `ff648182c448af7d9206ad679d461fb86a09e3f65ed08af9328b3300d9152aa1`.
  Host/guest renderer SHA-256:
  `7427e1226a47529984154533ecb3fddb1ccbe734fb4f9c40e12ba065994eebd7`.
- Next: owner visual review. Gate 6.57 stays open; no VM reboot, push or closure.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after shifts.

## Subtle peripheral stellar motion
- Owner requests small moving stars only at screen edges, faster with travel
  speed, without streaks or trails. Add a bounded 144-point cue in the existing
  solar sky path, behind opaque bodies, leaving the central 64% untouched.
- Integrate a capped speed-dependent phase to avoid jumps during acceleration;
  fade point births/exits. Preserve fixed background exposure and existing lensing.
- Verify edge bounds, velocity scaling, stationary behavior and phase continuity;
  render motion samples, run regressions, deploy retained VM for visual review.

- Host full regression suite passed 74 tests (one manual probe excluded), then
  both peripheral-motion tests passed after adding the pixel-level assertion.
  Center pixels remain untouched; edge pixels change over time; speed changes
  do not reposition the phase. Native travel frames inspected, 7.0–7.3 ms host
  samples (not a VM frame-rate guarantee). Rocky full validation is running.

## Peripheral stellar motion deployed
- Added restrained outward-moving star points only at screen edges. Motion
  scales with actual superluminal travel speed and is capped; integrated phase
  avoids acceleration jumps. Points fade at entry/exit with no trails or lines.
  The center stays clear and foreground bodies occlude the cue normally.
- Rocky: 208 tests passed, two manual probes excluded; strict Clippy and release
  passed. Host regression/pixel-motion checks, native frames, formatting and diff
  checks passed. This remains a cinematic motion cue, not physical FTL optics.
- Installed/restarted OLM 2026-12-23 18:51:05 UTC; active, clean greeter, PID
  231112. Release/installed/running SHA-256 matches:
  `1eac9ec22cb9235c64abcd6f97ba442657bb950252e98152cc874f96b40090c2`.
  Host/guest renderer SHA-256 matches:
  `057e52d037d511a225c439f894e2a82c3238dd4a447f90f047d57404500a5081`.
- Next: owner visual review of motion strength. Gate 6.57 stays open; no push,
  merge or closure. Active skill `.agents/skills/hdae-development/SKILL.md`;
  reload required after context shifts.

## Remove spacecraft and isolate renderer failures
- Owner reports Earth flicker and a desktop exit near ISS. Remove ISS, Hubble,
  Discovery and Voyager from catalog, route and runtime mesh loading. Natural
  moons remain. Diagnose Earth sampling without discarding photographic assets.
- Renderer errors currently propagate through the compositor frame loop. A
  separate unprivileged renderer process is proposed; lock/input authority stays
  in compositor with a safe cover on renderer failure. Architecture confirmation
  requested asynchronously; do not implement the process change until answered.
- Available journal has no recorded panic, OOM, segfault or coredump for this
  report; do not claim a proven cause. Continue source-level failure analysis.

- Owner approved both removal and process isolation ("Do both!"). Implement one
  unprivileged child using the existing scene renderer for full-screen and tiles.
  Bounded shared pixels plus nonblocking request/reply; lock/input stay entirely
  in compositor. Failures retain a safe cover, stop retry storms and log cause.
  Bound memory, queue/cache sizes and renderer timeout; no new dependencies.

## Renderer isolation verified and deployed
- Removed ISS, Hubble, Discovery and Voyager from Solar Journey runtime data,
  routes, labels and mesh loading. Natural moons remain. Commit `e492dfa` also
  corrects Earth mip selection to the actual render resolution and adds limb
  filtering; original photographic textures remain. Host 70 tests passed (one
  manual probe excluded); native Earth frames at 200.0/200.1/200.2s inspected.
  Final flicker acceptance still requires owner motion review.
- One unprivileged renderer child serves full-screen and settings tiles. Requests
  and opaque frames are bounded; shared memory cannot shrink/grow; compositor
  input/lock/device descriptors do not cross exec. Memory is capped at 2 GiB.
  Initial loads have 20s per scene; subsequent frames have 2s. Failures retain
  an opaque frame/cover and stop retries until the view/session is reset.
- Rocky full compositor suite: 209 passed, two manual probes excluded before
  the added production integration probe. Final worker suite: seven passed,
  including all six real scenes, native child crash/abort, error, malformed reply,
  timeout, sealed memory and cached-frame retention. Solar cold load 2.60s,
  next sampled 1280x800 frame 9.18ms; this is not a sustained FPS guarantee.
  Strict Clippy, release build, formatting, diff and architecture 6/6 passed.
- Installed release and live compositor SHA-256 match:
  `4f11bc6f6629c5a49e2f986b6db9bb23cddc182bd76fc707b42172654234662b`.
  Live compositor PID 232943 survived child SIGABRT and a SIGSTOP hang. The
  latter was killed after its deadline; wake input opened the locked-session
  password form, and normal authentication restored the same desktop process.
  Original Never lock-delay preference restored after the immediate-lock test.
  Evidence: `/private/tmp/outpost-isolation-recovered.png`,
  `/private/tmp/outpost-isolation-locked.png`, guest `/tmp/isolation-worker-tests.log`.
- Available journal did not establish the original ISS crash cause. These tests
  establish renderer-failure containment, not immunity to kernel/driver failures
  or arbitrary compositor defects. Ordinary applications already run separately.
- Gate 6.57 remains open for owner review. No push, merge or closure. Active
  skill `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
  Next action: owner verifies spacecraft removal, Earth motion and preview/wake.

## Native planet detail and silhouette antialiasing
- Owner approved display-resolution body rendering and edge antialiasing. Remove
  close-layer 960/640 limits; increase projected-disc limit from 448 to 2048
  (enough for normal 4K framing). Keep texture mip filtering and process isolation.
- Use 4x4 silhouette coverage sampling, preserve opaque sharp interiors and
  photographic maps. Validate coverage/area, native Earth frames, CPU cost,
  full regression and isolated real renderer before retained-VM deployment.
- Gate remains open for owner visual acceptance; no push or closure.

- Completed: native-size close layers and projected discs up to 2048 pixels;
  4x4 silhouette sampling for both projection paths. Full photographic assets
  and mip filtering retained, with no blur over body interiors or starfield.
- Host: 70 regression tests plus two new coverage/area tests passed. Native
  Earth/Sun/Jupiter/Saturn frames inspected; sampled host frames 10–20ms.
  Rocky: 211 tests passed, strict Clippy and release passed. All six production
  worker scenes passed under the existing 2 GiB bound; warm Earth frame 17.37ms
  at 1280x800 (single sample, not a sustained frame-rate guarantee).
- Deployed to retained VM and restarted OLM. Release/installed/running SHA-256:
  `75f8974a1f54527918add0ec6c74641b50a229d1189f0076f607b32b358ef86c`.
  Evidence: `/private/tmp/outpost-cinematic/180.0.png`, guest
  `/tmp/quality-tests.log`, `/tmp/quality-worker.log`. Gate remains open for
  owner motion/quality review. No push or closure. Next: owner visual check.

## Closer shared Earth–Moon ellipse
- Owner requests a closer ellipse while keeping both full bodies in view. Use
  the landscape horizontal field (1.08 radians versus 0.76) and reduce the end
  offset from 40,000 to 20,000 km. Retain elevation, smooth pullback and angular
  midpoint tracking. No changes to sizes, distances or other routes.
- Verify full-disc visibility through the entire path and bridges across three
  dates and 4:3/16:10/16:9 outputs, closer endpoint/broadside bounds, regression
  and native frames; deploy for owner review. Gate stays open, no push/closure.

- Verified full-path visibility (including both bridges) across three dates and
  4:3, 16:10 and 16:9 framing. End passes are roughly 23–31k km above the nearby
  surface in the tested dates; broadside camera radius stays below 95% of the
  Earth–Moon separation. Native frames at 284/312/342s inspected.
- Rocky: 212 tests passed, three manual probes excluded; strict Clippy passed.
  Next: install the completed release and verify running binary; owner review
  remains required. Active skill .agents/skills/hdae-development/SKILL.md; reload
  after context shifts. No push or closure.

- Release deployed and OLM restarted successfully. Release, installed and running
  binary SHA-256 match `bc7d612e50a9d6f378ff7a7acf2989834beeabf6436f4d42541207da007738f8`.
  Next action: owner visual review of the tighter shared pass.

## Single Earth circle and fixed shared oval
- Owner rejected the extra Earth sweep and deformed shared orbit. Earth now
  makes exactly one revolution, without adding the context sweep. Shared motion
  uses fixed axes and constant elevation; remove angle-dependent radial fitting.
  Retain angular-midpoint camera aim and both full discs throughout the path.
- Remove Target Altitude and its unused helpers; bottom-right HUD is speed only.
- Verify ellipse equation/coplanarity/tangent continuity, exact Earth winding,
  full-path visibility across dates/aspects, route regressions and native frames.
  Deploy retained VM for owner review; gate remains open, no push or closure.

- Fixed oval dimensions selected with 35,000 km end offset, 0.90-separation
  transverse radius and constant 0.04-separation elevation. The earlier 30,000 km
  offset clipped the 4:3 margin and was rejected. Geometry now satisfies the
  ellipse equation and tangent-continuity checks without dynamic radial fitting.
- Host: 73 tests passed, one manual timing probe excluded. Exact single Earth
  winding and both full discs through the shared path/bridges pass across three
  dates and 4:3/16:10/16:9. Earth sees Sun context during its one lap instead
  of adding a context sweep at the end. Native frames show speed-only HUD.

- Rocky: 212 tests passed, three manual probes excluded. Strict Clippy and
  release build passed; host/guest source hashes match. Test-only navigation
  helpers are excluded from production after removing the altitude display.
- Deployed to the retained VM and restarted OLM. Release, installed and live
  executable SHA-256 match
  `d7573d18f81ecd2c8a6d492df8e46d104ac582a593f069d77052d1d127b96f3d`.
  Evidence: guest `/tmp/oval-tests.log`, `/tmp/oval-clippy.log`,
  `/tmp/oval-build.log`; native frames `/private/tmp/outpost-cinematic/284.0.png`,
  `312.0.png`, `342.0.png`. Gate remains open for owner motion review.
  Next action: owner verifies the single Earth circle and fixed shared oval.
  Active skill `.agents/skills/hdae-development/SKILL.md`; reload after context
  shifts. No push, merge or closure.

## Owner acceptance and PR delivery
The owner accepted the current result ("perfect for now") and authorized PR
submission. Final implementation supersedes historical intermediate directions:
six selectable scenes; rendering in the isolated unprivileged worker using the
same native renderer; compositor retains input/locking and safe fallback. Solar
Journey omits man-made spacecraft, uses one Earth circle and a fixed shared
Earth-Moon oval, and displays speed without Target Altitude.

Final evidence: 212 Rocky compositor tests passed (three manual probes excluded),
strict Clippy and release build passed, native framing/ellipse tests passed, and
the deployed executable matches the tested release. Earlier gate evidence covers
policy, persistence, wake/PAM, previews, reduced motion, transitions and failure
containment, including live worker abort/hang recovery. Sampled render timings
are not a guarantee of sustained presentation FPS. Owner visual review completes
the remaining checkpoint. Gate accepted; submit the branch for review, without
merging or closing GitHub items.
