# Continuous solar flight

## Approved scope
Owner approved head-on Sun viewing, one revolution plus the tangent departure
arc (less than two revolutions), steady orbit progression, and smooth moving
transfers. Aim toward the next destination before leaving the current arc.
The latest correction below supersedes the earlier Sun skim and daylight dwell
weighting; retain the coupled choice of tangent sides and gentle gliding/rolling.
PR #23 is merged (5dce788); work resumes separately on hdae/solar-flight.
Preserve photographic rendering, real ephemerides/sizes, natural-body catalog,
labels, peripheral motion and isolated renderer/lock/input boundaries.

## Plan and acceptance
1. Replace separate orbit/clearance/transfer easing with a single continuous
   camera path. Position and orientation must have continuous first derivatives;
   speed must not reset at encounter boundaries. Add deterministic tests.
2. Use daylight encounters and short moon flybys; validate clearance from all
   bodies/rings across dated scenes, Sun framing, finite orthonormal camera bases,
   system-scoped moon labels and prompt departure/gradual approach.
3. Run host renderer tests and Rocky compositor tests/Clippy, inspect native
   frames and motion samples, then deploy for owner visual review.

## Verification plan
- Route tests sample knots and whole loops across multiple dates: no jumps,
  nonzero encounter motion, finite camera, safe body/ring clearance.
- Render representative Sun, Earth/Moon and Saturn encounters with the existing
  CPU renderer; inspect motion clips for framing, gliding and rolls.
- Existing texture, antialiasing, labeling, ephemeris and isolation tests pass.
- Subjective flight quality needs owner review; numerical tests do not replace it.

## Decisions and limitations
The new approved moving flybys supersede old tests demanding separate moon
stops, full Earth circles, fixed planar camera and stop-to-stop timing. Replace
those trajectory-specific expectations with continuous-flight assertions; retain
rendering/physical-data/security checks. No new dependencies or renderer path.
Packaging is already merged; no additional packaging work belongs here.

## Delivery and review
Dedicated branch hdae/solar-flight from main; PR intended after owner review,
not yet authorized for push. Planned signed commits: route and deterministic
regressions; verified visual tuning and evidence. Stop for owner visual acceptance.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Evidence / remaining work
- Implemented in signed commit `53827c7`: one cached dated flight curve with
  shared velocities/accelerations, smoothed attitude, bank, collision detours,
  Sun horizon skim, 20-second planet transfers and moving 12-second moon passes.
  Loop is 768 seconds. No planet sizes, ephemerides, maps or renderer isolation changed.
- Route tests cover 15 dated clearance sweeps, boundary continuity, nonzero
  encounter motion, angular rate/acceleration, early departure acceleration,
  longer approach, destination framing and arrived-system moon labels.
- Initial tests caught parent intersections; planned detours now pass. Initial
  motion clip exposed an off-axis final approach; incoming-bearing arrivals and
  a new framing regression correct it. Night-side arrivals continue directly
  toward the lit side; at least 65% of encounter samples are well illuminated.
- Rocky compositor release suite: 186 passed, 2 manual probes excluded before
  adding the new review/timing probe. Strict Clippy passed. Logs on guest:
  `/tmp/solar-flight-final-tests.log`, `/tmp/solar-flight-final-clippy.log`.
- Host final release suite: 47 passed, one manual probe ignored. Strict Clippy passed.
- Final 30fps 40-second Sun-to-Mercury review clip:
  `/private/tmp/solar-flight/final-flight-preview.mp4`. Frame review confirms
  Mercury stays in view and grows along the approach without late recentering.
- Next: collect native frame timing, install via RPM in retained VM, verify
  running package identity, then owner motion review. No push or closure.

Native Rocky timing probe passed: 30 warm frames each at eight route positions,
1280x800. Medians 5.9-18.0ms, p95 6.2-18.8ms; Sun skim median13.8ms/p95 17.2ms.
This is sampled rendering cost, not a sustained whole-desktop FPS guarantee.
Guest evidence: `/tmp/solar-flight-timing.log`, `/tmp/outpost-flight-review/`.

Deployment attempt from `716f10d`: RPM build lost SSH while compiling
`outpost-workspace`; no compiler failure was logged. SSH port 2222 subsequently
refused connections, and the review QEMU process was absent. Installation and
restart are not complete. Cause unknown; owner asked whether VM closure was
intentional before launching a fresh review VM. Log:
`.cache/outpost-rpm/solar-flight-deploy.log`. Local review clip and host logs:
`.cache/outpost-rpm/solar-flight-review/`. Gate remains partial, awaiting
deployment and owner visual review.

## Sun departure review correction
Owner observed the Sun leaving and returning to view in the first review clip.
The fixed solar skim orientation sent its departure tangent away from Mercury;
the transfer then doubled back. The skim now uses the dated Mercury bearing,
ending with its tangent toward Mercury. The opening approach follows that same
orientation. No body placement or renderer changes.

A new four-epoch regression samples departure at 60 Hz, checks monotonically
forward progress toward Mercury and prevents the solar limb returning toward
the camera. All 48 host renderer/route tests pass (one manual probe ignored);
strict host Clippy and formatting pass. Native Rocky rerun remains pending
because the review VM is unavailable. Inspected frames show the Sun exiting
left once as Mercury centers. Replacement 26-second, 30fps preview:
`.cache/outpost-rpm/solar-flight-review/sun-departure-corrected.mp4`.

## Clear the foreground before warp
Owner requested sublight departure until the foreground body has passed out of
view, so acceleration cannot make a visible planet abruptly disappear. The
transfer now includes a moving local clearance arc before the fast leg; cruise
starts from the end of that arc rather than cutting back toward its start.
Sun departure retains its 20-second transfer with a short tangent clearance.
Other transfers allow 28 seconds for planets, 18 for moons, 40 when departing
Jupiter and 60 when departing Saturn, including the larger clearance arcs. The
loop is now 976 seconds. This supersedes immediate-warp departure timing;
encounters remain moving and do not gain stationary pauses.

The new regression checks sublight speed until the old body's limb clears a
conservative viewport cone, at 60 Hz across 16 epoch samples. Continuity,
clearance, smooth attitude, Sun no-return, and arrival-framing tests pass.
Host renderer suite: 49 passed, one manual probe ignored; strict Clippy passes.
The manual timing probe now selects encounter times from the route instead of
stale timestamps. Native VM validation/deployment remains pending the existing
VM restart question. New preview:
`.cache/outpost-rpm/solar-flight-review/clear-before-warp.mp4`.

## Closer solar horizon
Owner preferred a closer pass showing only the Sun's curvature. Solar skim
radius is now 1.08 solar radii (roughly 56,000 km nominal surface altitude),
with the camera looking along the horizon rather than toward the disc center.
Solar-specific planning clearance remains above 1.06 radii; all-body sampled
clearance still requires more than 1.05 radii. Other body framing is unchanged.
The framing regression verifies solar surface across both lower corners and
clear sky above, in addition to the existing smoothness and warp-clearance checks.
Host suite: 49 passed, one manual probe ignored; strict Clippy passes.
Preview: `.cache/outpost-rpm/solar-flight-review/closer-solar-horizon.mp4`.
VM validation and deployment remain pending; no push or gate closure.

## Forward solar skim and path overview
Owner confirmed forward travel over the solar horizon and requested a top view
of the complete route. The solar gaze now follows its orbital tangent with a
small downward pitch; radial solar up keeps the surface below the camera.
The attitude smoothly blends into/out of this view. A regression verifies
forward/velocity alignment and radial up across the skim on three epochs.

Added an ignored coordinate-export probe using the actual dated Plan and camera
samples. Run with OUTPOST_FLIGHT_OVERVIEW pointing to an output directory and
filter export_flight_overview with --ignored. Exports path, camera directions,
bodies, visit times and epoch. The diagram includes full-system, inner-system,
Sun and Earth/Moon panels; vertical pullback motion is explicitly not visible
in the top projection. Local output:
`.cache/outpost-rpm/solar-flight-review/flight-path-overview.png` (also SVG).
Host suite: 50 passed, two manual probes ignored; strict Clippy passed. Native
frame confirms forward-facing horizon composition. VM validation/deployment
still pending the restart question. No push or gate closure.

## Tangent arrivals
Owner requested approaching the tangent of each viewing arc instead of aiming
radially inward and correcting at arrival. Transfers now bend toward a tangent
approach corridor while still distant, then follow that straight corridor into
the unchanged encounter arc. Final approach direction is derived from the arc,
not the line between body centers. The same rule covers Earth/Moon and other
arrivals; physical body positions, sizes, visit order and timing are unchanged.

Validation exposed interpolation overshoot on short segments after a fast bend.
Component-wise bounded endpoint velocities keep each segment within its waypoint
bounds while retaining shared velocity/zero acceleration at joins. A periodic
join uses bounds valid on both sides. Attitude smoothing is slightly shorter to
keep a resolved target in frame during the tangent approach. The Sun regression
continues checking forward progress and no re-entry into the viewport; it no
longer demands increasing angular separation after the Sun is behind the view.

New regressions cover incoming tangent alignment and no waypoint overshoot;
existing dated collision, smoothness, framing and warp-clearance checks pass.
Host suite: 52 passed, two manual probes ignored; strict Clippy passed.
Updated actual-route overview exported. Review clip:
`.cache/outpost-rpm/solar-flight-review/tangent-moon-arrival.mp4`.
VM validation/deployment still pending; no push or gate closure.

## Coherent approach and flyby correction
Owner rejected the tangent-arrival clip as unnatural. Its staged approach speed
and long gaze filter allowed the Moon to drift across the frame and then correct
back. Numerical join continuity did not establish a good viewing maneuver.

The course now chooses a steady lit-side arc whose incoming tangent agrees with
the departure direction. A single exponential braking profile follows that
straight tangent and reaches the arc at its actual flyby speed. Dense encounter
sampling removes the visible speed modulation between coarse orbit waypoints.
Camera attitude blends from the wide transit pan into the actual subject bearing
before arrival, so it does not lag and hunt around a resolved body. Shared angular
acceleration smooths the attitude interpolation; moon departures get a longer
moving turn. Sun clearance still precedes warp. Real positions, body sizes,
rendering, visit order and total tour duration are unchanged.

The full clip review caught an earlier sideways drift while the Moon first
resolved. Short parent-to-moon transfers now establish close tracking before
braking. Removed the late cruise waypoint that overran the useful tangent
corridor. Braking derivatives are analytic where compatible with adjacent safe
segments; bounded shared derivatives remain at obstacle detours and cruise joins.
The camera uses a short local anti-jitter filter rather than the transit filter.

New regressions measure subject position throughout the resolved Moon approach,
continuous final braking and entry speed agreement. The old axis-aligned waypoint
box check is replaced by forward progress along each segment: a curved tangent
join can leave the coordinate box without reversing its course. Dated body/ring
clearance, lit-side, angular-rate/acceleration, no-Sun-return and foreground-before-
warp tests retain their bounds. Full host renderer suite: 54 passed, two manual
probes ignored; strict Clippy passes. Logs:
`/private/tmp/solar-planned-tests.log`, `/private/tmp/solar-planned-clippy.log`.
Native 30fps clips inspected across departure, approach and viewing, with denser
samples around the rejected Moon arrival: the resolved Moon stays near the center
as it grows, braking continues into the lit pass, and the Sun exits once before
warp. Owner visual acceptance remains required. Current previews:
`.cache/outpost-rpm/solar-flight-review/planned-earth-moon.mp4` (44 seconds) and
`planned-sun-mercury.mp4` (38 seconds). Rocky rerun/deployment remains pending
the unanswered VM restart question. No gate closure or push authorized.

## Shared tangent course correction
Owner rejected the S-shaped connecting flight and requested literal common
tangents. Owner then approved longer lit-side viewing arcs and explicitly
requested choosing tangent sides jointly to favor the illuminated face and the
next departure. The planner now evaluates both tangent sides across the route,
chooses the coupled arrival/departure arcs, and moves only along the straight
common tangent between bodies. Acceleration changes distance along that line.
Obstacle clearance moves tangent corridors outward instead of bending transfers.

Added a 60 Hz regression verifying exact straightness, tangent orthogonality,
and monotone progress on every transfer at three epochs. Retained daylight,
clearance, braking, framing, and smooth-camera bounds. Longer viewing slots
(88 seconds per planet, 80 per moon) replace the earlier 12-second moon budget
under the owner's longer-orbit decision. These remain moving passes, not stops.
The total loop is currently 2190 seconds (36:30); timing remains provisional
for visual review. The final pullback retains its departure heading rather than
rapidly tracking Triton as it recedes.

Host release suite: 55 passed, two manual probes ignored; log
`/private/tmp/common-complete-tests.log`. Native review clip being generated:
`.cache/outpost-rpm/solar-flight-review/selected-tangents-earth-moon.mp4`.
Actual route exported to the existing flight-path-overview PNG/SVG.
VM installation and Rocky rerun remain unperformed pending the earlier restart
question. No push or gate closure authorized. Next: inspect rendered motion,
finish lint verification, commit signed correction, and obtain owner review.

Final local verification: strict host Clippy and formatting pass. Rendered and
encoded the 34-second native Earth/Moon approach (tour seconds 380–414);
inspected sampled departure/arrival frames and the actual top-view route. The
transfer is straight and the Moon remains framed at arrival. This short clip
does not cover the entire longer lunar orbit; full motion acceptance remains
with the owner. No VM installation is claimed. Next: owner review of geometry
and provisional timing, then Rocky validation when the VM is available.

## Full-tour VM run requested
Owner requested verifying Moon departure against the next destination (Mars),
then producing and running the full simulation in the VM. The common-tangent
regression was rerun successfully, including the Moon-to-Mars segment. Fresh
`make qemu-test` is building RPM e58de85297e7; log:
`.cache/outpost-rpm/solar-flight-vm-review.log`. Automatic disposable-account
login and Solar Journey selection are queued in
`/private/tmp/solar-flight/start-vm-tour.py`, with evidence in
`.cache/outpost-rpm/solar-tour-launch.log`. VM run is not yet verified.
Full 2190-second, 30fps native rendering is running into
`/private/tmp/solar-flight/full-tour-frames`; encoding is queued for
`.cache/outpost-rpm/solar-flight-review/full-solar-tour.mp4`.
Next: verify RPM installation, authenticated session and screensaver-start log;
then verify completed video duration. No push or gate closure.

## Steady revolutions and head-on Sun (current correction)
Owner approved one full revolution plus the arc needed to reach the next
common tangent, strictly less than two revolutions. This supersedes the old
Sun skim and daylight-weighted orbit timing. Sun uses the ordinary head-on
framing. Orbit angle advances uniformly; the camera begins its departure turn
before the tangent and finishes aiming along the next leg before leaving.
Arrival/departure radius changes remain smooth where different tangent
clearances require them. Physical speed therefore follows the local radius;
there is no lighting-driven acceleration or endpoint dwell.

Regression coverage adds revolution bounds and uniform angular progression,
head-on Sun framing, and nonzero departure motion. Existing dated clearance,
straight tangents, braking, camera acceleration and foreground-before-warp
checks remain required. The old 65% daylight dwell expectation is superseded
by uniform full revolutions; a lit-side coverage check remains. The arbitrary
2x speed ratio at two transfer samples is replaced by decreasing approach
speed alongside the existing continuous-braking regression.

Giant-to-moon transfers are now 12 seconds rather than 40/60. Clearance
waypoint derivatives are explicit, and the fast leg advances earlier before
continuous braking. Short local transfers capture the destination before
leaving the parent; they do not wait for the distant-planet capture window.
A diagnostic requiring all departure speeds to stay within 95% of orbit speed
was not retained: a very short parent-to-moon leg can already need braking.
The regression checks nonzero motion, while the unchanged join, braking and
camera bounds check smoothness. No stationary state is introduced.

Validation in progress. Gate remains open for owner review; no push or closure
authorized.

Host release verification: 57 passed, two manual probes ignored; strict Clippy,
formatting and diff checks pass. Logs: /private/tmp/steady-approved-tests.log
and /private/tmp/steady-approved-clippy.log. Native Sun arrival reviewed; final
matching preview generation and RPM installation are pending. New loop duration
is 2174 seconds (36:14). Numerical verification does not replace owner review.

Native Rocky verification on the exact b30c23a RPM source passed: 196 compositor
tests, four manual probes ignored, and strict all-target Clippy. Logs retained
in .cache/outpost-rpm/solar-flight-review/steady-native-{tests,clippy}.log.
Final 30fps previews: steady-sun-arrival-final.mp4 (23 seconds) and
steady-sun-departure-final.mp4 (35 seconds) in the same directory. Sampled
arrival frames stay centered through the transition; departure frames show
the Sun leaving once while Mercury becomes centered before acceleration.
RPM installation/restart verification is still pending at this checkpoint.

## Owner reports Sun plunge in preview
RPM b30c23a4ebe5 installed and verified; OLM restarted successfully. Owner then
reported a plunge/jump into the Sun at the start of the departure preview.
Automatic review launch was stopped and the VM returned to its greeter.
The exact linked 35-second file (steady-sun-departure-final.mp4) was inspected
at dense early samples and across the remaining transfer; those samples show
one leftward Sun exit, not a surface crossing. Timestamp clarification is
pending. This does not invalidate the user's observation or establish visual
acceptance. Next: locate and reproduce the exact reported transition before
further route edits/relaunch. Numerical passes alone do not resolve this report.

## Sun projection defect reproduced and corrected
Owner confirmed approximately five seconds into the preview. Scanning every
frame found the Sun filling 61% of the image at frame 173 (5.77 seconds),
between the sparse review samples. Dense inspection confirmed the report.
The path did not cross the Sun: the circular sprite radius used forward depth,
ballooned off-axis, and then snapped to the correct viewport-ray projection.
All close bodies now stay on the existing perspective renderer within 64 radii,
matching Earth's established close-body handling. No new renderer or path.

Added a 30fps pixel-area regression across the full departure. It fails on the
old selector at tour 105.7 seconds and passes with the correction. All 58 host
renderer tests and strict Clippy pass. Eight 1280x800 warm timing samples have
medians 7.0–11.5ms and p95 7.1–12.5ms (host CPU, not a VM FPS guarantee).
Corrected nine-second 30fps preview: .cache/outpost-rpm/solar-flight-review/
sun-departure-projection-fixed.mp4. Dense 4.5–6.5-second samples show continuous
limb exit. Logs: /private/tmp/projection-all-tests.log, projection-clippy.log,
projection-timing.log, sun-projection-before-test.log, sun-projection-fixed-test.log.
Next: rebuild/install corrected RPM and verify native run. Gate remains open.

## Corrected RPM deployment verified
Signed projection fix 9994fd6; RPM 9994fd6e6f70 installed and verified in QEMU.
OLM restarted, authentication accepted, compositor PID 84204 and isolated
renderer PID 84590 running. Guest journal confirms orbit-garden screensaver
started at 2026-12-24 15:12:00 UTC. Host log:
.cache/outpost-rpm/projection-tour-launch.log. Full native suite: 197 passed,
four manual probes ignored; strict Clippy passed. Quiet native timing probe:
1280x800 medians 6.8–12.1ms, p95 7.1–16.7ms across eight sampled encounters.
The earlier loaded timing probe overlapped compilation and is not the quiet
performance baseline. Final logs retained under .cache/outpost-rpm/
solar-flight-review/projection-native-{tests,clippy,quiet-timing}.log.
The corrected full tour is running for owner visual review. Gate stays open;
no push, PR update or closure performed.

## Starfield translation diagnosis
- Added `distant_sky_ignores_camera_translation_but_tracks_rotation`: pixel-identical
  sky under lateral/depth translation at fixed attitude, both unbent and bent;
  rotating the camera changes the sky. Targeted host release test passes.
- No runtime change or redeployment. Warp bending/peripheral flow still produce
  artistic motion; clarify which motion the owner observes before changing them.

## Forward-facing Sun departure
Owner approved blending the turn into the final solar arc after the departure
read as sideways sliding. The former camera was 73 degrees off its velocity
six seconds before departure in the J2000 regression. Begin the solar gaze
transition 56 seconds before departure, blend onto the actual path tangent over
48 seconds, then gently capture Mercury's bearing on the straight leg. Other
encounters, route geometry, timing, and starfield effects remain unchanged.

New regression samples the final six orbital seconds and first two transfer
seconds at 60 Hz across three dates: forward direction stays within eight
degrees of velocity. This fails before the change and passes afterward. Full
host source-import renderer suite: 60 passed, two ignored; strict all-target
Clippy passes. Logs: /private/tmp/solar-forward-{before,tests,clippy}.log.
Motion preview remains in progress; no new VM RPM installed or push performed.

The first 24-second gaze blend passed continuity checks but preview review
revealed a counter-pan before tangent capture. Replaced it with a 48-second
blend so the gaze adjustment stays slower than the orbital heading change.
Added a direction regression across the solar departure arc: the camera must
not reverse against the path's turning sense. All 60 host tests still pass.

Final preview: `.cache/outpost-rpm/solar-flight-review/forward-sun-departure-final.mp4`
(68 seconds, 960x600, 30 fps, exact native renderer; tour seconds 52–120).
Reviewed the full transition with additional 1 Hz samples over departure;
no counter-pan observed. Source commits 6a2903b and d979210; subjective acceptance
pending. VM retains previous RPM; no redeployment or push in this preview pass.

## Prompt solar alignment and acceleration
Owner accepted the smooth tangent-facing view but requested a tighter arc and
much earlier alignment/warp. Sun entry now shares Mercury's departure tangent,
so its single revolution ends directly on the outbound leg (no extra 1.15-radian
arc). Solar viewing time is 40 seconds rather than 88; the gaze transition begins
26 seconds before departure and blends over 22. Keep the short attitude filter
through the solar exit to avoid transit-filter lag. Sublight clearance allocation
is shortened from 18% to 8% of the 20-second transfer. Other viewing/transit
durations and natural-body dimensions remain unchanged.

Host suite: 61 passed, two ignored; strict all-target Clippy passes. New timing
regression measures 26 seconds from departure turn to warp across all three
epochs; exact-one-revolution Sun regression and prior direction/clearance checks
pass. Sun pixel regression now derives its interval from the route and requires
a visible Sun at its start, rather than testing stale absolute timestamps.
Logs: /private/tmp/solar-prompt-{tests,clippy}.log.
Preview rendering in progress; VM remains on previous RPM. No push/closure.

Prompt-departure preview completed and reviewed: `.cache/outpost-rpm/
solar-flight-review/prompt-sun-departure.mp4` (50s, 960x600, 30fps, tour 30–80).
Additional 1Hz samples over clip 27–37 seconds show Mercury alignment settling
into the straight accelerating leg. Source commit b477cbf. Await owner review;
VM unchanged and no push performed.

## Visibility-triggered tangent handoff
Owner clarified that the current body should stay centered until the next body
comes into view during orbit. Then turn gently toward that destination, depart
on the straight common tangent with acceleration, and center the destination
by arrival. Owner explicitly approved a brief in-orbit look-ahead where dated
moon geometry prevents co-visibility. This supersedes the early tangent-facing
Sun gaze and the regression requiring flight-direction alignment six seconds
before exit; alignment is required at the exit itself.

Implemented a shared departure planner for all encounters. It uses the existing
projection/occlusion rules to select the last suitable visibility window, matches
initial gaze speed and settles monotonically onto the destination. An eight-second
in-orbit pan handles unavailable/unsuitable co-view windows. Close tracking now
continues through departure rather than lagging under the wide transit filter.
The short outbound segment accelerates cubically instead of maintaining constant
speed; its allocation is at most 8% of transfer time. Existing incoming braking
and the common-tangent geometry remain. No new renderer or dependency.

Validation: 63 host tests pass, two ignored; strict all-target Clippy passes.
Across three epochs: Sun stays centered until Mercury enters view, handoff-to-warp
is 14.6–14.7s, each destination is centered at departure and arrival, no reversing
transfer, no stationary departure, smooth angular motion, dated clearance and
no warp while the outgoing body remains in view. Logs:
/private/tmp/all-visible-{tests,clippy}.log.
A proposed complete transfer-speed replacement was rejected after short Saturn
moon regressions; retained the validated approach law and changed only outbound
acceleration. Final preview rendering is pending. VM has not been redeployed.

Final preview evidence: `visible-tangent-sun-mercury.mp4` (42 seconds, tour
42–84) and `visible-tangent-saturn-moon.mp4` (26 seconds, tour 1222–1248),
both under `.cache/outpost-rpm/solar-flight-review/`, 960x600 at 30fps using
the native renderer. Reviewed complete sampled transitions and denser Sun exit
frames: destination appears during orbit, gaze settles onto it before exit,
acceleration follows the tangent and destination is centered on arrival.
Source commits 627f0b5 and a901fb8. Subjective acceptance remains pending; no
new native Rocky build/deployment or push performed in this preview iteration.

## Owner acceptance and delivery
Owner accepted the flight after preview and VM review and explicitly authorized
pushing all flight work, creating/updating its PR, and merging to main.
Final source verification: 63 host renderer tests passed, two manual probes
ignored; strict Clippy and native previews are recorded above. Earlier Rocky
suite/deployment evidence remains applicable to its named revision; a fresh
final-revision Rocky suite was not run by the agent. Owner supplied the final
VM review. No further rendering or size changes were requested: real Sun/Moon
sizes were checked and retained.

The final implementation supersedes the exploratory paths recorded above:
common-tangent transfers, steady viewing arcs, visibility-triggered gaze handoff,
smooth immediate outbound acceleration, retained approach braking, and corrected
close-body perspective. Gate accepted and closed by explicit owner review.
