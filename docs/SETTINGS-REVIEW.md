# Existing Settings usability review

Scope: repair existing Overview pages using the shared Workspace widgets and
palette. No new network connection editor, timezone administration, power profile,
association editor or biometric controls. Ownership remains in [SETTINGS-SCOPE.md](SETTINGS-SCOPE.md).

## Page audit

| Page | Reviewed behavior and changes | Verification |
| --- | --- | --- |
| About | Readable wrapping, consistent headings, no hidden-page width expansion. | Native navigation and size checks. |
| Background | Lazy catalog; apply/import/remove run outside GTK's event loop; selection changes after acknowledgement; errors remain visible. | Existing bounded import/deduplication/link-rejection tests; native catalog layout. |
| Display | Application scale acknowledges saves; zoom restores rejected values; existing preference monitor retained. | Shared control tests, zoom-step tests, preference round trip, native layout. |
| Audio | Debounce volume writes for 150 ms; one outstanding operation; refresh volume/mute after success; rejected volume restores accepted position; unavailable service disables controls. | Fake PipeWire interaction test: slider burst issues one write, mute refreshes, rejection rolls back. |
| Network | Radio toggles refresh state immediately; prevent concurrent requests; Refresh retries service discovery; connection editing explicitly unavailable. | Fake NetworkManager test toggles off/on without reopening. |
| Date & Time | Shared acknowledged format control replaces an unchecked save and recurring format poll; calendar/zone remain informational. | Shared choice rejection/success tests; clock-format regression; native layout. |
| Keyboard & Input | Scrolling choices roll back rejection. Shortcut begin/save/clear/default are asynchronous; capture waits for lease release before enabling Save. | Delayed socket test, natural-scroll rejection, full native Record/capture/Save/Clear/Default journey. |
| Power | Shared page typography, current power state refreshed on entry; configuration limitation explicit. | Battery present/absent fixture tests and native layout. |
| Notifications | Choice acknowledgement and nonblocking test action; existing location/duration behavior retained. | Shared control tests, notification preference regression, native layout. |
| Accessibility | Switch rollback with recursion guard; navigation switches pages immediately without overlapping crossfades. | Switch rejection test, shared layout checks, existing preference tests. |
| Screen Saver | Six packaged stills; explicit selected border; Random/pool and single selection serialized; disabled timing displays effective policy values and explanation; live Preview remains explicit. | All six resources decode at 640×360; selection/Random rejection; pool/policy persistence regressions; gallery and bottom controls captured. |
| Applications | Informational integrations, no implication of an implemented association editor. | Native page walk and existing ownership tests. |

Shared fixes: background I/O and preference socket waits leave GTK responsive;
read/write timeouts remain two seconds. The affected control is disabled while
saving and a visible error reports rejection. Shared buttons have consistent
padding, selection and hover styling. Navigation remains 180 logical pixels;
the Stack measures only its visible page, instead of hidden pages forcing an
oversized window. Removed unsupported GTK `text-align` CSS. Calendar selection uses the shared accent.

## Reproduce

On Rocky with GTK development packages and headless Weston:

1. `cargo test --manifest-path crates/outpost-shell/Cargo.toml --no-run`
2. Pass the printed **test executable** path to
   `tools/test-settings-ui.sh /absolute/test/executable /tmp/settings-review`.
3. `cargo test --manifest-path crates/outpost-shell/Cargo.toml`
4. `cargo test --manifest-path crates/outpost-tokens/Cargo.toml`
5. `cargo clippy --manifest-path crates/outpost-shell/Cargo.toml --all-targets -- -D warnings`

The script uses a private Wayland display, runtime/config/data directories,
control socket and fake wpctl/nmcli commands. It never changes real volume,
Wi-Fi, compositor preferences or the installed session. It walks every page at
800×600 and 1000×700 logical sizes and repeats at 2× scale. Optional screenshots
include the bottom of long Screen Saver and Keyboard pages. Hardware service
actuation and subjective visual acceptance remain separate owner checks.

## Screensaver stills

`outpost-compositor --settings-thumbnails <new-directory>` uses the existing
bounded renderer to capture 640×360 PNGs (Solar at 30 seconds, others at 12).
Copy reviewed outputs into `crates/outpost-shell/resources/screensavers/` and
rebuild Shell. GResource embeds them in the binary/RPM. Settings does not spawn
renderers or poll for thumbnail files; Preview alone runs a live scene.
Images retain the source scenes' artwork/photo attribution. These are illustrative
stills, not snapshots of the user's desktop or promises of current planet dates.

## Scroll direction and boundary redraw regression

Natural scrolling now maps directly to libinput's natural-scroll switch. The
macOS QEMU harness seeds `natural-scroll=disabled`, because Cocoa receives
host-interpreted scrolling. Linux hosts retain the product default. This is an
editable guest preference, not VM detection in the compositor; existing guests
should disable it after upgrading to the corrected build.

Consecutive Settings commits can accumulate overlapping damage in each scanout.
GLES draws every region independently, so translucent pixels were blended more
than once, producing brightness changes during scrolling. Scanout damage is now
clipped and partitioned into non-overlapping regions before either renderer draws.
Kinetic scrolling remains enabled. The regression checks exact pixel coverage,
clipping and idempotence; the offscreen EGL test reproduces the old brightness
change and verifies byte-identical output after normalization.

Validation: 229 compositor tests passed, 13 explicit/manual tests ignored; strict
all-target release Clippy and QEMU harness checks passed. The explicit
`desktop_gpu::tests::overlapping_settings_redraws_keep_background_brightness`
test passed on the physical test host without changing its installed session.
Live scroll-boundary acceptance remains an owner check after deployment.

## Compact Global Settings follow-up

The visible window/page title is Global Settings, and Screen Lock is now named
Screen Saver. Internal page IDs remain stable. Keyboard shortcuts use a shared
three-column grid: Action, clickable current binding, and a compact reset icon.
Capture saves after releasing the compositor recording lease; Escape cancels,
Backspace clears, and rejected assignments restore the accepted binding. Reset
is disabled when already at the default. No separate Save or Clear button group.

Native tests cover capture/save, clear, cancel, conflict rejection and reset.
Display sleep, separate plugged-in/battery suspend timers and hot corners are
requested follow-up work, pending the owner's inhibitor-lifetime and timer-default
choices; these controls are not implemented by this UI-only commit.

## Idle timers and hot corners

Implemented four corner selectors and shared two-second dwell in Keyboard & Input,
display sleep in Screen Saver, and separate AC/battery system sleep in Power.
Defaults: display thirty minutes on every power source; system sleep Never on
AC/no battery and ten minutes on battery. Explicit saved values are preserved.
Corner inhibitors end when the pointer leaves. Lock and saver are one-shot;
waking never unlocks. Automatic suspend locks first and honors OS inhibitors.

Verification: 235 compositor tests pass (13 opt-in tests ignored), 51 Shell tests
pass, Platform 25 library plus two executable tests pass. Strict compositor/Shell
all-target Clippy passes. Native delayed/rejected saves, shortcut capture and
Audio/Wi-Fi tests pass; twelve-page compact/standard/2x and managed page walks pass.
The native walk asserts all four corner labels, dwell and sleep defaults. Inspected
compact Power and Screen Saver screenshots; thirty-minute display control fits.
Reproduce with tools/test-settings-ui.sh; images /tmp/outpost-idle-settings in the
validation VM. Unit tests cover dwell cancellation/rearming, all corners, inhibition
exit, held input, AC/battery/unknown source, defaults and failed-attempt suppression.
Actual DPMS off/on, suspend/resume and hardware policy authorization were not
actuated; these remain hardware acceptance checks. No installed session changed.
