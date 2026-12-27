# User experience optimization

## Goal and approved scope
General-purpose laptop hardware keys, clear desktop surroundings for sidebar
panels, and smoother Solar Journey at large resolutions. Owner approved a new
long-lived experience branch and rapid iterations. Hardware 192.168.0.151 is a
test system, never a device or resolution requirement.

## Non-goals
No new privileged broker, flight-path redesign, automatic hardware
deployment, or changes to lock protection. Later UX requests join only when authorized.

## Tasks and verification
- [x] Remove sidebar blur/dimming; preserve actual modal/lock covers. Verify
  scaled layout and popup dismissal regressions in compositor tests.
- [x] Implement standard hardware-key mapping through existing OS services and a global
  built-in shortcut recorder with persistent overrides, conflict checks, Clear
  and Restore Default (owner approved; no custom launch commands). Verify mapping,
  release/repeat behavior, unavailable devices and bounded command execution.
  Hardware actuation requires a live device; unsupported controls must be truthful.
- [x] Profile representative Solar frames, optimize the existing CPU path and
  owner-authorized optional GPU backend, compare pixels and timing at several
  sizes, preserve child isolation.
- [ ] Physical shortcut actuation and on-screen motion review on deployed hardware.
- [ ] Owner reviews behavior and motion; no automatic gate closure.

## Delivery
Working branch improve/user-experience, based on origin/main a15f242.
Signed commits by coherent change: sidebar surroundings, hardware controls,
Solar rendering. Owner now authorizes pushing improve/user-experience and opening its PR.
No merge or main-branch push authorization.

## Evidence and checkpoint
Sidebar removal: Rocky compositor release tests 215 passed, 4 existing ignored.
Solar baseline at 2880x1800, tour seconds 8/40/120/236/350/475/600/1100/1250:
mean ms 23.8/107.54/71.63/80.01/100.37/87.77/81.88/77.07/153.51.
Conservative bounds plus up to eight row workers: mean ms
29.21/88.13/51.60/49.71/66.16/55.22/50.54/46.68/96.03.
Production renderer protocol, 2 GiB address-space limit, seven frames per stop,
first frame excluded, offscreen on test host. No installed binary was changed.
This is an improvement, not 60 fps acceptance. Owner authorized optional GPU acceleration when CPU cannot meet the target,
with NVIDIA and AMD support and CPU fallback. Use capability detection; test
NVIDIA on the provided host and explicitly retain AMD hardware-validation limits.
Optional EGL/GLES backend implemented in the renderer child.
NVIDIA close-body photographic comparisons passed for Sun, Earth, Saturn,
Neptune and Moon, centered and off-center: mean channel error below 0.003/255,
zero pixels differing by more than 20/255. Initial close-body-only GPU mean
frames 31/43/39/36/36/41/36/39/54 ms at the original timestamps. Stage timing
identified the CPU starfield at 29 ms versus GPU body shading about 2 ms;
that same starfield was subsequently accelerated without changing its catalog.
Production CPU fallback passed in QEMU without hardware GL. Full compositor
regressions 221 passed, 6 ignored; strict Clippy passed before sky acceleration.
No installed hardware binary or session changed.
Shortcut model and UI implementation: host Platform 24+2 tests, Shell 51 tests
pass (2 display-dependent tests ignored); strict host Clippy passes. Rocky
compositor 220 pass/4 ignored; final hardware keys 4, policy 1, preference
round-trip 1 pass; strict compositor Clippy passes. Native GTK recorder interaction test passed on isolated headless Weston in the
Rocky build VM: Record, captured Super+F8, Save, Clear and Restore Default,
with exact control requests verified. Not deployed. No software
camera privacy switch is claimed; first editor contains supported built-ins only.
Active skill:
.agents/skills/hdae-development/SKILL.md; reload after context shifts.
Optional GPU feasibility: offscreen EGL/GLES 3.2 context created on NVIDIA
under the unchanged 2 GiB address-space cap (568 MiB virtual, 92 MiB resident
at initialization). No installed desktop changes. AMD remains untested.
## Final validation

Portable GLES 3 shaders cover photographic bodies, the existing sky/star catalog,
Saturn rings and their filtering. NVIDIA RTX Spark N1X hardware comparisons pass:
body mean channel error below 0.003/255; sky below 0.293/255; rings below
0.184/255. No compared pixels exceed each test's 20/30-channel-error threshold.
These use the original CPU reference, fixed camera/date inputs, and both sides
of Saturn's rings. The same EGL/GLES API is intended for Mesa AMD; AMD hardware
has not been tested and is not claimed validated.

Final Rocky release regression suite: 221 passed, 8 ignored; strict all-target
Clippy and formatting passed. Four hardware-only shader/profile tests passed
(the corrected ring comparison rerun separately). The production worker test
`screensaver_worker::tests::production_renderer_serves_all_scenes_and_survives_child_loss`
passed on NVIDIA with GPU enabled and in QEMU with software-GL rejection/CPU
fallback. Both rendered all six scenes, then killed and reaped the child.
No compositor authentication/input/device descriptors or lock authority were
given to the renderer. The 2 GiB address-space cap and no-new-privileges remain.

Reproduce on Linux with `python3 tools/benchmark-solar.py <candidate-binary>
--width 2880 --height 1800 --frames 32` from this gate, or use 3840x2160.
The production pixel protocol samples nine fixed tour timestamps with 28 warm
frames each after four warmups. Retained traces:
- [Native resolution](evidence/outpost-solar-native-final.jsonl): means
  8.31/11.87/7.23/7.82/8.56/7.73/7.97/8.11/17.90 ms; worst sample 22.95 ms.
- [4K](evidence/outpost-solar-4k-final.jsonl): means
  17.15/25.75/17.18/18.16/19.36/18.78/19.52/20.36/33.31 ms; worst sample 39.54 ms.
Peak virtual memory 2,052,956 / 2,071,644 KiB respectively, under 2 GiB.
Timings include synchronous pixel transfer, not display presentation. Ephemeris
uses the running date, so later runs can show different body arrangements.
Neither trace proves a complete-tour or sustained 60 fps result at 4K.

Failures found during development: unnecessary full Earth night-map uploads
exhausted GPU allocation under the cap, and CPU fallback's ray cache then failed
allocation. Uploads now start at the required mip and occur only for Earth;
the ray cache uses fallible reservation with direct-ray fallback. Final native
and 4K runs had no GPU fallback or allocation failure. The last ring-filtering
comparison caught an incomplete scratch-texture sampler; setting its single
level explicitly fixed it, verified by the rerun above.

Signed commits already recorded: fe5b28e (sidebar), aca015b (CPU bounds),
1aa45bb (built-in shortcuts). GPU implementation and evidence are a separate
coherent signed commit. No installed hardware binary or session changed.
Next: owner review and authorization for deployment/physical testing. Keep
this gate open; hardware actuation, AMD validation and visual acceptance remain.

## Approved continuation: desktop GPU composition
Owner explicitly approved GPU-backed desktop composition and hardware cursor on
this branch. Keep the same scene/layout, live Workspace framebuffer, CPU fallback,
and isolated screensaver child. Deployment of the RTX host belongs to another
agent; this work must not install or restart that machine.

Plan: factor shared drawing over Smithay renderers; retain Workspace textures on
the GPU and render into scanout-capable buffers; add optional hardware cursor
with software fallback; verify screenshots and seat recovery. No client protocol,
flight-path, visual design or policy redesign. Screensaver pixel IPC stays intact.

Verification: CPU regressions and strict Clippy; shared-scene CPU/GPU image
comparisons and timings where a hardware/virtual GPU is available; bounded
fallback and cursor geometry tests; VM input/lock/resume checks. Unsupported or
unavailable hardware validation is recorded, never implied by API support.
Signed commits: shared composition/backend, cursor and validation. Stop for owner
review with evidence; no push, merge or automatic gate closure.

### Desktop composition implementation and evidence
- Shared generic scene drawing now runs on Pixman or GLES. GBM buffers are
  allocated on the active display device; Workspace textures stay live on GPU.
  There is no per-frame output readback; screenshot capture is explicit.
- Initialization failure/software GL retains CPU composition. Runtime GPU render
  errors clear CPU scanout and invalidate every Workspace before CPU redraw.
  Existing page-flip recovery selects the active backend's framebuffer.
- Optional legacy KMS cursor plane handles Outpost-owned arrows/resize shapes;
  unchanged shape/position does no ioctl work. Client surfaces, unsupported sizes
  and ioctl failures use the existing software cursor. Pause hides the plane;
  resume invalidates its cached image. Capture composites the plane into pixels.
- The image comparison found two defects: an unnecessary readback row reversal,
  and existing solid-color helpers passing display scale as alpha. Both are
  corrected; the latter now has a regular fractional-scale regression test.
- Explicit offscreen test `desktop_gpu::tests::shared_scene_and_overview_match_cpu`
  passed on Rocky software Mesa at 100/150/200%: exact Workspace pixels, Overview
  mean RGB errors 0.1312/0.1806/0.1196 out of 255. At 150%, 0.71225% of pixels
  exceeded 12-channel error (filtering edges); other scales zero. Limits remain
  mean <1 and at most 1% above 12. This tests scene parity, not hardware speed.
- Dependency: existing pristine Smithay backend_gbm feature adds pinned gbm0.18
  and gbm-sys0.4; mesa-libgbm-devel declared for RPM and VM provisioning.
- Final Rocky release regressions: 222 passed, 9 ignored; the subsequently added
  fractional-opacity regression passed separately. Strict all-target Clippy,
  cargo fmt, git diff checks and provisioning shell syntax passed.
- Pending: GPU scanout, hardware cursor,
  seat recovery, screenshot and frame-pacing checks on real NVIDIA/AMD hardware.
  No installed desktop or session changed. RTX deployment remains with the
  owner's other agent. Gate remains partial/open for hardware and visual review.

Hardware review handoff (deployment by the owner's hardware agent):
1. Build/install the candidate through the normal RPM flow. Journal must report
   `GPU desktop composition enabled on display device`, or a truthful
   `desktop CPU fallback` reason. Check the active renderer belongs to that DRM
   output. Verify separately on NVIDIA and Mesa AMD.
2. Open changing clients in two Workspaces, enter Overview, switch repeatedly at
   100/150/200% scale; verify live content, geometry, translucent borders and
   clipped popups against the CPU scene. Record frame-time/input metrics.
3. Move the pointer over static content, then leave it idle. Check cursor-plane
   behavior and unchanged primary-frame counters where no hover content changes.
   Client cursor surfaces must remain visible through the software path.
4. Capture a screenshot; verify upright pixels and exactly one pointer. Preview
   screensavers, wake, lock/unlock, and suspend/resume; verify no stuck cursor or
   stale Workspace pixels and a responsive session after recovery.
5. Treat hardware scanout/import failure and any driver limitation as a failed
   hardware check, not as validation from the offscreen Mesa test.

Delivery: signed 120c9b1 isolates the fractional-opacity fix. The shared backend,
cursor integration, packaging and validation are one coherent following commit;
the cursor changes participate in the same output draw/capture/recovery refactor.
No push or installed-session mutation. Hardware validation remains required before
this continuation can pass; the code/test result is not a full gate pass.

### Solar motion pacing follow-up
Owner reports subtle Sun/starfield judder on RTX and approves investigation/fix
on this branch, with no deployment/restart (managed by another agent).
Read-only live check: installed/running RPM is 3fcd8c9179e0, not desktop GPU
commit 56c75ba. Solar child logs NVIDIA RTX Spark N1X GPU shading enabled.
Native scanout 2880x1800; five-second compositor sample: 163 submitted frames
(32.59/s), 3,504,125 us total draw time (21.50 ms/frame), 161/163 over 16 ms,
6/163 over 33 ms. Counters measure submitted frames, not unique Solar frames or
exact display intervals. Running executable matches installed path SHA256
5c5af37ee2e313a9750616a12ac6f072e5a0429b6d7c86981c2bd94a1a5d75b4.

Code inspection also found worker completion marked full-output urgency,
bypassing the animation cadence, and each draw restarted the timer. Fix within
the existing scheduler: completion is ordinary animation damage; deadlines stay
anchored to the scene start, skipping late slots rather than drifting/catching up.
Wake/lock/input urgency remains unchanged. No scene speed, camera, quality or
process-boundary changes. Verify deterministic jitter/late-frame cadence tests,
existing wake/reduced-motion/pacing tests and strict Clippy; hardware acceptance
requires the hardware agent deploying both desktop acceleration and this fix.

Follow-up validation: `rpm -V outpost` clean on RTX. Rocky targeted release tests:
12 screensaver/worker tests, 1 content pacing test, 5 lock/wake tests and 6
seat-recovery tests passed; one existing explicit production-worker test ignored.
Strict all-target Clippy, cargo fmt and git diff checks passed. No host files,
services or playback changed. This confirms the scheduler correction, not live
smoothness: deployment plus repeated Sun/starfield presentation measurements
and owner review remain required. The measured 32.59 fps is the old build only.

### RTX scanout import investigation
Owner authorizes direct test-host inspection after ad88c73 deployment reports
`EGLImage not supported`. The hardware agent recorded deployment separately.
Live journal confirms NVIDIA context creation succeeds, then importing the GBM
scanout as a renderbuffer fails (`Failed to bind Framebuffer`); CPU fallback is
active. Driver 620.85.02, RTX Spark N1X. Investigate allocation/modifier metadata
with an explicit render-node, offscreen-only probe, preserving the active display
and installed RPM. Verify any fix with native buffer import/render/readback,
CPU/GPU parity and strict Clippy. No restart/deployment is part of this follow-up.

Root-cause probe on RTX: implicit XR24/Invalid-modifier allocation reproduced
`Failed to bind Framebuffer`; explicit driver-renderable modifier
216172782120099860 imported and rendered successfully. NVIDIA advertised twelve
tiled render modifiers and no linear render target for XR24 in this display.
Production allocation now uses explicit modifiers plus RENDERING|SCANOUT, exports
the actual modifier, and registers KMS framebuffer with MODIFIERS. The same
helper is exercised by the final opt-in hardware regression. No patched Smithay
or driver-specific rendering path; CPU fallback remains for unavailable support.

Final validation on RTX: production `allocate_scanout` helper passed EGL import,
render, upright BGRA readback and KMS framebuffer registration/removal at
800x500, 2880x1800 and 3840x2160. Test explicitly opens card1 and never calls
set_master, set_crtc or page_flip. Initial unprivileged primary-node open was
permission denied while the greeter owns the seat; rerun with sudo passed in
0.38 seconds. Earlier render-node reproduction and shared-scene parity ran as gmk.
Parity: Workspace exact at 100/150/200%, Overview mean RGB error
0.1375/0.1959/0.1255 out of 255, within unchanged limits. Strict all-target
Clippy and ordinary fractional-opacity test passed in Rocky; format/diff checks
passed. Outpost Login Manager remained active, no installed binary or display
state changed. Real presentation/page-flipping and smoothness still require
hardware-agent deployment of this signed branch commit and owner review.
Reproduce allocation check using the release test executable with
`OUTPOST_DRM_PRIMARY_NODE=/dev/dri/card1 <test-executable>
desktop_gpu::tests::scanout_buffers_render_and_read_back --ignored --nocapture`
(with device access), and parity using `desktop_gpu::tests::shared_scene_and_overview_match_cpu`.

### Sun surface and post-GPU motion follow-up
Owner reports jumping during Sun approach/orbit despite successful GPU startup,
and supplies two screenshots showing severe central photographic stretching.
Live host runs db1f83a; journal confirms GPU desktop and Solar shading enabled.
Read-only five-second sample: 211 submitted frames (~42/s), 2,667,723 us draw
work (~12.64 ms/frame), 47 frames over 16 ms, none over 33 ms. These counters are
not unique Solar-frame or presentation-timestamp measurements.

Implemented in the same branch, no camera/route or resolution change:
- Request renderer work before scanout/presentation deferral; coalesce pending
  requests, cap production at approximately 60 Hz, preserve reduced-motion idle.
- Reuse one memory/texture upload identity, update only changed frames, clear
  it when leaving the cover. Size changes recreate the allocation safely.
- Derive the next presentation deadline from draw start instead of completion;
  drawing across a clock boundary no longer automatically skips another slot.
- Replace single flat Sun projection (which folds/stretches edge-on) with three
  world-fixed blended photographic projections. Use proper filtering levels in
  both shaders. Keep the credited photo and documented reconstruction limit.

Verification: Rocky release suite227 passed / 12 opt-in ignored, strict all-target
Clippy passed. Subsequent reduced-motion idle test and worker suite8 passed / 1 ignored
passed. Projection continuity, stable upload identity/new-frame damage/resize,
existing wake/lock, child failure and route regressions passed. RTX offscreen
Sun render/readback: 2880x1800 mean6.819 ms, 4K 10.174 ms (90 warm frames).
RTX upload benchmark including sample-vector preparation: recreate/reuse
6.504/5.281 ms native and 11.730/9.037 ms at 4K. These are isolated component
measurements, not live 60 fps proof. Eight Sun orbit views exported offscreen;
visual inspection removed the broad streaks, with projection orientations then
adjusted to reduce mirrored photographic detail at blend boundaries.

Final revised-orientation RTX rendering passed: native 7.743 ms / 4K 11.643 ms
per Sun frame including readback. This replaces the preliminary shader timing.

Remaining: hardware-agent deployment,
live frame-presentation/unique-frame timing and owner visual review. No installed
RPM, session restart, display mode, flight route, speed or resolution changed.
No push. Gate remains open.

Final visual inspection of opposite-side GPU views confirms no broad stretched
strips or sharp joins. PNGs retained locally in /tmp/outpost-sun-evidence-final;
reproduce with the opt-in sun_projection_gpu_evidence test. Final projection
continuity test and strict Clippy passed after orientation adjustment.

## Approved continuation: existing Settings review
Owner requests a complete review of Overview Settings and explicitly chooses
repair/polish of existing pages first. Stay on improve/user-experience. No new
Wi-Fi setup, timezone editor, privacy control, or other unimplemented feature.
No deployment/restart of RTX host; deployment remains with the hardware agent.

Plan and acceptance:
- Audit all twelve global pages against shared Workspace controls and ownership.
- Load packaged representative stills immediately for all six screensavers;
  generate them using the existing scene renderer, retain explicit live Preview.
- Keep GTK responsive during saves; acknowledge accepted values and restore
  rejected values with visible errors. Bound requests and avoid overlapping saves.
- Refresh existing audio/network controls after changes; coalesce slider writes.
- Validate navigation, gallery, policy-disabled controls, keyboard interaction,
  errors and layout at multiple logical sizes on isolated headless Weston.
- Run Shell/Tokens regression suites, strict Clippy and formatting. Record
  unavailable hardware/service checks explicitly. Stop for owner visual review.

Initial evidence: baseline native GTK page walk fails on an obsolete assertion
(counts all ToggleButtons rather than gallery tiles). Baseline About screenshot
is 1414px wide despite a requested 1000px dialog: hidden Stack pages impose width.
Gallery uses a runtime helper, leaving Pictures empty until generation completes.
Socket saves block GTK for up to two seconds; segmented choices ignore rejection.
Wi-Fi asks users to reopen for updated state; volume launches every slider tick.
Implementation/validation in progress; no acceptance or deployment claimed.

### Settings repair implementation and review
The page-by-page record and reproducible commands are in
[SETTINGS-REVIEW.md](../../../docs/SETTINGS-REVIEW.md). Six 640×360 stills are
embedded in Shell; Solar's opening transfer was rejected during visual review
and replaced with the Sun encounter at 30 seconds. No runtime gallery rendering.
Existing explicit Preview remains unchanged.

Shared preference controls now wait asynchronously for acknowledgement, restore
rejected values and display errors. Image import/removal also leaves GTK's event
loop. Audio coalesces slider movement, serializes operations and restores failed
changes; Wi-Fi refreshes after toggles. Shortcut lease/save operations are async.
Hidden Stack pages no longer expand the dialog, navigation width stays fixed,
long pages scroll independently, and selected cards/buttons use shared styling.
Screenshot review caught overlapping page crossfades; page changes are immediate.
Managed timing values show their exact effective value, including non-preset caps.
No missing feature was added; unavailable editors are explicitly identified.

Fresh verification in isolated Rocky VM:
- Shell regular suite: 51 passed, four opt-in GTK tests run explicitly below.
- Tokens: 31 passed; compositor preference regressions: six passed; Random pool
  and policy regressions: two passed. Strict Shell all-target Clippy passed.
- Native GTK delayed/rejected/accepted save and event-loop heartbeat test passed.
- Native shortcut capture/Save/Clear/Default test passed.
- Fake PipeWire/NetworkManager test passed: one write per volume burst, mute
  refresh, rejected-volume rollback, radio off/on without reopening.
- Twelve-page navigation/resource/layout walk passed at 800×600 and 1000×700,
  plus 2× display scale; screen-lock and shortcut bottom controls captured.
- Format, diff and test script syntax checks passed. Headless Weston reports
  missing drag cursor artwork; no GTK CSS parser warnings remain.

Screenshots are generated by tools/test-settings-ui.sh, using private runtime,
config, data, socket and fake system services. They are not proof of real hardware
actuation. Native visual review remains an owner checkpoint. No RTX host install,
restart, push, merge or gate closure. Managed 45-second/12-second timing caps
passed the native value/layout check. Final shortcut release disables the editor
until acknowledgement, preventing a subsequent Record from racing the old lease;
the capture/save/clear/default and delayed-save/system-service tests passed again.
Final screenshots inspected, including small-layout bottom controls and calendar
accent. Delivery: one coherent signed Settings repair commit with this checkpoint.
Owner visual acceptance and real hardware actuation remain pending.

## Settings scroll follow-up
Owner authorized fixing scroll-boundary flashing and disabling natural scrolling
for the macOS VM. Corrected the inverted libinput setting; macOS QEMU seeds the
editable guest preference disabled. Partition accumulated scanout damage before
rendering so translucent pixels are blended once. No upstream changes or
suppression of kinetic scrolling. Regression: 229 compositor tests pass,
13 ignored; strict release Clippy and QEMU harness pass. Offscreen physical-host
GPU test reproduces the raw-overlap brightness bug and verifies the fix exactly.
Physical installed session unchanged; live visual acceptance remains pending.
See docs/SETTINGS-REVIEW.md for reproduction and limits.

Local VM deployment: 26fdb72 RPM installed, rpm -V clean, OLM active with zero
restarts. Natural scrolling disabled in the user's persisted preferences. Old
session 301 retained deleted compositor/Shell executables across OLM restart;
explicitly terminated and cleaned that stale scope. Remaining live compositor
uses the installed path. This lifecycle issue requires separate follow-up; no
service lifecycle code changed here. Physical host not deployed.

## Global Settings controls follow-up
Owner requested Global Settings naming, a compact shortcut table with Set/reset,
Screen Saver naming plus display-sleep timeout, four configurable dwell hot corners
(default two seconds), and separate plugged-in/battery system-sleep timeouts.
Use Keyboard & Input for hot corners. Remain on improve/user-experience.
- Completed UI: visible naming and compact shortcut grid; clicking binding records
  and auto-saves, reset icon disabled at default, Escape cancels and Backspace clears.
- Owner resolved behavior: inhibitors apply only while the pointer stays in the
  corner; lock/saver activate once per visit. Wake never unlocks. System sleep
  defaults Never on AC/no battery and ten minutes on battery. Display sleep
  defaults thirty minutes on all power sources (supersedes the initial Never).
- Implemented persisted timing and four corner controls in Keyboard & Input;
  display timeout in Screen Saver and AC/battery suspend in Power. OS requests
  run on a bounded worker. Automatic suspend waits for locking, respects system
  inhibitors and reports denied/unavailable actions without repeated attempts.
  Display sleep uses connector DPMS and consumes wake input. Machine keybinding,
  power-action and required-lock policies remain enforced.
- Verification passed: defaults/persistence/bounds, power-source fixtures,
  dwell cancellation/rearming, temporary inhibition, held inputs, failed attempts,
  display timing and explicit saver activation. Native GTK page walk verifies
  controls and labels at compact/standard/2x sizes.
- No installed desktop changed. Hardware sleep/wake and owner visual acceptance
  remain pending. No gate closure or push.

Idle controls delivery: one coherent signed commit for the shared preference model,
compositor runtime and native controls. 235 compositor / 51 Shell / 27 Platform tests
pass; strict compositor and Shell Clippy pass. Final capability mapping regression
and GTK page walk pass with exact default/corner-label assertions. Compact Power
and Screen Saver screenshots inspected. Hardware DPMS/suspend remains not run;
gate remains open for owner review. No deployment, push or merge.

## Hardware sleep/wake validation and recovery fix
Owner authorized real hardware validation. Display sleep/wake passed; suspend
entered with a mapped lock screen, but transient DRM permission loss caused GPU
fallback/CPU restore failure and session exit. Implemented bounded retry preserving
GPU/session on transient DRM access errors. Seven resume scheduling tests and
strict Clippy pass. Hardware repeat required after deployment; gate remains open.
See [hardware evidence](evidence/hardware-sleep-wake.md). AC test timeout restored
to Never; display 30 minutes and battery 10 minutes retained. No push or merge.

## Lock-to-sleep transition
Owner confirmed deployed fb10ada preserved the locked session through suspend and
restored the Workspace after authentication. Owner then requested fade to black
before sleep. Added 600ms smooth fade after lock readiness; existing compositors
draw the same full-screen black overlay. Wait for black-frame presentation before
requesting suspend. Input cancels; failure clears the overlay; reduced motion
presents black without animation. Six idle tests and strict release Clippy pass.
Signed follow-up commit ready for deployment and human transition review.

## Approved matte desktop and panel continuity
Owner approved the smooth Ember-like matte mockup (no visible fiber/grain), shared
rail/sidebar materials, quieter Settings grouping and larger screensaver stills,
Workspace framing and persistent captions. Retain floating Overview actions: the
alternative action strip was only a comparison, not a selected replacement.
Owner also approved larger screen-aware panels, user resizing with remembered
sizes, Files folder/sort/selection/scroll restoration and Settings page/scroll
restoration across reopening and process restarts. Files and Workspace Settings
are scoped per Workspace; Global Settings is shared. Transient dialogs and
shortcut capture are not restored. Continue improve/user-experience; no deployment
or push implied. Preserve the one native styling/render/input path.

Planned coherent signed commits: (1) persistent panel navigation, (2) responsive
resizing and matte visual treatment. Verify state round trips, scope separation,
invalid/missing state fallback, compact/large bounds, and native GTK page walks
at compact/standard/HiDPI sizes. Capture final native screenshots for owner review.
Gate stays open; subjective visual acceptance remains with the owner.

### Matte implementation evidence
Implemented shared smooth matte surfaces, smaller Settings headings, grouped
controls, larger still previews, thin Workspace framing and persistent name/profile
captions. Floating Overview actions retained. Native panels use bounded sizes,
edge/corner dragging, saved preferences and monitor-geometry bounds. Resize stays
anchored to the existing rail/center position; it does not introduce free dragging.
Files no longer returns to Home on every open; restored paths still go through the
existing Workspace file service. Settings navigation is scoped and explicit links
still override the remembered page. No transient action is replayed.

Verification:
- Tokens: 32 tests pass, including compact/large sizing and shared-theme geometry.
- Core: 20 tests pass; Overview grid reserves room between captioned rows.
- Shell: 54 regular tests pass; 7 native tests are separately opt-in.
- Compositor: 237 release tests pass, 13 existing opt-in tests not run. Final
  caption-render test passes against immutable wallpaper pixels.
- Strict all-target Shell and release Compositor Clippy pass; format/diff checks pass.
- `tools/test-settings-ui.sh` passes on a private Rocky/Weston display: acknowledged
  settings saves, shortcut capture, mocked audio/network, reconstructed Settings
  page/scroll, Files folder/sort/selection/scroll, missing-folder fallback, cleared
  selection/sorting, resize persistence and interior-drag exclusion; all twelve
  Settings pages at 800x600, 1000x700, 2x scale and managed limits.
- Native screenshots inspected. Visual review corrected undersized stills and a
  low-contrast Files button inherited from GTK. Captures are reproducible at
  /tmp/outpost-matte-captures-final in the review VM; source/test build is isolated
  at /tmp/outpost-matte-review. No GTK warnings in the final page-walk log.

The initially planned split is delivered as one coherent signed UI commit because
panel layout, saved size, styling and their native validation are coupled. Production
VM/hardware install, real pointer-drag review in Outpost, and owner visual acceptance
remain pending. No deployment, push, merge or gate closure. Next: owner reviews the
screenshots/build and chooses deployment. Active skill remains
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

### Sidebar popup sizing regression
Owner reported rail buttons did not open panels after VM deployment. The live
Wayland trace reproduced a 722px minimum popup receiving a 720px configure, then
GTK destroying it before attaching a buffer. The inner viewport minimum excluded
CSS chrome and initially used guessed display bounds. Size requests now apply to
the complete surface and start from the advertised monitor size. Live Files popup
then remained mapped and attached a 1120x720 buffer. Owner confirmed Files, Settings
and bottom panels open normally. Owner additionally requested fixed-size bottom
status popups; these now have no resize gesture/cursor or saved custom size.

Verification: 54 regular Shell tests, strict all-target Clippy, full private Weston
Settings page walks and restoration/resize tests pass. Added a narrow-rail native
popup open/switch regression with a deliberately oversized saved height, CSS chrome
budget assertion, and a check that status panels have no resize gesture. Final
fixed-status regression also passes at 1280x800. Clean release Shell deployed to
the local VM; temporary automatic popup/protocol diagnostics removed from the
installed launcher. Compositor and session stayed running during the shell refresh.
No push, merge or gate closure.

### First Workspace root default
Owner requested root enabled in the automatically created first Workspace to avoid
surprising new users. Fresh preferences now set its Host Access root policy to
Allowed. Existing preference parsing remains conservative, including legacy files
without a root field; explicit saved restrictions are unchanged. Administrator
restrictions still intersect the requested policy before sealing. This permits
normal authenticated escalation; it does not grant sudo authorization.
The targeted release regression passes on Rocky: fresh default, serialized reload,
existing/legacy blocked profiles, and administrator root denial. Not deployed; no
existing Workspace policy changed.

### Six-item visual completeness audit
Owner supplied original recommendations and reported that the Overview action
strip was missed. The prior checkpoint treated the strip as mockup-only; owner
clarified it belongs in the implementation. The audit also found missing app
counts, the spatial Hot Corners layout, and incomplete rail/focus details.

| Original item | Result and evidence |
| --- | --- |
| Matte rail, edge, selected tab | Background palette retained; inset optical edge and raised active tab added. Smooth finish, no grain per later direction. Focus remains visible. |
| Workspace identity and depth | Existing live preview/contact shadow preserved; persistent caption now includes app count from existing resource samples. Cache redraws when count changes. |
| Overview action strip | Shared matte surface added behind existing targets; tinted from Overview background. Compact/standard/large rendering regression checks targets and untouched area above the footer. |
| Layered Settings | Existing smaller headings/grouped surfaces retained; four Hot Corners selectors now surround a display diagram using existing acknowledged widgets. Native test checks positions and compact width. |
| Larger saver previews | Already implemented and rechecked in compact, standard, 2x and managed page walks. |
| Unified Files | Existing matte palette and subdued separators retained; explicit keyboard row focus added. Native restoration and Files screenshots rechecked. |

Visual review additionally found dropdown foreground could inherit a dark platform
color; shared CSS now specifies the palette foreground. Native captures inspected:
`/tmp/matte-audit-captures/overview-footer-{640,1280,2560}.png`,
`interaction/hot-corners.png`, and the existing Settings/Files review captures.
Footer captures use the production compositor drawing function, not a design mockup;
Hot Corners is a native GTK fixture. Installed desktop was not replaced this pass.

Verification: Tokens 32, Shell 54 and Compositor 239 tests pass (9 native Shell tests
run through the isolated UI harness; 13 unrelated compositor opt-in tests skipped).
Strict all-target Shell and release Compositor Clippy pass. Native page walks and
state/resize/popup regressions pass with no GTK warnings. Format/diff checks pass.
Owner visual acceptance and deployment remain pending; no push/merge/gate closure.

### Unattended login display timeout
Login greeter now requests display sleep after five minutes without input, using
the existing DRM DPMS and input wake path. This is independent of authenticated
session preferences, hot corners and suspend timers; lock-screen behavior remains
unchanged. Held input prevents blanking. The wake event is consumed by the existing
input path. A failed DPMS request is logged once per idle interval, not retried in
a busy loop. Outputs must support DPMS; hardware login timeout validation remains
pending. Seven idle regression tests pass in the Linux VM, including timeout
boundary, held input, attempt suppression and activity rearming. Format/diff checks
pass. Not deployed.

### Global Settings zoom and Workspace wallpaper corrections
Owner requested transparent surroundings for Global Settings, centered/refitted
Settings after desktop zoom, immediate full Workspace wallpaper updates, and the
Overview background selection in Workspaces. Removed the GTK backdrop scrim.
Zoom now reconfigures native Settings windows and preferred fractional scale,
dismisses stale dropdown anchors, and refits the panel from logical surface layout
events without continuous frame polling. Preferred panel size remains saved.
Wallpaper replacement now schedules full logical Workspace damage as well as full
output damage, rebuilding the cached Workspace before presentation. Manual wallpaper
selection includes all bundled artwork, including the legacy Outpost Horizon image;
automatic initial Workspace selection still uses default-eligible artwork.

Verification: Shell 54, Compositor 240 and Tokens 32 tests pass; strict Shell and
Compositor Clippy pass. Native output-refit checks cover 640x360 through 1920x1080;
compositor root/child placement checks cover 640x360 through 3840x2160. Native
settings page walks and persistence/resize checks pass. Shared-catalog widget
assertion passes for every named background in both pickers. Hardware zoom/wallpaper confirmation and deployment
remain pending; installed VM unchanged.

### Narrower rail
Owner requested 10 fewer logical pixels before redeployment. Shared rail width
changed from 72 to 62; icon sizes, control targets and internal spacing unchanged.
32 Tokens tests and six Linux compositor rail/layout regressions pass. Not deployed.

### Overview footer hover and Search removal
Owner confirmed the summary page means Overview. Removed its nonfunctional
Search button, icon and hit target; centered New Workspace, Settings and Power.
Hover now draws a dark inset with an upper shadow and lower lip. Pointer entry,
exit and movement between footer targets explicitly invalidate output so hardware
cursor movement updates feedback without requiring unrelated scene damage.
The same shared footer geometry serves rendering and hit testing.

Verification: three Rocky release footer tests pass, including all action hit
targets, removed Search area, no screen-wide scrim and per-button recessed pixels
with unchanged pixels outside the target. Strict all-target Clippy, formatting
and diff checks pass. Inspected the 640x480 rendered preview; three controls fit
and the hovered Settings button is visibly inset. Preview retained in the test
VM at /home/outpost/footer-review/overview-footer-640.png; test and Clippy logs at
/home/outpost/footer-tests.log and /home/outpost/footer-clippy.log.
Not deployed; owner visual/hardware-pointer review remains pending. No push/merge.

### Login startup splash
Owner approved black startup, an alpha-based reveal/pulse usable with arbitrary
transparent PNGs, and at least one complete pulse even on fast boots. Implemented
in existing GTK greeter with presentation-clock timing: 400 ms fade-in, one 1 s
brightness pulse, 400 ms reveal. Login controls stay insensitive until the splash
finishes; lock mode bypasses it. Reduced motion substitutes a steady hold.
Optional /etc/outpost/login-logo.png preserves transparency/aspect ratio and
replaces the entire mark/caption; missing/invalid/oversized images fall back to
the existing native Outpost mark. The pre-greeter compositor now allocates an
opaque black workspace backdrop, preventing the observed random wallpaper flash.
No new renderer/dependency or external service. Planned single signed commit,
remaining on improve/user-experience; no deployment or push authorized this turn.
Seven Greeter unit tests and two compositor greeter tests pass. Native GTK
transparent-PNG loading, invalid/missing fallback, full-pulse hold and login release
pass. Strict all-target Greeter/Compositor Clippy passes. Inspected centered native
capture at /tmp/outpost-login-splash.png. Hardware boot review and deployment remain
pending; no lock-screen behavior changed.

### Login-to-desktop animation and fade
Owner requested gentle splash-to-login reveal and the same short animation after
successful login. Kept the existing 400 ms eased startup reveal. Successful login
now fades into the shared replaceable logo, plays one full pulse, fades the logo
out to opaque black, then hands off to a matching black desktop cover. The desktop
600 ms reveal begins after active rail buffers arrive, with an 8 s recovery bound.
Reduced motion uses steady logo timing and the existing short desktop fade. Lock
mode retains its prior transition. Manager delay and animation duration share
tokens (2.2 s animation plus 200 ms scheduling grace).

Found and fixed an existing handoff race: the greeter waited for EOF after the
acceptance line, but the manager closed the socket only after its fade budget.
Bounded line reading now delivers acceptance while the manager connection remains
open. A Unix socket-pair regression tests this without closing the writer.
Nine Greeter tests, the native incoming/outgoing lifecycle and transparent-PNG test,
243 compositor tests and 28 login-manager tests pass. Strict all-target Greeter, Compositor and Login Manager Clippy passes.
Not deployed; physical boot/login handoff review remains pending. No push/merge.

### Local VM deployment of 1236057
Owner requested deployment. Built release compositor, shell, greeter and login
manager from the current committed sources in the isolated VM build directory.
Installed all four with matching artifact checksums and restarted OLM. Active
Wayland greeter session 556 owns VT1; running manager/compositor/greeter checksums
match installed binaries. Previous binaries retained in
/var/tmp/outpost-before-1236057.QanPKv. This is a development binary deployment;
RPM metadata remains unchanged. Host build log /tmp/outpost-vm-deploy-1236057.log.
Visual login/desktop transition acceptance remains pending. No push or merge.

### Approved continuous branding handoff
Owner approved preserving the logo through both login and desktop transitions.
Keep the GTK branding widget as the only logo renderer. Transfer only that
widget's final opaque frame through a bounded, owner-checked PNG; no login form,
credentials, or Workspace capture crosses identities. OLM retains the old greeter
until the new Outpost compositor acknowledges a presented desktop frame, with a
10-second timeout. Prime the successor scanout and existing fade overlay with
the same image. Cold startup remains black and the GTK pulse reveals login.
Lock behavior is unchanged. Planned signed commit: continuous branding handoff.
Verify bounds/symlink/stale readiness rejection, native PNG lifecycle, image
geometry, compositor/manager regressions and the live VM transition. Human visual
acceptance remains required. This extends the current approved UX gate/branch.

Continuous handoff verification: compositor 244 tests passed (13 unrelated opt-in
cases ignored), Greeter 9 plus the native GTK lifecycle/image test passed, and
Login Manager 31 tests passed. Strict all-target Clippy passed for all three.
Native image /tmp/outpost-handoff-brand.png and the real UI-produced image
/tmp/outpost-live-handoff.png inspected: branding only, correct centering.

The first live test exposed logind rejecting simultaneous sessions on tty1.
Corrected by reserving a free VT, setting graphics mode before activation, and
explicitly activating both desktop and returning greeter sessions. Terminal mode
is restored by worker and manager guards; no free VT falls back to sequential
login. The earlier test's invalid loginctl verb was corrected against the installed
command help. Two subsequent keyboard-driven logins reached desktop presentation
before the retained greeter exited; final observed accepted/frame-ready/presented
times were 07:37:50/07:37:52/07:37:53 UTC in the VM journal. Session termination
recovered the login cycle; the return-VT correction was verified active on tty1.
Temporary logind debugging restored to info.

Development binaries deployed to the local VM, with rollback at
/var/tmp/outpost-before-continuous.km6BkT. Build/test logs on host:
/tmp/outpost-continuous-handoff-tests.log, /tmp/outpost-handoff-native-check.log,
/tmp/outpost-handoff-final-check.log and /tmp/outpost-continuous-final.log.
RPM metadata is unchanged. Hardware modeset/visual smoothness still needs owner
review; no claim that journal ordering alone proves flicker-free presentation.
No push, merge or gate closure.

### Overview footer press and release correction
Owner clarified that recessed styling belongs to a held click, not hover, and
actions must run on release. Existing shared hit geometry now drives a held
footer interaction: matching release activates once, release outside or over a
different control cancels, dragging back inside rearms. Releases are consumed
before native-panel forwarding; seat pause clears held state. Existing action
implementations remain unchanged apart from running after release.

Four targeted release tests pass: all action targets, press/release cancellation,
pressed raster bounds and matte footer/caption geometry. Strict all-target Clippy,
formatting and diff checks pass. Log: /tmp/outpost-footer-final-check.log on host.
No deployment or desktop restart while the owner tests login transitions. Native
pointer review remains pending. Footer is still compositor-drawn; owner asked
about GTK controls and a migration was explained but is not implemented here.
No push, merge or gate closure.

### GTK4 control consolidation — scope audit and proposed checkpoints
Owner requested that all standard interactive desktop controls use GTK4
primitives, removing duplicated widget drawing and input handling. Continue
improve/user-experience. Architecture/checkpoint alignment is pending; the audit
is complete, migration implementation has not started. Do not redeploy during
current owner login-transition testing.

Current native controls: Global and Workspace Settings, Files, Applications,
Search, rail/status panels, login and lock forms. Global Settings already uses
shared Shell widgets/CSS and authenticated compositor-spawned Wayland surfaces
(native_settings.rs); do not create another overlay protocol/rendering path.

Remaining custom control inventory in compositor main.rs:
- Overview footer: draw_overview_actions and FooterInteraction.
- Power dialog: create_overview_power_panel, OverviewInteraction and keyboard/input dispatch.
- Workspace creation: create_workspace_creation/isolation/capabilities, manual
  fields, option controls and wizard action hit testing.
- Workspace title editor: WorkspaceTitleEdit, custom caret/selection drawing,
  pointer-to-text positions and keyboard editing.
- Workspace context menu and close button/confirmation: custom Cairo controls
  and action rectangles.
- Notification toasts: compositor-drawn dismissal/expansion and click handling.

Proposed coherent implementation/checkpoint groups:
1. Generalize the existing authenticated native Overview surface host and migrate
   footer plus Power to GTK Button/actions using shared matte CSS. Present VM
   evidence for pointer release/cancel, Tab/Space/Enter/Escape, focus restoration,
   transparent input regions, resize/zoom and child failure recovery.
2. Migrate Workspace creation, rename, context menu and close/confirmation using
   Entry, Button, CheckButton/DropDown, Stack and PopoverMenu as appropriate.
   Keep compositor/supervisor policy, persistence and sealed-boundary authority;
   validate every request, including stale Workspace identities and denied policy.
   Verify UTF-8 selection/clipboard, wizard navigation, cancellation, close safety,
   responsive layout and unchanged saved configuration.
3. Migrate interactive notifications through the same native shell integration;
   preserve notification service semantics, timeouts and lock privacy. Remove
   obsolete custom render/hit/input implementations and their duplicate geometry.
   Audit existing GTK controls for nonstandard press handlers; retain only actual
   gestures (context menus, selection, resizing), never activate normal buttons
   from press callbacks. Run full affected suites, strict Clippy and native UI
   interaction/capture checks at compact, standard and HiDPI layouts.

GTK owns widgets, text editing, accessibility semantics and widget focus/input.
The compositor retains live Workspace composition, animations, window placement,
security and policy. No GTK replacement for the compositor or screensaver scene
renderer. Keep current appearance and behavior, with pressed styling on :active
rather than :hover. No legacy custom-widget fallback alongside migrated controls.
Use signed commits per coherent group. Proposed owner review after group 1 and
final review after groups 2–3; gate remains open. Existing a73d375 release-behavior
fix is tested but not deployed. No push, merge or deployment implied by this plan.

Owner approved the GTK4 migration and checkpoint plan. Group 1 (footer and Power)
is in progress; stop for review before groups 2–3. Continue the existing branch.


### GTK4 checkpoint 1 implementation
Footer and Power use standard GtkButton callbacks with shared matte CSS;
hover stays flat, pressed styling uses :active. Asynchronous actions retain visible
errors and compositor policy enforcement. The former native Settings surface host
is generalized as native_shell; one authenticated child owns footer, Power and
Settings. Geometry is bounded by logical output, modal input excludes footer,
Workspace transitions restore client focus, and failed children retry after two
seconds. Overview palette updates reuse the existing tint watcher. Closed Settings
monitors are cancelled for the persistent process. Removed obsolete custom footer
and Power drawing, hit testing and widget state; no parallel fallback.

Verification: compositor release suite 241 passed / 13 opt-in ignored; Shell 54
passed / 11 opt-in ignored. tools/test-overview-ui.sh uses private loopback Weston
and established GVnc with a disposable account, never the running session. Its real
pointer/keyboard test passes: flat hover, press without activation, release on a
different button/outside cancels, release inside emits once, native Space release,
Tab navigation, Escape close, and failed action feedback. Native footer minimum
fits 64px at 320/540 widths; footer and Power captures inspected. A private Weston
panel initially intercepted clicks after the footer became shorter; disabling
that test-only panel corrected the fixture. No product workaround was added.

Remaining review: installed Outpost end-to-end input/focus, zoom/resize and child
failure/restart require deployment after owner's login-transition review. Enter
activation has not received a dedicated real-input assertion. Private Weston
verification does not establish full compositor integration or visual acceptance.
Groups 2–3 remain untouched. No deployment, push, merge or gate closure.

Final verification: strict all-target release Clippy passes for compositor and
Shell. Existing tools/test-settings-ui.sh completes all 13 native tests/runs,
including compact/standard/HiDPI, managed settings, panel resizing and persistence.
Formatting, diff checks, shell syntax and Python compile pass (Python cache placed
in /tmp after macOS denied its default cache path). Private Weston instances were
stopped. Group 1 source is ready for review; integration/visual acceptance remains
pending as listed above. Signed commit: Migrate Overview footer and Power to GTK4.


### GTK4 checkpoint 1 local VM deployment
Owner explicitly requested deployment. Built release compositor and Shell from
b02e877 sources in /tmp/outpost-matte-review; source and artifact checksums match.
Installed via staged files and atomic rename, retained previous executable inodes
at /var/tmp/outpost-before-gtk4.cbx6QZ, and restarted outpost-login-manager.service.
New greeter compositor PID 569631 started; service active, NRestarts=0. Development
binary deployment only; RPM metadata unchanged. Build log:
/tmp/outpost-gtk-deploy-build.log. Owner login and visual/interaction review pending.
No migration beyond checkpoint 1, push, merge or gate closure.


### Native Workspace creation follow-up
Owner accepted the GTK footer/Power appearance and requested New Workspace and
subsidiary dialogs be migrated too. This implementation slice replaces the New
Workspace, Isolation/folder-share and Capabilities forms with GTK4 Entry,
CheckButton, Button, Stack and ScrolledWindow. Rename/context/close remain in the
previously planned next migration slice; no notification migration is included.
Retain authenticated native host and compositor policy/lifecycle authority. One
bounded, typed submission validates a per-dialog token, current destination,
profiles/root/network/capability ceilings and canonical folder shares before launch.
Acceptance: native text selection, page/back persistence, share add/remove, release
cancellation, asynchronous launch errors, stale token/policy rejection, responsive
compact/default forms, full affected suites and strict Clippy. Use the existing
branch and signed commit; review after this runnable wizard slice.


Owner clarified capability scope: expose only verified OS/container controls and
track missing backends separately. Root is now on Capabilities. The audit and
withheld controls are recorded in docs/WORKSPACE-CAPABILITIES.md; no new enforcement
backend is included. Private mount-namespace probes verify read-only account,
package and configuration paths, private devices and blocked privilege escalation.
The standalone persistent-storage control is withheld after a Host Access probe
found missing proc; its reproducer and limitation remain documented.

Owner requested profile radio choices become tiles. Use grouped GTK ToggleButtons
inside a wrapping FlowBox, with native release/focus behavior, icons, short text,
theme-colored selected borders and restrained matte backgrounds. No custom input
or rendering path. Default and compact screenshots are required for review.


Wizard evidence: Shell 55 passed / 12 opt-in ignored; native pointer/keyboard wizard
passed (11.98s), including actual tile click, UTF-8 selection, page persistence,
release cancellation, rejection/retry and Escape. Default 800x560 and compact
620x430 screenshots inspected; tiles wrap and compact page scrolls above fixed
footer actions. Strict Shell Clippy passes. Compositor suite 241 passed / 13 ignored;
latest typed submission test and strict compositor/Workspace Clippy pass. Workspace
suite 33 passed / 2 ignored, and six private-namespace OS probe cases pass. The
separate persistent-storage reproduction remains a documented failure, not a pass.
Source is ready for this slice's review; not installed in the running desktop.
Rename/context/close and notifications remain pending. No gate closure or push.


Footer follow-up: global button padding:0 made native Cancel/Create labels hug
their edges. Scoped dialog-action padding restores 16px horizontal label breathing
room, 12px button spacing and existing 20px window insets. Native wizard test
passes (12.68s), with explicit footer bounds at 800x560 and 620x430 and GTK minimum
size assertions for label padding. Updated screenshot inspected. No deployment.


Owner-requested VM deployment: 34039c5 compositor and Shell built in the isolated
VM source tree, source SHA256 manifest verified, installed artifact hashes matched.
Atomic replacement with rollback hardlinks at
/var/tmp/outpost-before-workspace-gtk.u6deu4. Login manager restart successful,
active/running, NRestarts=0; new greeter logged at 09:17:17 VM time. Development
binary deployment only; RPM metadata unchanged. Await owner installed UI review.


Capabilities visual follow-up: owner requested a table-like list with controls on
the right. Replaced creation capability/root checkboxes with GTK Switches, using
compact shared Settings rows: title/detail left, consistently aligned switch right.
Preserved policy sensitivity, hidden defaults and install/update coupling. Full
catalog fixture now included. Shell 55 tests passed; native wizard passed after
final spacing (12.83s), including right-column bounds, disabled policy control,
submission and page persistence. Strict Shell Clippy passed before final spacing;
format/diff checks pass. Full-list screenshot inspected. Not deployed; prior VM
build remains installed. No push, merge or gate closure.


Share-form visual follow-up: grouped each share into a matte card with a small
remove icon, host path plus GTK native folder chooser, optional destination and
right-aligned write-access Switch. Network uses the same Settings row; Add is now
a compact left-aligned action. Read-only default, administrator restrictions and
submission validation remain unchanged. Shell 55 tests and native wizard passed;
strict Clippy passed after callback style cleanup. Native checks cover typed share
submission and page persistence; interactive folder-chooser acceptance still needs
installed-session review. Screenshot inspected. Not deployed or pushed.


Owner-requested redeployment: dd49ef9 sources verified against VM SHA256 manifest;
release compositor/Shell installed atomically with matching artifact hashes and
rollback /var/tmp/outpost-before-share-polish.1E4fE5. Initial link exhausted disk;
removed only disposable target/debug caches, rebuilt successfully, 2.8GiB free.
Login manager active/running with zero restarts and new greeter at 09:27:49 VM time.
Await owner review. Development deployment, no RPM update/push/merge/gate closure.


Owner changed the share default: new shares enable Allow writing when administrator
policy permits it. Managed read-only policy still initializes the switch off and
insensitive; users may turn writing off for individual shares. This supersedes the
previous read-only default. Native wizard test now asserts the initial enabled
state and submits it without toggling. Installed VM remains the prior build.

Rail configuration follow-up approved: per-Workspace Left/Right/Top/Bottom and
thickness, with icons/click targets scaling proportionally. Preserve current left
62px default. Horizontal rail has main actions left and date at right. Update
model work area, scene/input geometry, native shell orientation, inward popups and
persistent settings together. Bounded logical thickness 48–96px. Verification:
four-edge geometry, preference persistence/validation, native orientation and
scaled controls, compositor/Shell tests and VM screenshots. Continue this branch;
stop for review before deployment. No separate rendering or input path.


Rail implementation evidence: shared domain rail geometry now drives work area,
scene, pointer offsets and software/GPU composition, with corrected trailing edges
and lock restoration. Preferences migrate to Left/62 and persist independently;
invalid edges/sizes reject. Native Settings offers edge selection and a debounced
48–96 logical-pixel slider. GTK rotates main/running/status containers, scales icons
and click targets, and places date at the far end. Owner clarified main popup
anchors: left/top → top-left, right → top-right, bottom → bottom-left above rail.
Inward placement and clamping reuse the existing popup path.

Verification: Core 21 tests pass including four-edge work area, scene/hit testing,
size range and lock restoration. Compositor full suite 242 pass / 13 ignored;
7 final rail tests pass after popup extraction. Shell 55 pass / 13 ignored.
Real GTK rail test passes all four edges at 48/62/96, asserting allocated thickness,
orientation, main/date ordering and rail-owned popup direction. Default top/right
screenshots inspected. Strict compositor and Shell Clippy pass. A first native
assertion accidentally included nested non-rail popovers; restricted it to the
actual rail panel classes, without product workaround. Formatting/diff checks pass.
Not deployed; installed-session pointer/popup and visual review remain pending.
No gate closure, push or merge.


Owner-requested rail deployment: 867c636 source manifest and installed compositor/
Shell artifact hashes verified. Atomic replacement, rollback retained at
/var/tmp/outpost-before-rail-settings.4ychpW. Login manager restarted active/running,
NRestarts=0. Includes writable-share default. Development binaries only; installed
visual/input/popup acceptance remains pending. No push, merge or gate closure.


### Top-rail popup regression
Owner reported that buttons stopped working after moving the rail to Top.
Live Wayland trace confirmed native GtkButton received press/release and requested
its popup; GTK immediately destroyed it after a 720px request was configured to
664px. Shell sizing reserved only a left rail; compositor correctly limited the
height using the top rail's work area. This was a sizing mismatch, not missing
GTK widgets or pointer hit testing.

Panel requests now use the actual configured edge/thickness before applying the
existing shared size limits. Refresh before opening and when rail settings change,
including already-open panels; preserve saved preferred dimensions and compact
non-resizable status panels. Global Settings sizing is unchanged.

Verification: Shell 55 tests pass; enhanced native GTK test opens Files, Settings
and Audio across four edges at 48/62/96 (28.14s). Compositor regression verifies
requests survive configuration unchanged across all four edges, three sizes and
800x600/1280x800/3840x2160 outputs, both workflow and status panels. Strict Shell
Clippy, formatting and diff checks pass. Tokens: 31/32 pass; the existing light
stylesheet geometry test also fails from unchanged HEAD compiled separately,
so it is an unrelated baseline failure and remains outside this fix.

Installed the verified Shell binary only, restarting the rail without logging out.
Source and installed artifact SHA256 match. Rollback:
/var/tmp/outpost-before-rail-popup.G5JGlK. Real kernel pointer clicks now open Files
and Settings on the running Top rail; screenshots /tmp/outpost-top-rail-fixed.png
and /tmp/outpost-top-settings-fixed.png inspected on host. Diagnostic tracing was
removed by restarting onto the normal installed executable. Temporarily paused
old orphan compositors were resumed; no old sessions were terminated.
Development binary deployment, RPM metadata unchanged. Owner review pending;
no push, merge or gate closure.


Weekday follow-up: owner accepted the top-rail popup fix, then requested weekday
above date/time. Added a localized abbreviated weekday using the existing local
clock refresh and date styling. Reduced proportional clock padding to fit three
lines at 48px without enlarging the rail. Shell 55 tests pass; native four-edge,
three-size check passes (25.67s), including label order and unclipped bounds.
Top-rail screenshot inspected. Source committed; running VM not redeployed for
this addition. No push/merge or gate closure.


### Smaller rail and uninterrupted size control
Owner selected 44–68 logical pixels with 56 centered as the default. Shared
bounds/default now drive Settings, preference loading and compositor validation.
Existing explicit sizes remain where supported; former sizes above 68 clamp to
68. Invalid stored values still fall back safely. Icons retain 24px main / 20px
status minima and grow in even-pixel steps, including running-window icons.

The rail slider previously saved after a 180ms pause even during a drag; the
shared request helper disabled the widget and rail changes resized its popup.
Observe native pointer/touch state without claiming the GTK gesture and defer
saving until release. Restore keyboard focus after acknowledgement. Keep existing
error feedback and accepted-value rollback. Button sizes account for rounded rail
padding exactly; remove surplus clock padding so the weekday/date/time fit 44px.

Final validation: Core 21 and Tokens 31 tests pass (known unrelated light
stylesheet geometry failure excluded); compositor 244 pass / 13 ignored. Shell
56 pass / 14 opt-in ignored. Real GTK drag reaches maximum after pausing with the
button held, produces no premature save, then saves once on release; Home/End
and rejected-save restoration pass. Strict Shell/compositor Clippy pass.
Native layout passes all four edges at 44/56/68 (26.50s), including popup opening
and unclipped weekday/date/time. Minimum/default top captures and minimum left
capture inspected. Native tests run separately because GTK requires one owning
main thread per process. Early checks caught minimum-size padding overflow and
keyboard focus loss; both are corrected and covered. No deployment, push, merge
or gate closure. Continue on improve/user-experience.


Owner-requested local VM deployment of 02499b1: all tracked crate sources matched
SHA256 manifest, then release compositor/Shell rebuilt and installed atomically.
Installed hashes match build artifacts. Rollback retained at
/var/tmp/outpost-before-rail-polish.dt07w5. Login manager active/running with zero
restarts; fresh greeter started at 10:33:51 VM time. Includes weekday addition.
Development binaries only, RPM metadata unchanged. Await owner installed-session
review; no push, merge or gate closure.


### Rapid rail shrink correction
Owner found intermittent clipping when quickly shrinking the rail. Reproduced
with Settings open: native GTK retained a 68px window after preferences changed
to 44px. Compositor configuration can precede GTK's reduced minimum. The previous
layout test masked this by explicitly setting the window size after every change.
Shell now reasserts the desired toplevel size from the monitor and rail preference
after changing widgets/styles. Removed the test-only size repair. A new regression
keeps Settings open while jumping 68→44→68→44→56→44 and asserts the current window
size and contained controls. It failed before the fix (68 versus 44), passes after
(2.71s); four-edge/three-size layout and popups also pass (23.41s). Shell56 and strict
Clippy pass. No changes to chosen range or readable icon minima.

201e9d0 Shell deployed with source/artifact hash verification; active rail restarted
without restarting compositor or logging out. Rollback:
/var/tmp/outpost-before-rail-resize.YYmWDD. Running executable matches installed
hash; live 44px capture inspected. Owner fast-drag acceptance remains pending.
No push/merge or gate closure.


### Three native rail size presets
Owner approved replacing the slider with Small (44), Medium (56, default), and
Large (68) after the 46/47px sharpness comparison. Reuse the existing GTK choice
row and save/rejection handling. Shared preference loading maps former slider
values to the nearest preset; compositor commands accept only those presets.
Removed obsolete slider gesture/debounce handling.

Verification: Shell 56 pass / 15 opt-in ignored; nine compositor rail tests pass;
Tokens 31 pass excluding the previously recorded unrelated stylesheet geometry
failure. Strict Shell/compositor Clippy and formatting pass. Native GTK choice
regression verifies initial Medium, activation on release, exact requests and
rejected-selection restoration (4.13s). Four-edge/three-size matrix verifies whole
logical-pixel icon origins, contained clock and working popups (23.38s); rapid
shrink with Settings open passes (2.88s). Selector capture inspected for layout;
isolated capture has no opaque themed backdrop. Fractional output scaling is not
newly verified. Coherent signed implementation commit; no deployment, push,
merge or gate closure. Next: owner review or requested VM deployment.


### Self-contained RPM rebuild and RTX deployment
Owner required a mock-buildable SRPM after the RTX host lacked libinput-devel
in its configured repositories. Packaging maintenance commit d0e695f explicitly
adds direct GLib resource-compiler, Cairo, SELinux and shell-tool build inputs;
isolates Cargo home/offline compilation; preserves commit Release in the
embedded spec; adds make srpm without desktop compilation. Runtime source
includes the approved bd45706 rail presets. Packaging staging/scriptlet checks
pass locally.

Clean mock 6.9 rebuild on AArch64 passed in 5m47s using the unmodified
rocky+epel-10-aarch64 configuration, with only _smp_build_ncpus=8 supplied.
All ten locked Cargo manifests compiled with --frozen; %check passed. Build
network namespace differed from the host, with an empty build-local Cargo home.
Rust/Cargo 1.97.1 and all native dependencies came from repositories. Plain
rocky-10-aarch64 correctly failed to resolve libseat-devel: EPEL is required;
CRB supplies libinput-devel. README records the corrected command. A transient
systemd attempt to launch mock was denied at EXEC; ordinary sudo mock worked
without changing SELinux or its policy.

Generated artifacts retain 0.1.gitd0e695f70337.el10 without a release macro.
Source/payload/architecture/setuid-mode verifier passed. Mock artifacts and logs
are retained at /home/gmk/outpost-enablement/outpost-mock-epel-d0e695f on RTX;
local RPMs are in the repository root (ignored), and logs are under
.cache/outpost-rpm/mock-d0e695f/.
Binary SHA256: 256ea264fcab4ed4d67500b978fe40538e6cd4738d355134626590ffc6bc6778
Mock SRPM SHA256: c5acb0fbe9f3853f996070c3b53fac1498e38885790b823a8b7e677ca958cd0f
Local and remote checksums match. Original source-only SRPM SHA256 was
7ec55e0142a643884df3e9ba02e573e5090677849363ed99f487ff43e9a48e14;
mock repacked it without changing its version/release.

DNF upgraded only Outpost. After notifying the owner, restarted OLM; observed
active/running, PID 25397, NRestarts=0. rpm -V outpost passed with no output.
Kernel remains 7.3.9-1.2.spark1.el10_clk.aarch64+clk7.3 and SELinux Enforcing.
Prior b710b7574c12 RPM remains in outpost-resume-rpms for rollback. SSH then
stopped responding during the final running-executable check; asked owner to
wake the laptop and confirm the login screen. That final process check and
physical login/rail review remain pending. No kernel/sleep configuration edits,
Git push, merge or gate closure.

Final check completed after SSH recovered: running login-manager PIDs 25397 and
25430, compositor 25454 and greeter 25519 SHA256 values all match installed RPM
file digests. A fresh SSH check confirms the same OLM MainPID active and zero
restarts. No cause established for transient SSH unresponsiveness; no sleep
fix was attempted. Deployment verification complete; physical review pending.


### Bottom default, horizontal clock and focused application glow
Owner requested bottom placement for new Workspaces, a less cramped horizontal
clock, and matching focused-window/icon feedback; selected soft tinted glow.
New and reused closed slots now start at Bottom/Medium. Saved explicit placement
is retained on reload. Top/bottom clocks use one line (weekday · date · time),
with the existing clock-format preference; side rails retain three lines.

The existing focused border already uses palette.focus. Publish focused state
through the existing window-state feed and use that exact token for a soft inset
GTK icon glow. Resolve focus directly from the callback surface to avoid keyboard
lock re-entry. Skip identical state writes and retain button objects for stable
window lists so focus updates do not interrupt gestures. No background sampling,
new renderer or continuous blur pass is introduced.

Evidence: Shell 56 tests, Tokens 32 (known unrelated stylesheet geometry failure
excluded), compositor 245 tests pass. Native four-edge/three-size clock/icon/popup
matrix passes (26.52s), rapid shrink with Settings open passes (4.53s), focus class
transfer/minimization/clearing and button identity regression passes (1.50s).
Bottom 44px clock capture inspected. Strict Shell Clippy passes. Final compositor
rail checks (10) and strict Clippy pass after the shared configuration refactor. Installed-session
focus appearance remains for owner review; no VM deployment, push or gate closure.

Owner additionally requested a divider between date/time and status icons. Added
one native GtkSeparator that rotates with the rail, keeping a compact fixed
length and centered alignment. Native matrix now asserts its orientation and
nonzero allocation alongside clock/icon containment. Final Shell 56, native matrix (25.24s), strict Shell Clippy and formatting pass.
Bottom 44px capture inspected with the divider visible. Signed commit on the
existing branch; installed VM unchanged.


### Native touchscreen routing — approved implementation
Owner confirmed native touch for taps, dragging and scrolling in applications,
rail panels and Overview, with lock-screen isolation, on improve/user-experience.
Advanced desktop gestures remain outside this pass. Reuse Smithay touch seat,
existing scene hit testing and transforms; do not emulate mouse input in clients.
Compositor-owned controls reuse existing action handling for a single-finger tap.
Verify device-local slot mapping, contact lifetime, cancellation, focus pinning,
wake consumption and no delivery to underlying applications while locked.
Planned signed commit: native routing plus deterministic tests and evidence.
Stop for physical host validation after automated tests; no automatic deployment,
push or gate closure.

Implementation and automated evidence: native touch seat and device-local slot
mapping, shared scene hit testing, GTK/client events, single-finger compositor
taps, serial/surface-validated window movement and resizing, and cancellation on
lock, view/geometry changes, surface removal, suspend and device loss. Wake
contacts remain suppressed until released; locked routing requires the locker
client identity and fails closed if either client is absent.

Rocky isolated build /tmp/outpost-matte-review, existing release target cache:
- cargo test --offline --release --manifest-path crates/outpost-compositor/Cargo.toml:
  251 passed, 13 ignored (35.79s).
- Final cargo test with touch::tests filter: six passed.
- Final cargo clippy --offline --release --all-targets with -D warnings: passed.
- Local cargo fmt --check and git diff --check: passed.

The first test exposed Smithay's sequence-wide first-surface grab; bookkeeping
now follows that contract. Cancellation after an already-delivered frame needs
the unchanged last positions resubmitted before cancel with pinned Smithay 0.7;
a regression proves cancellation reaches the client without an up/click, and
later motion/up cannot reactivate it. No upstream package changes.

Physical taps, GTK scrolling, window dragging, rail/Overview actions and
lock/wake journeys remain unverified on touchscreen hardware. Neither running
VM nor host was updated. Signed implementation commit on improve/user-experience;
no push, merge, deployment or gate closure. Next: requested deployment and owner
physical validation.

### Application display scaling correction
Owner requested removing the conflict between compositor zoom and application
scaling after live laptop inspection found zoom=150%, Firefox devPixelsPerPx=1.0
and compact density. Both compositor and private-workspace launcher wrote that
override. They now share explicit automatic display scale (-1.0) and normal
density (0) preferences; Firefox reads user.js on startup, replacing old saved
values without editing a running browser's prefs.js. Existing browser processes
need a restart after deployment. No GTK/Qt display-scale environment overrides
were found in application launch code. GTK text-scaling remains separate; its
Settings control is relabeled Application text size. No new toolkit or renderer.
Planned signed commit: inherit compositor scaling in both Firefox launch paths,
with regressions and clear Settings copy. Test in isolated Rocky tree; physical
100/150/200% comparison remains for subsequent deployment and visual review.

Evidence: Rocky compositor Firefox regression passed; workspace tests 51 passed,
2 ignored; strict all-target compositor/workspace Clippy passed. Formatting and
diff checks passed. A real Firefox headless startup in a disposable profile
seeded with devPixelsPerPx=1.0 and uidensity=1, using the actual shared defaults
extracted from source, exited 0 and rewrote both as built-in defaults. Existing
browser sessions were not touched. Physical display-scale comparison remains
pending; no deployment, push or gate closure.


### Requested RTX redeployment of d976bfa
Owner requested redeploying current improve/user-experience. Pinned clean HEAD
d976bfaaa77e26fe744065423dc870df92e889c4 (touchscreen routing, rail polish,
Firefox automatic display scaling). Source archive SHA256 matches locally/RTX:
2bf18c1c52c3bb8dd0d16e5db0ab3ca12797540a93b745ee8d5b9fc760016a69.
Source-only build succeeded under outpost-srpm-d976bfa.service. Clean mock build
in rocky+epel-10-aarch64 compiled all ten manifests and passed RPM %check.
SSH timed out during final packaging; final mock exit/artifacts unverified.
Nothing installed or restarted. RTX last verified on d0e695f and CIQ 7.3.

Next: after owner wakes/reconnects laptop, inspect
/home/gmk/outpost-enablement/outpost-mock-epel-d976bfa/{state.log,build.log},
verify resulting RPM/SRPM with tools/rpm/verify.sh, install, notify before OLM
restart, and verify running executable digests. Retain d0e695f RPM rollback.
Retrieve both artifacts and logs locally. Physical touch/scaling review remains
with owner. No kernel/sleep changes, push, merge or gate closure.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shifts.



### RTX d976bfa deployment completed
Owner woke the laptop; mock completed packaging with rpmbuild exit 0. All ten
manifests and %check passed, then source/payload/architecture/setuid verifier
passed. Both artifacts and build logs copied locally; local/remote SHA256 match:
- Binary: 0d29b18bf2746883bec9938e460b78690cb1b8a9aacd7f179381a0d0eddd2a28
- SRPM: ff4f0535c2a506421de7e85e3e7b7254af3e52ebc22283b2dd6b817715694add
Remote artifacts: /home/gmk/outpost-enablement/outpost-mock-epel-d976bfa/.
Local RPMs: repository root, ignored. Logs: .cache/outpost-rpm/mock-d976bfa/.
DNF upgraded only Outpost to 0.1.0-0.1.gitd976bfaaa77e.el10.aarch64.
Owner notified before OLM restart at 21:33:56 UTC; active/running, MainPID 41295,
NRestarts=0. Running OLM (41295/41327), compositor (41353), greeter (41421)
SHA256 match RPM digests. rpm -V returned clean. Kernel remains
7.3.9-1.2.spark1.el10_clk.aarch64+clk7.3, SELinux Enforcing. Previous d0e695f
RPM retained in outpost-mock-epel-d0e695f for rollback. No kernel/sleep changes.
Next: owner physical touchscreen and visual rail/scaling review. Gate remains
open; no push, merge or closure. This supersedes the SSH-blocked checkpoint.

### Stable login feedback layout
Owner requested the spinner and login errors below Sign In without moving the
button. The shared greeter form now reserves a 48px feedback row below the
button, keeps the spinner allocated and changes opacity instead of visibility.
Status text wraps to two lines. Authentication, retry and Escape use the same
reserved row; login and lock forms share the fix. Native GTK allocation regression
checks idle, spinner, denied, accepted and cleared states. Deployment is not part
of this change; signed commit and verification evidence follow.
Evidence: nine greeter tests passed; native GTK layout regression passed on
isolated headless Weston with production stylesheet (0.75s). It asserts identical
form/button allocations for idle, progress, denial, success and cleared states.
Strict all-target greeter Clippy, formatting, shell syntax and diff checks pass.
Xvfb was unavailable; reused the existing Weston harness with an optional filter.
No deployment, push or gate closure; visual review follows requested deployment.

### Running-window identification, focus, clock and audio feedback
Owner requests ungrouped rail window identification, distinct focused/inactive
borders, more clock space, and volume-level icons plus feedback. Confirmed hover
raise is immediate and presentation-only, undone on leave; click commits focus
and stacking. Confirmed both on-screen feedback and an audible tick.
Plan: shared scene preview state without stack/focus mutation; native GTK hover
controllers and existing title tooltips; neutral inactive borders with existing
bright focus token; clock padding/spacing; level-dependent standard symbolic audio
icons, immediate key/panel updates and bounded visible-rail external-state checks.
Reuse transient notification surface for two-second volume feedback and standard
freedesktop audio-volume-change sound. Never unmute to play feedback.
Validate core focus/stack/minimize lifecycle, native rail geometry, audio levels,
command handling and strict checks. Same branch, signed coherent commits; stop
for owner visual/hardware review without deployment or gate closure.

Evidence: core 23 tests pass, including restore/commit/minimized/disappearing
preview targets. The overlap fixture initially used automatic placement; corrected
it to set overlapping geometry explicitly before asserting front-to-back hits.
Shell 57 regular tests pass; native immediate enter/leave/click command sequence
passes (0.05s), four-edge/three-size rail geometry including clock containment
passes (23.30s), native published volume icon updates pass (1.22s). Final full
compositor suite: 251 passed, 13 ignored (21.94s). Strict compositor/Shell
all-target Clippy, formatting and diff checks pass.
Tick uses the installed freedesktop audio-volume-change.oga via display-independent
pw-play; RPM requires player and sound-theme. Audible hardware playback and owner
visual review remain pending. No deployment, push or gate closure.

### Live battery rail status
Owner requests a live battery status icon analogous to volume. Reuse the existing
Linux power-supply reader and native GTK button. Charge uses ten-percent symbolic
levels, charging adds a bolt, Full uses charged indication, no battery uses an
external-power icon, and read failure uses an unavailable icon. Tooltip includes
percentage and power status. Refresh on map/hover and every ten seconds while
mapped; weak ownership stops the timer after button destruction. No new service,
notifications, sounds or policy changes. Validate all charge levels/state mappings
and native icon updates through temporary sysfs fixtures, then signed commit.
No deployment or gate closure.
Evidence: Shell 58 regular tests pass, including all 0–100% charge/status
combinations. Native GTK sysfs-fixture test passes (0.19s): discharging, charging,
full, removal and unavailable data update the actual icon/tooltip. Strict
all-target Shell Clippy, formatting and diff checks pass. Standard charge and
fallback icon files verified installed. Physical battery transitions remain for
owner review after requested deployment; running VM/host unchanged.

## Interface release review and explicit Workspace Settings title

Owner requested the specific heading and a broad graphical review. Heading is
Workspace Settings; Global Settings unchanged. Native restoration test asserts
heading and visits all three Workspace destinations. Fresh Shell 58 tests,
13 Settings harness invocations, real-input Overview/wizard and 12 rail layouts
pass. [Review findings and incomplete coverage](evidence/interface-release-review.md)
remain separate from implementation authorization. QEMU could not be controlled
through desktop tooling; this is not a complete installed-session review or gate
acceptance. No deployment, push, release or closure.

## Peripheral battery selection and gesture follow-up

Owner reported a stylus/touchscreen battery (scope Device, 0%, Unknown) taking
precedence over BAT0. Shell read_battery_state accepted the first battery;
compositor idle power_source already excluded Device supplies. Shell now skips
Device scope before reading capacity/status, retaining scope-less system-driver
compatibility. Regression covers peripheral-only, incomplete peripheral, mixed
system/peripheral, missing system scope and absent system battery. No change to
multi-system-battery aggregation is claimed. Laptop SSH timed out; not deployed.

Owner also requested multitouch desktop gestures, including Overview. Device
scope and initial gesture mapping are pending explicit clarification. Existing
native application touch routing remains unchanged. Gesture implementation and
hardware acceptance have not occurred.

Battery verification: six direct system-status tests passed, Rocky Shell 59 passed
(19 display-dependent ignored), strict all-target Clippy, formatting and diff
checks passed. Log: VM /tmp/outpost-battery-scope-check.log. Signed commit on
improve/user-experience; no push or deployment.


### RTX deployment of dd9adb6
Deployed exact dd9adb64fedde678d683ae587e7c2c70c9ce3859 after owner request.
Source archive SHA256 local/remote:
07eb4dc2b73b65e3d9fe1fd6e9757dfe71cd351a722e881b304fbbb36681bb4d.
Clean rocky+epel-10-aarch64 mock build (_smp_build_ncpus=8) passed in 4m32s;
all ten targets, %check and artifact verifier passed. Temporary systemd-inhibit
sleep block covered only the mock command; absent after completion.
Live sysfs enumerated Device-scoped HID battery 0%/Unknown before BAT0
63%/Discharging, AC0 online=0. Standalone probe including the exact Shell
system_status.rs reader asserted its result equals BAT0; passed.

Artifacts: /home/gmk/outpost-enablement/outpost-mock-epel-dd9adb6/ on RTX.
Local RPMs in repository root (ignored), logs .cache/outpost-rpm/mock-dd9adb6/.
Matching local/remote SHA256:
- Binary: 5147b0f4f1558f1c1e653a728fb5c8710ca604719c48eb98d52c87eec5e7d550
- SRPM: f4183884f34a58014188d10ecd8dc1f6bde4e0abf0af3d465c22326a6823228f
DNF upgraded only Outpost to 0.1.0-0.1.gitdd9adb64fedd.el10.aarch64; newly
specified pw-play and freedesktop sound theme dependencies were already installed.
After restart notice OLM started at 22:26:50 UTC, active/running, MainPID 56150,
NRestarts=0. Running OLM 56150/56184, compositor 56211, greeter 56290 match RPM
SHA256 digests; rpm -V clean. CIQ 7.3.9-1.2.spark1 and SELinux Enforcing retained.
Prior d976bfa mock RPM retained for rollback. Physical UI acceptance pending;
gesture follow-up unchanged. No kernel/sleep configuration edits, push, merge
or gate closure.

## Trackpad Overview gestures

Owner approved trackpad only: three-finger up opens Overview; down returns to
current Workspace. No touchscreen gestures or configurable gesture editor in
this pass. Native libinput swipe events feed a bounded device-specific recognizer;
release commits the existing transition after a vertical threshold. Horizontal,
short, wrong-finger-count, cancelled and stale sequences do nothing. Return uses
the last active Workspace (first active if it was removed or none was visited).
Lock/wake/modal and input lifecycle guards discard pending navigation. Tests cover
recognition, release/one-shot semantics, rejection, device isolation, interruption
and removed Workspace fallback. Rocky verification recorded below. Physical
trackpad acceptance remains required; no deployment or gate closure authorized.

Trackpad verification: four focused tests pass. The first parallel full suite
was SIGKILLed by kernel OOM (confirmed in journal; 5,171,096 KiB anonymous RSS).
The final serial full compositor suite passes: 255 passed, 13 ignored, 94.97s;
strict all-target Clippy, formatting and diff checks pass. No hardware touchpad
acceptance is claimed. VM logs /tmp/outpost-trackpad-{check,final,serial}.log.
Signed implementation commit on improve/user-experience; no deployment or push.


## Four-frame login branding

Owner approved four transparent PNG crossfades during startup and post-login
only; no idle login animation. Bundled clockwise emphasis frames are exported
from the existing native mark, with a reproducible ignored GTK asset test.
GTK Stack owns crossfades; decoding occurs once before animation. Replacement
01.png–04.png in /etc/outpost/login-animation take precedence; invalid/incomplete
sets fall back to existing login-logo.png, then bundled assets. Existing per-PNG
size/dimension bounds remain. Reduced motion holds the first frame. Existing
1.8s startup and 2.2s departure, branding-only transfer and desktop fade remain.
Rocky: 10 regular greeter tests pass, isolated native test passes and observes
all frames, a running crossfade, login release and final handoff PNG. Strict
all-target Clippy, format/diff checks pass. Log /tmp/outpost-logo-sequence-check.log.
No deployment, push or visual acceptance claimed. Next: owner review after
requested deployment. Gate remains open.


## Slow login loop and window hover emphasis

Gate 6.593, improve/user-experience. Owner approved five-second idle login
crossfades with no pulse, half-second transition frames, and temporary rail
hover emphasis. Login uses the shared PNG Stack; lock remains unchanged, reduced
motion stops the loop, insensitive login pauses it. Startup is now 2.8s and the
shared greeter/OLM departure budget is 3.2s to complete a cycle before the exact
branding-only frame handoff. Window preview retains keyboard focus and saved
stack; other clients and their popups receive a 48% black shade, preview border
uses the focus palette, and the hovered icon uses the matching tinted glow.

Rocky compositor suite: 256 passed, 13 ignored (178.37s serial); greeter 10 passed,
3 ignored, plus isolated GTK test passed (12.43s), including five-second idle
progression and live reduced-motion stop. Two core preview contracts passed.
Strict all-target compositor/greeter Clippy and format/diff checks passed.
Tokens: 32 passed, one existing failure in appearance_variants_do_not_override_widget_geometry.
Reproduced unchanged HEAD with standalone rustc test in /tmp/outpost-tokens-baseline.rs;
no unrelated style changes made. VM logs /tmp/outpost-login-hover-{check,final,final-ui}.log.
Next: requested deployment and owner visual review. No deployment or push this
pass; installed VM remains 9b5bcd0. Active skill .agents/skills/hdae-development/SKILL.md;
reload after context shifts. Gate remains open.

## Neutral background palette correction

Gate 6.593. Owner reported Graphite Current turning green. Shared compositor
sampler discarded neutral pixels and returned the fixed green fallback. It now
retains neutral sample luminance and returns gray when no eligible chromatic
samples exist, including black/white artwork. Transparent/unreadable input still
uses fallback; RGB24 is treated as opaque. Overview/Global Settings and Workspace
updates both use this sampler; no separate palette path was added.
Three focused Rocky regressions passed: actual Graphite Current with neutral
light/dark surfaces/accent/focus, imported gray/black/white/transparent handling,
and colored bundled pixel sampling. Strict all-target Clippy and format/diff
checks passed. VM log /tmp/outpost-neutral-tint.log. No deployment or push.
Next: requested deployment and owner visual review in both Settings scopes.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Global Settings background selection and latency

Gate 6.593. Owner reported slow Settings opening and stale background selection,
and requested Aurora Fold as default/first. Global background page was using its
long-lived process launch environment; it now reads saved preferences first.
Workspace construction uses the same preference-first helper. Background tiles
previously decoded every full-size PNG on GTK's thread, including when restoring
the background page on open. Shared native Picture widgets now receive 288x162
aspect-preserving thumbnails from one decoding worker with a 64-entry metadata-
keyed cache. No parallel rendering path; wallpaper rendering itself is unchanged.
Aurora Fold leads both catalogs and is the new fresh-profile Overview default;
existing selections and random Workspace artwork remain preserved.

Rocky Shell 61 tests pass (20 display-dependent ignored), fresh-profile compositor
regression passes, strict Shell Clippy passes. Fourteen isolated native Settings
invocations pass, including saved Graphite selection, Aurora ordering and async
thumbnail delivery. Background page construction measured 118.7ms in that test;
this is not an end-to-end physical-host click latency claim. Logs on VM:
/tmp/outpost-settings-background-{check,native}.log. No deployment or push.
Next: requested deployment and owner review. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Login defaults and background-derived GTK palette

Gate 6.593, improve/user-experience. Login now defaults to Aurora Fold, matching
Global Settings, while saved choices and administrator locks remain authoritative.
Existing native GTK dropdowns and switches retain their behavior; the Settings
launcher now uses MenuButton with native popover ownership. Login controls derive
their palette from actual background pixels through the same bounded sampler as
the compositor. Selecting a login background refreshes the palette immediately.
Gray backgrounds stay neutral. Branding PNG artwork retains its supplied colors.
Existing authenticated preference persistence and branding-only handoff remain.

Rocky verification: greeter 11 tests passed (4 display-dependent ignored), login
manager 28 library and 3 binary tests passed, shared sampler and three compositor
palette regressions passed. Isolated native GTK Settings and animation handoff
tests passed. Strict all-target greeter/compositor Clippy passed. Logs:
/tmp/outpost-login-theme.log and /tmp/outpost-login-theme-native.log.
No deployment or push; VM remains on 9b5bcd0. Next: requested deployment and owner
visual review. Active skill .agents/skills/hdae-development/SKILL.md; reload after
context shifts. Gate remains open.

## First-run random login background

Gate 6.593. Owner requests a random abstract login background on first boot,
persisted until changed, followed by a clean-configuration VM test. Login manager
chooses uniformly from the eight generated abstract designs using OS randomness
and installs it through the existing validated atomic background persistence path
before starting the greeter. Existing saved backgrounds, explicit administrator
backgrounds and locks suppress initialization. Native login and Global Settings
background controls continue to change the saved selection.
Rocky login-manager tests: 28 library and 4 binary passed; strict all-target Clippy
passed. Log /tmp/outpost-login-first-run.log. Deployment requested; configuration
reset scope awaiting owner answer (all Outpost configuration or login only), with
backup planned before reset. Gate remains open. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Overview inherits first-boot artwork

Owner additionally requests new Overview profiles to use the same first-boot
login design. The root-owned initial-background record preserves the original
choice independently of subsequent login changes. Preferences load it only when
no user preferences exist; existing Overview choices remain unchanged. Rocky
login-manager 28 library and 4 binary tests and strict Clippy passed; focused
compositor new-profile/persistence regression passed. Log:
/tmp/outpost-initial-overview.log. Initial dad34c2 RPM deployment succeeded.
Owner confirmed resetting all Outpost configuration. Backup is stored in VM at
/var/tmp/outpost-before-first-boot-dad34c2.tar.gz; system, user and greeter settings
and caches were cleared, factory login configuration restored. Final combined
build deployment and clean-start persistence checks are next. Gate remains open.

## Clean VM first-boot verification

Combined build a22941f installed through make qemu-redeploy as
outpost-0.1.0-0.1.gita22941f5f6b4.el10.aarch64. RPM verification passed.
All identified Outpost system/user/greeter configuration and caches were backed
up to /var/tmp/outpost-before-first-boot-dad34c2.tar.gz in the VM and reset;
factory login-manager configuration restored. Final clean startup selected
violet-strata. Initial record, installed login PNG and catalog PNG match, and
fresh greeter Overview preferences contain overview-background=violet-strata.
Authenticated user's preferences remain absent, ready for first-login review.
A login-manager restart retained both the initial ID and exact PNG bytes without
another initialization event. Service active/running, NRestarts=0. Native display
capture /tmp/outpost-first-boot-a22941f.png shows Violet Strata and violet login
accents. VM is left at login for owner validation. No push; gate remains open.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Login selection and duplicate default correction

Gate 6.593. Removed the duplicate Default — Aurora Fold entry from native login
background choices and corrected catalog indexing. A valid unlocked background
selected on the login form now travels through the authenticated session
environment as OUTPOST_INITIAL_OVERVIEW_BACKGROUND. New preferences use that
selection before the machine's initial design; existing preferences remain
unchanged. Locked and unknown selections cannot seed an override. Login changes
still persist only after successful authentication; the initial machine record
is unchanged. Docs updated.
Rocky tests: login-manager 28 library + 5 binary, greeter 11 (4 native tests
ignored), and focused compositor profile/persistence test passed. Strict manager
Clippy passed. Log /tmp/outpost-login-selection.log. Not redeployed; running VM
remains a22941f. Next: deployment and first-sign-in owner validation. Gate open.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Remove Basin Grid artwork

Owner rejected the factory/industrial scene, visually confirmed as Basin Grid.
Removed its PNG, shared catalog entry, automatic Workspace selection entry,
compositor embedded asset and active design documentation. Packaging uses the
remaining PNG glob, so the asset is no longer installed. Existing saved references
are rejected by the normal background validator and use its existing fallback.
Focused token catalog/import regression passed; diff check clean. No deployment
or push. Gate 6.593 remains open; VM still runs a22941f. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.


## Requested RTX deployment of 7ebabaf — awaiting host
Owner requested latest branch deployment. Exact source archive prepared locally;
SSH timed out twice and owner asked to wake laptop. No transfer/build/install
yet. STATUS records pinned commit/archive and next action. Existing laptop
configuration must be retained; earlier clean-profile reset applied only to VM.


## RTX 7ebabaf deployment completed
Owner woke the laptop and requested continuation. Built exact
7ebabaf99ce15323e9574be08a87c0822f032db1 using clean rocky+epel-10-aarch64 mock,
_smp_build_ncpus=8; all ten manifests, %check and artifact verification passed.
Mock duration 4m45s. Temporary sleep inhibitor held only during build, then ended.
Archive SHA256 local/remote:
e88528addf3dc38ccd08b347a29e0a271852450cd5c082ffcc89960c9c576b95.
Matching RPM/SRPM SHA256:
- Binary: 084f8c2129c399e3fc84e0551217ccc17ccf6a6c82a409375d50ba415a2673e5
- SRPM: 3dff40b20c292aec837b954d35ec64c98fa6b3c5a55f6920ad36f0909a1f6af6
Remote results: /home/gmk/outpost-enablement/outpost-mock-epel-7ebabaf/.
Local ignored RPMs in repository root, logs .cache/outpost-rpm/mock-7ebabaf/.
DNF replaced only Outpost with 0.1.0-0.1.git7ebabaf99ce1.el10.aarch64; its
nonchronological hash release makes DNF call this a downgrade. Git ancestry
verified dd9adb6 precedes 7ebabaf. Prior dd9adb6 artifact retained for rollback.
After owner notice, OLM restarted at 01:00:50 UTC Dec 27, active/running,
MainPID 81663, NRestarts=0. Manager PIDs 81663/81693, compositor 81722 and greeter
81788 executable SHA256 match RPM digests. rpm -V clean; removed Basin Grid PNG
is absent. CIQ 7.3.9-1.2.spark1 and SELinux Enforcing retained. Laptop settings
were not reset. Concurrent uncommitted developer edits were excluded and untouched.
Physical gesture/artwork review pending. No push, merge or gate closure.

## Overview status icons and popovers

Owner approved transparent standalone battery/power, network, Bluetooth and
audio icons at Overview top right, with compact popovers and no enclosing box.
Added a non-modal native shell Status role with bounded top-right geometry;
existing modal input exclusion applies to both footer and status row. GTK status
buttons share existing battery/network/audio panel content and live battery/audio
icons. Popovers anchor below, dismiss on Overview exit and coordinate visibility.
Bluetooth adds adapter status and power toggle through bounded async bluetoothctl;
missing hardware/service is explicit, and packaging requires bluetoothctl.
No pairing or video UI. Transparent buttons have hover/active/focus feedback.
Rocky: 61 shell tests pass (21 ignored), 3 native-shell geometry tests pass,
strict Shell Clippy passes. Native pointer-driven four-popup test passed (4.68s).
An initial programmatic click test lacked popup-grab serials; corrected to the
existing native VNC pointer driver. Logs /tmp/outpost-overview-status.log and
/tmp/outpost-overview-status-native.log. Next: requested VM deployment and visual
review. Gate 6.593 remains open. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Overview status VM deployment

Build 7b03075 deployed to retained local VM through make qemu-redeploy:
outpost-0.1.0-0.1.git7b03075b18a6.el10.aarch64. RPM verification passed;
login-manager active/running with NRestarts=0, bluetoothctl installed. VM left
at login for owner visual review. User configuration preserved. Includes pending
login catalog/inheritance fixes and Basin Grid removal. First packaging attempt
failed from disk exhaustion during archive creation; removed only failed
build.JFgE1r and completed test target cache, retaining rollback RPMs. Retry with
9.8GB free succeeded. Log /tmp/outpost-vm-overview-status-deploy-retry.log.
Native pointer-driven popup and geometry checks passed before deployment;
physical Bluetooth operation and owner visual acceptance remain unverified.
No push; gate 6.593 remains open. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Consistent outline status icons

Owner reports thick Overview battery/Bluetooth/audio icons compared with Wi-Fi.
Cause: status updates selected filled system-theme icons, replacing the initial
Outpost outline artwork. Added bundled 24px precision-outline status SVGs with
Wi-Fi's 1.4px stroke for every volume/mute and battery/charging/full/missing/AC
state, plus Bluetooth. Updated shared rail/Overview state names and native test
expectations; Wi-Fi unchanged. Six standalone system-status tests pass; all
resource paths and SVG XML verified, diff check clean. Not deployed; installed
VM remains 7b03075. Gate 6.593 remains open. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Owner-directed sprint handoff

Owner ended the UX implementation sprint and requested branch publication as a
pull request. Working tree was clean at 64ec908; fetched origin/main and reviewed
the full branch scope (94 commits, 163 changed files before this handoff record).
Implementation sprint is complete at the owner's direction. Release acceptance
is separate: outstanding physical/device validation and the interface-release
review remain explicit follow-up work; this does not declare the full gate's
remaining acceptance checks passed. Gate stays open for that evidence.
Latest deployed VM build: 7b03075. Latest icon polish: 64ec908, tested with six
status tests and resource/SVG checks, not yet deployed. Earlier VM native popup,
geometry, GTK workflows and RPM verification evidence is recorded below.
No single full-suite rerun at the final branch head is claimed; no repository
GitHub Actions workflow is configured. No merge, main push, issue closure or
release is authorized. Next: publish improve/user-experience PR against main,
record its URL, and hand off for review. Active skill
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## PR publication

Published PR #27: https://github.com/gmkurtzer/outpost/pull/27
Branch improve/user-experience is pushed to origin, targeting main. PR is open
and ready for review; nothing merged. Owner-directed implementation sprint is
complete. Remaining release validation and undeployed icon polish are explicit
in the PR. Next action is PR review, not additional sprint implementation.
