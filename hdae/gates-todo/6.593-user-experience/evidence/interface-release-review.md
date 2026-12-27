# Graphical interface review

Reviewed improve/user-experience based on 5a4eba9 plus the Workspace Settings
heading change. This is a partial release review, not release acceptance.
Only the requested heading and its regression coverage were changed.

## Method and limits

Fresh Rocky VM release build: 58 regular Shell tests passed. The isolated native
GTK Settings harness passed all 13 invocations: responsive save/rejection,
shortcut recording, audio/Wi-Fi refresh, Settings and Files restoration, resizing,
rail popup switching, hot-corner placement, global zoom refit, and the full
12-page Global Settings gallery at compact, standard, HiDPI and managed-policy
configurations. Screenshots were inspected for all 12 standard pages, compact
input/saver pages, Files and hot corners. Workspace Settings Appearance,
Workspace and Privacy navigation and heading assertion passed separately.

Existing Weston/VNC tests delivered real pointer/key input to Overview and the
New Workspace wizard: both passed (10.50s and 12.28s). They cover press/release,
drag-away cancellation, Escape, keyboard activation, power rejection/retry,
profile selection, capability alignment, folder-share editing, retained drafts,
creation rejection/retry and compact footer margins. Commands go to a mock
compositor: this does not establish real container creation or OS power behavior.
Rail four-edge/three-size native allocation/pixel-alignment matrix passed (23.52s).
Native battery-state (0.09s), volume-state (1.29s), hover-command (0.13s), and
login-feedback geometry (0.71s) checks also passed. These use controlled fixtures,
not physical device actuation.

The macOS desktop tool did not expose QEMU even after the owner brought it
forward; selecting qemu-system-aarch64 failed. A complete hands-on click-through
of the running Outpost session was therefore blocked. No session restart,
deployment, shutdown, real file deletion, permission change or network change
was performed. Installed-session behavior is not certified by these results.

Images/logs are local review artifacts, not production artwork:
- Host: /tmp/outpost-interface-review-local/{standard,compact,interaction,overview,wizard,workspace}/
- VM: /tmp/outpost-interface-review/ and /tmp/outpost-interface-review-*.log
- Runner: tools/test-settings-ui.sh and tools/test-overview-ui.sh

Workspace/Files fixture windows do not initialize the entire production app's
resource/theme setup. Their window decorations, missing icons and pale controls
must not be reported as production defects. Wizard and Global Settings fixtures
use production build_ui initialization. Fullscreen wizard captures deliberately
expand the test window; that whitespace is not evidence of normal dialog size.

## What is working well

- Shared matte surfaces, restrained borders, readable headings and grouped controls
  give Global Settings and creation dialogs a coherent visual language.
- Workspace and global scope are separated; the new Workspace Settings heading
  now makes that distinction explicit.
- Native GTK activation/cancellation and keyboard handling work in the tested
  Overview/wizard flows. Failure preserves the wizard draft and permits retry.
- Profile tiles and right-aligned capability switches are significantly clearer
  than the previous left-checkbox layout. Shares now have a Browse control and
  compact removal control, with writing enabled by default.
- Settings and Files retain navigation/scroll/selection in the tested fixtures.
- Screen saver stills load immediately; the gallery is independent of live
  rendering. Explicit Preview remains separate. This review did not measure
  screensaver motion or launch every live scene.
- Size choices and four rail placements passed layout checks. Status popups do
  not inherit the workflow-panel resize gesture.

## Findings, in recommended order

| Priority | Finding and evidence | Needed before a general desktop release |
| --- | --- | --- |
| High | Workspace Privacy unconditionally says explicit shares are the only host-folder boundary crossing. The same page is used for Host Access, whose documented purpose is normal host files. main.rs privacy_settings_page has no profile argument. | Show the effective profile and explain its actual boundaries. Do not imply all Workspaces provide the same isolation. This is misleading copy, not a newly demonstrated enforcement bypass. |
| High | Network explicitly says connection setup is unavailable and directs users to unspecified system tools. Fresh screenshot shows Wi-Fi enabled but no way to join a network. | Provide an accessible connection workflow or an explicit working handoff. Include password/error/reconnect and enterprise/VPN requirements for the supported release scope. |
| High | Audio offers only default-sink volume/mute. No output/input selector, microphone level or test UI appears. | Provide the everyday headset/speaker/microphone workflow; validate hotplug and missing-service states. |
| High | Remaining compositor-owned context/rename/close/notification paths are documented in ARCHITECTURE.md and still present in compositor main.rs. | Finish or explicitly scope the promised GTK migration; check keyboard focus, activation on release, cancellation and accessible names throughout. |
| Medium | Settings navigation scrolls independently but its final categories are offscreen at standard size; compact size hides more. Overlay scrollbar gives little persistent cue. | Make overflow obvious and keep the selected destination visible. Test actual pointer/keyboard reachability, not only programmatic activation. |
| Medium | About and Applications spend large cards on small static facts; About is the initial page. Applications lists fixed app names rather than editable defaults or discovered installed state. | Compact About, prioritize useful settings on first open, and make Applications accurately describe/configure the installed environment. |
| Medium | Wizard switches use blue while Global Settings uses the theme accent in the same production-initialized test session. | Apply shared state/color tokens to switches across all native dialogs, retaining high-contrast behavior. |
| Medium | Shortcut bindings expose names such as MonBrightnessUp and KbdLightOnOff. Capabilities expose account database writes and package paths. | Use friendly display names with precise technical explanations in secondary text/tooltips. Preserve exact enforcement semantics. |
| Medium | Audio/Network reuse sparse quick-control layouts; About is oversized; compact screen saver tiles have substantial space around the image. | Normalize page density and align primary actions; make preview image sizing responsive. Retain the flat matte direction without adding texture. |
| Medium | Date & Time has clock format/calendar but no time-zone editor or actionable handoff. Accessibility exposes only high contrast/reduced motion. | Define supported accessibility and locale scope; verify screen-reader/keyboard journeys and offer a usable time-zone path. |

## Release evidence still required

These are unverified acceptance areas, not claims of fresh failures:

- Actual end-to-end launch/search/file operations, clipboard, cross-Workspace
  transfers, rename and close with unsaved work, notifications and tray menus.
- All background/import/delete flows and policy-denied variants against the
  actual compositor; current tests use isolated fixtures for many operations.
- Login success/failure, lock/wake, idle blanking and suspend/resume from the
  installed release candidate. Native feedback geometry is only one part.
- Browser, GTK, Qt and supported X11 application scale comparison at fractional
  scales, including repeated changes and restart persistence.
- Physical touch, brightness, audio routing/tick, battery transitions, hotplug,
  GPU fallback and frame pacing. Existing gate hardware evidence must be
  reconciled with the exact release candidate; screenshots cannot establish it.
- Complete keyboard-only and assistive-technology journeys. GTK primitives help
  but do not certify compositor-managed navigation or the greeter.
- Clean install/upgrade/rollback, user-facing diagnostics/recovery and an explicit
  supported hardware/display matrix. The broad DESKTOP-CHECKLIST target still
  has unassessed status cells; neither those blanks nor this review prove all
  listed capabilities missing.

## Recommendation and stopping point

Keep this as a development/preview candidate. Before calling it a general-purpose
release, address misleading scope information and everyday network/audio paths,
finish interaction consistency, then execute the full installed-session and
hardware acceptance matrix. A narrower preview can explicitly disclose unsupported
features. Owner decides release scope and priority; no new feature implementation,
gate closure or release authorization is implied by this review.
