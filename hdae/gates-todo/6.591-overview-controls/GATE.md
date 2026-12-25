# Login and Overview controls

## Approved scope and delivery
Owner confirmed grouping fixes on fix/login-settings-polish from main for one
subsequent PR. Move login Session selection into Login settings (9af8153).
Give Overview Power controls hover/pressed feedback, release-inside activation
and drag-away cancellation. Replace cycling System Settings rows with category
navigation and explicit controls, styled after Workspace Settings in a fixed
centered modal. Preserve existing preference persistence, policy and scene path.
No unrelated settings, renderer or session architecture changes.

## Verification and review
- Regressions: press/release matching, cancellation and no action on mouse-down;
  category/control hit geometry, centered fixed bounds and explicit values.
- Keyboard navigation and dismissal, settings persistence and policy protection.
- Formatting, strict Clippy and compositor tests on Rocky; greeter checks.
- Native VM visual review of layout/feedback is an owner checkpoint before PR.
- Known existing greeter background-catalog test expects old catalog index 7;
  unchanged in the Session move. Track separately from this behavior.

## Work plan
Signed commits for Power interaction, centered Settings controls and validation.
Gate remains open until owner review. No push/merge authorized for this branch.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shift.

## Implementation and evidence
- 9af8153: Session selector moved into Login settings; lock view unchanged.
- d291d48 and 3543350: shared press/release state, hover/pressed/focus feedback,
  keyboard activation and centered category settings with explicit controls.
- Rocky compositor full release suite: 204 passed, 4 ignored. After the final
  keyboard regression and test-only lint fix: 18 Overview tests passed and
  all-target strict Clippy passed. Host formatting and diff checks passed.
- Greeter strict Clippy passed; tests: 3 passed, one pre-existing catalog-index
  failure (old BACKGROUNDS[7] expectation). No unrelated catalog change made.
- Native rendered previews inspected for Appearance, Input, Screen Lock,
  Background and pressed Power controls. Evidence is local and ignored at
  .cache/outpost-rpm/overview-review/. Headless screensaver thumbnails use the
  safe fallback because the test executable cannot serve the renderer worker.
- Interactive VM pointer/keyboard and visual acceptance remain owner review;
  deterministic interaction tests do not substitute for that review.
- `make qemu-redeploy` succeeded. Installed and verified package:
  outpost-0.1.0-0.1.git35433504a9b3.worktree.071946f669e0.el10.aarch64.
  `rpm -V outpost` returned no differences; login manager active, greeter running.
- Next: owner signs in and reviews Session settings, Power press/drag/release,
  keyboard interaction and centered settings. Gate remains partial pending that
  live review and the separately tracked pre-existing greeter test failure.

## Owner-directed native settings revision
Owner reported lag and explicitly approved using the existing Workspace GTK
widgets, theme and design, including moving dialog rendering to the shell.
Replace the Cairo settings overlay with one native GTK surface composed above
Overview; preserve the compositor's policy, preference and lock authority.
Reuse Workspace row/navigation/background helpers and stylesheet. Remove the
old settings renderer/hit testing. Load image-heavy pages lazily; generate scene
thumbnails outside the compositor through the existing isolated renderer.
Verify native widget trees, dropdown/input routing, dismissal and failed-client
cleanup, plus native screenshots and strict checks. Keep the centered modal
and same branch; no publishing or merging. Owner VM review remains the boundary.

## Native implementation checkpoint
- 92dbe2d replaces the previous Cairo Settings UI with shared GTK controls.
  Native focus guards also preserve lock-screen ownership during child events.
- Host Shell: 49 passed, 1 ignored; Rocky compositor: 202 passed, 4 ignored.
  Strict all-target Clippy and formatting passed.
- Native widget snapshot test remains unverified: SSH clients correctly fail
  Workspace attribution, host GTK requires the main thread, and the CUA tool
  cannot select the QEMU window. No authorization boundary was relaxed.
- Final code 6ad8fa4 passed RPM build/install verification in the retained VM;
  login manager restarted to greeter. All six 320x180 thumbnail files generated
  successfully through the isolated renderer. Owner interaction/visual review
  remains outstanding.
  Do not interpret non-GUI tests as native visual acceptance or latency evidence.

## Owner-directed scope audit
Owner requests a full settings ownership audit and separation. Confirmed theme
and application appearance must become per Workspace, rather than leaving shared
appearance controls global. Keep the same branch and review boundary.
- Workspace: background, theme/accent, application dark/light appearance, window
  layout/focus/placement, isolation/shares/capability policy, clipboard context.
- Global: display zoom/application scale, input, host audio/network, date/time,
  power, notifications, accessibility, screen lock/screensaver, Overview background,
  application defaults information and About. Future biometrics belong here;
  no biometric implementation or inactive controls are added.
- Preserve stored choices through legacy-default migration; commands use caller
  Workspace attribution. Reuse GTK pages and lazy status loading. Search must
  route to the owning settings surface. Rail status shortcuts remain shortcuts.
- Verify navigation ownership, preference round trips/isolation, scoped launch
  inputs and shell refresh, strict lint/format and affected host/Rocky suites.
- Audit existing controls honestly: date/time and power pages primarily report
  status; full clock administration, power profiles and biometric enrollment
  are not newly implemented by this reorganization.

### Scope audit evidence
- Ownership matrix and current capability limits: docs/SETTINGS-SCOPE.md.
- Host: Shell 50 pass/1 native-display probe ignored; tokens 29 pass; strict
  Shell Clippy passes. Workspace supervisor cannot compile on macOS because its
  required Linux APIs are unavailable; verified on Rocky instead.
- Rocky: compositor 203 pass/4 ignored, Shell 50 pass/1 ignored, Workspace
  33 library +17 supervisor +1 compatibility pass. Strict all-target Clippy
  passes for all three affected runtime crates. Formatting and diff checks pass.
- Migration/round-trip checks preserve legacy defaults and distinct Workspace
  appearance. Shell lookup tests prove Workspace isolation; navigation tests
  enforce disjoint global/Workspace destinations. Search uses the shared global
  destination registry to route into Overview.
- Source revision not installed yet; retained VM still runs 6ad8fa4. Native
  appearance, control routing and third-party toolkit review remain pending.

## Lock-screen Settings freeze
Owner reported a frozen lock screen after opening its Settings button and
requested diagnosis, repair and restart with the fix. Same branch and gate.
- Live journal shows the lock client mapped; compositor and greeter remain alive.
- Modal parents were excluded from popup placement, leaving GTK's settings
  popup unconfigured while its input grab was active.
- Add modal-owned popups to the existing scene, configuration, rendering and
  hit-test path. Nested popups retain their modal owner; owner replacement or
  removal hides them. Background overlays stay below the modal.
- Core regression covers popup/nested-popup targeting, dismissal and owner
  replacement/removal. Host core: 20 passed; strict Clippy passed.
- Fix committed as 57ad674. Rocky compositor: 203 passed, 4 ignored; strict
  all-target Clippy passed. Host core: 20 passed and strict Clippy passed.
- RPM 57ad674a1609 installed and verified; rpm -V reported no differences.
  Login manager restarted successfully and is active. Deployment log:
  .cache/outpost-rpm/overview-review/lock-popup-redeploy.log.
- Native lock-screen interaction remains owner review; no push or merge.

## Lock-screen simplification
Owner requests removing Settings from the lock screen. Build the settings
button, popup and callbacks only in login mode; preserve login settings.
Host greeter strict Clippy passes; tests have 3 passes and the previously
recorded background-catalog index failure. This UI-only follow-up is not yet
installed; the running VM contains the tested popup repair (57ad674).

## Random screensaver selection
Owner requests a Random button at the top of Screen Lock settings, with
checkboxes for included scenes. Confirmed selection happens once each time the
screensaver starts, not periodic switching. Same settings branch and review.
- Preserve manual selection and defaults; persist random mode and selected pool.
- Respect administrator allowlists; prevent removing the last permitted choice.
- Preview samples the pool; idle activation latches one scene for that run.
- Verify persistence, manual mode, selection coverage, policy filtering/fallback,
  shell checks and compositor regression. Native review remains pending.
- Evidence: host Shell 50 passed/1 ignored and strict Clippy; Rocky screensaver
  suite and strict compositor all-target Clippy passed. Formatting/diff clean.
  Test log /tmp/random-screensaver-check.log in guest. Source-only; native
  appearance review pending deployment. VM remains on 57ad674.
- Owner-authorized deployment: make qemu-redeploy completed successfully for
  RPM 3e5162a93b85. rpm -V clean; login manager active and greeter running after
  restart. Includes lock-screen Settings removal. Evidence:
  .cache/outpost-rpm/overview-review/random-redeploy.log. Native review pending.

## Sidebar recovery and Workspace title editing
Owner reports an absent rail after entering a Workspace and missing caret/text
selection in Overview rename. Both repairs stay on this settings polish branch.
- VM journal: new shell PID 442052 activated the prior compositor 433075's GTK
  application; old compositor exited after mapping rail/empty surfaces. New
  compositor 441992 had no shell process and no automatic shell restart.
- Make compositor-owned GTK shell/settings instances NON_UNIQUE so a new
  session cannot activate old session surfaces. Poll/reap and restart exited
  active Workspace shells, at most once per three seconds; skip while locked
  or in greeter mode. Ctrl+Shift+Space remains compositor-owned escape route.
- Overview title editor: caret, pointer placement/drag selection, Shift+arrows,
  Home/End, Ctrl+A, UTF-8-safe insertion/deletion, clipped horizontal scrolling.
  Remove duplicate title beneath field and separate help from statistics.
- Verify editing boundaries, retry delay, navigation fallback, full Rocky suite,
  strict lint and VM redeploy. Native interaction review remains pending.
- Fresh evidence: Rocky compositor 208 passed/4 ignored, strict all-target
  compositor and Shell Clippy passed. Host Shell 50 passed/1 ignored. Formatting
  and diff checks passed. Log /tmp/rail-title-check.log. Deployment next.
- Deployment: RPM 9c92ef7d4493 installed, rpm -V clean, login manager active.
  Log .cache/outpost-rpm/overview-review/rail-title-redeploy.log. New session
  450760 mapped its own Shell 450820, confirming no old-session activation.
- Live bounded recovery: SIGTERM of verified child Shell 450820 was detected
  at 05:07:17.205, replacement 450933 launched at .207, both rail/empty surfaces
  mapped at .583. Compositor 450760 stayed alive; no session restart.
  Native title interaction and visual acceptance remain owner review.

## Files theme consistency
Owner requests matching the Files panel to its Workspace theme. Explicitly style
ColumnView's inner listview, rows, headers, path/search fields and Places states
through the existing shared palette/customization/tint path. Preserve geometry
apart from matching field borders/corners. Dark/light and tinted theme checks:
tokens 30 pass; Shell 50 pass/1 ignored; strict token Clippy and diff check pass.
VM deployment and owner visual review follow; no push or merge authorized.
- Deployment succeeded: RPM 6ca1076bb543 installed, rpm -V clean and login
  manager active. Log .cache/outpost-rpm/overview-review/files-theme-redeploy.log.
  Owner visual review remains pending.

## PR authorization
Owner requests committing all changes and opening the grouped fixes PR. Push
fix/login-settings-polish and target main; do not merge. Runtime validation and
VM evidence remain as recorded above. Ignore local macOS Finder metadata.
- Submitted PR #25: https://github.com/gmkurtzer/outpost/pull/25.
  Branch pushed; gate remains open for review. No merge performed.

## First hardware review follow-up
Owner reports Overview pointer stutter, short rail, incomplete panel dimming and
uneven screensaver motion on 192.168.0.151 (Rocky 10.3 ARM64, NVIDIA GB20B,
2880x1800). Explicitly requests all four repairs and redeployment to that host.
Continue on the open settings polish branch; no merge authorized.
- Rail and empty shell surfaces must accept the compositor's output size rather
  than constrain GTK to the initial 800-pixel request.
- Panel backdrop must use the same logical-to-physical rectangle helper as
  modal scrims, including fractional zoom.
- Preserve Pixman and the scene path: blend in cached RAM per scanout and copy
  only damaged rows to DRM memory. Avoid reading GPU-mapped memory for blends.
- Avoid compositing covered desktop layers beneath opaque screensavers; poll
  in-flight child results promptly while retaining isolated rendering and idle
  behavior. No changes to scene content, quality or lock authority.
- Verify padded scanout pitch/clipped damage, 1280x800/2880x1800/4K backdrop
  coverage at every supported zoom, Shell tests, Rocky regression and Clippy.
- Hardware metrics and owner review remain required for smoothness acceptance.
  SSH currently times out; do not claim hardware performance or deployment yet.
- Plan signed runtime-fix commit followed by deployment evidence. Next: finish
  Linux checks, package and redeploy once host SSH is restored.
- Validation: Rocky compositor 210 passed/4 ignored and strict Clippy passed;
  Shell 50 passed/1 ignored and strict Clippy passed.
- SSH restored after owner firewall adjustment. Baseline: logical 1920x1200 at
  150% on 2880x1800; 12209 frames, total rendering 579992132 us, 8137 frames
  over 33 ms, max output render 241240 us. This is a mixed-workload diagnostic,
  not a controlled before/after benchmark.
- Follow-up: Overview hover changes decoded and scaled the wallpaper again.
  Cache only that immutable prepared artwork; live Workspace buffers remain
  authoritative. Full suite 210 passed/4 ignored; added wallpaper-cache
  regression passed separately, strict Clippy passed.

- Native-resolution renderer benchmark on hardware (2880x1800, 14 warmed
  frames per scene): original landscapes 70-125 ms and Gravity 31 ms.
  Clipped parallel rows now produce landscapes 16/23/21/19 ms, Gravity 12 ms,
  Solar 15 ms. Same pixels within two channel levels in regression coverage.
- Worker pool releases scene caches on scene changes. Initial stress exposed
  allocator arena reservations exhausting the unchanged 2 GiB limit; bounding
  glibc arenas to two passed all six scenes plus repeated Grid/Solar switches.
- Full Rocky compositor suite 212 passed/4 ignored, strict Clippy passed; final
  tile lifecycle/Gravity parity test and strict Clippy passed again. Native
  deployment and interactive acceptance remain pending.

### Hardware deployment evidence
- Commits cbe5a39 (layout/scanout), c5f0930 (Overview wallpaper), e0198f6
  (parallel screensaver rendering) are installed on 192.168.0.151 as
  outpost-0.1.0-0.1.gite0198f6ae6f7.el10.aarch64. SHA-256 matched before
  installation: 4cfe5725d2cdf03b48ba6c35893c337bb3feec12ffae296fa1c6dfe212fa3680.
- rpm -V clean. OLM restarted 2026-12-25 06:27:18 UTC; active, NRestarts=0,
  compositor 30004 and greeter 30066 running. GDM remains disabled. Native
  framebuffer confirmed 2880x1800. No firewall configuration changed by agent.
- Greeter sample: 345 frames, 3203212 us total rendering (9.3 ms average),
  one frame over 16 ms and none over 33 ms. Different workload from the old
  mixed-session sample; this does not establish Overview input latency.
- Final worker tests 6 passed/1 ignored; explicit production renderer test
  passed for all six scenes and containment after child loss. Strict Clippy
  passed. Build logs /tmp/hardware-rpm-deploy.log and
  /tmp/hardware-process-check.log in build VM.
- Remaining: owner signs in and reviews pointer motion, rail bottom alignment,
  full-size dimming and screensaver smoothness. Gate remains open; no Git push
  or merge performed for this follow-up.

## Hardware appearance follow-up
Owner requests restoring a larger rail and bright theme-colored application
borders. Confirmed always following the Workspace background and removing Theme
and Accent overrides. Same branch and hardware review boundary.
- Restore original 72 logical pixel rail (from 52), status icons 20 (from 12).
- Inactive borders use accent at 210/255 opacity, focused borders remain full.
- Remove Workspace Theme/Accent controls, commands and persisted overrides.
  Preserve dark/light application mode and global legacy Overview choices.
- Sample the actual bundled/imported wallpaper pixels through the existing
  bounded sampler; dark and light palettes ignore old manual colors.
- Verify migration, sampled artwork, palette independence, rail sizing and
  border color, then build/redeploy to hardware for owner visual acceptance.
- Validation: tokens 31 passed; Shell 50 passed/1 ignored; strict Clippy
  passed for both. Rocky compositor 212 passed/4 ignored; the only failure
  was the old floating-window expected position for a 52-pixel rail. Updated
  expected centers/available width for 72 pixels; that regression now passes.
  Compositor strict Clippy passed. Formatting and diff checks clean.
- Commit a9b33415aabc packaged successfully as source and binary RPMs.
  Local binary: .cache/outpost-rpm/outpost-0.1.0-0.1.gita9b33415aabc.el10.aarch64.rpm;
  SHA-256 a430524b685321fc36e3c3aeb4cd15c9ea306f18df6592f007d19bab0c630de7.
- Deployment blocked: hardware SSH timed out during transfer, then reported
  Host is down. Local en0 route rejects the host with incomplete ARP entry.
  No package install or service restart occurred. Last installed hardware
  package remains e0198f6ae6f7. Resume transfer/install/restart once host returns;
  RPM will call this a downgrade because Git hash releases sort lexically.
