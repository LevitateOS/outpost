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
Solar rendering. Future PR only when requested. No push/merge authorization.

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
