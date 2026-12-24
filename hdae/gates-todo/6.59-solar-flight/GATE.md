# Continuous solar flight

## Approved scope
Owner approved a continuous Sun skim, prompt accelerating departures, fast
planet transfers with a long visible approach, gentle gliding/rolling orientation,
daylight-biased planet encounters and moving moon flybys instead of moon stops.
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
Implementation and verification pending.
