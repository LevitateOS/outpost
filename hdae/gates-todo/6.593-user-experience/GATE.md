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
- [ ] Standard hardware-key mapping through existing OS services and a global
  built-in shortcut recorder with persistent overrides, conflict checks, Clear
  and Restore Default (owner approved; no custom launch commands). Verify mapping,
  release/repeat behavior, unavailable devices and bounded command execution.
  Hardware actuation requires a live device; unsupported controls must be truthful.
- [ ] Profile representative Solar frames, optimize the existing CPU path, compare
  deterministic pixels and timing at several sizes, preserve child isolation.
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
No GPU backend implemented yet.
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
Next: implement and compare optional accelerated shading with CPU fallback.
