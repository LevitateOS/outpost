# Settings ownership audit

Settings belong to the scope they change. Overview Settings owns session-wide
and host configuration; Workspace Settings owns only the selected Workspace.
Rail volume, network, battery and clock popovers remain quick-access shortcuts,
not separate Workspace preferences.

| Setting | Owner | Current implementation |
| --- | --- | --- |
| Application dark/light appearance | Workspace | Independent persisted choice. Supported applications receive background-derived colors on launch; reopen applications after changes. |
| Workspace background | Workspace | Independent bundled/imported background; actual image pixels determine the palette and accent automatically. No Theme or Accent override. |
| Window layout, focus, placement | Workspace | Independent compositor preferences. |
| Workspace name, isolation profile, root/network access, shares and capability restrictions | Workspace | Existing Workspace configuration and supervisor policy remain authoritative. These are not host network or authentication settings. |
| Workspace privacy and clipboard context | Workspace | Existing privacy information and scoped clipboard behavior. No new device portal controls. |
| Overview background and login-background selection | Global | Existing saved Overview background and guarded login-background action. |
| Display zoom and application interface scale | Global | Affect the display/session rather than one Workspace. |
| Keyboard/input and scrolling | Global | Wheel/touchpad speed, natural scrolling, and built-in shortcut recording with persistent bindings, conflict checks, Clear, and Restore Default. |
| Audio | Global | Default output volume/mute and microphone-mute shortcuts through PipeWire. |
| Host networking | Global | Existing NetworkManager status and Wi-Fi radio control. Connection editing/VPN configuration is not implemented here. |
| Date/time | Global | Clock format, calendar, current date and zone. System time synchronization and time-zone administration remain managed by Rocky Linux. |
| Power | Global | Power-source and battery status, separate AC/battery system-sleep timers, and operating-system-inhibitor-aware automatic suspend. Restart/shutdown remain in the Overview Power dialog. Power-profile selection is not implemented. |
| Notifications | Global | Toast location and duration across the session. |
| Accessibility | Global | Reduced motion and high contrast. |
| Screensavers and screen lock | Global | Scene, preview, idle delay, unlock requirement and display-sleep timer, bounded by machine policy. |
| Application defaults information and About | Global | Existing informational pages; file-type association editing is not yet exposed. |
| Fingerprint and face authentication | Future global | No enrollment backend or controls are added by this audit. |

## Routing and persistence

Workspace and global navigation have disjoint destination lists. Search routes
host settings to Overview instead of opening hidden pages inside a Workspace.
Global Settings is authenticated as its own compositor-spawned client, not as
Workspace 1; machine policy still applies. Workspace appearance commands use
the caller's attributed Workspace and cannot select another Workspace by ID.

The compositor persists `workspace.N.appearance` when explicitly configured.
Old Workspace theme/accent overrides are ignored and omitted on save. Existing
unscoped appearance remains a migration default; unscoped theme/accent values
remain only for the Overview palette. Changing a Workspace does not publish a new session-
wide appearance through GSettings. The compositor, Shell and generated GTK theme
use the same Workspace values. Private application homes preserve the generated
Workspace stylesheet instead of replacing it with the legacy global palette.

## Validation boundary

Automated checks cover disjoint navigation, scoped preference lookup, migration,
round-trip persistence and affected component regressions. Native visual review
and toolkit-specific behavior of already-running third-party applications remain
separate from these checks.

## Built-in shortcuts

Global Settings → Keyboard & Input contains the shortcut recorder. Click a binding,
then press a key or combination to save it. Escape cancels; unattended recording
expires after 15 seconds. Backspace disables a binding; the reset icon restores
that action only and refuses conflicts. Plain typing keys need a modifier;
Workspace selection and virtual-terminal shortcuts remain reserved.

Bindings persist as `shortcut.<action>=<hex-XKB-symbol>:<modifier-bits>` in the
existing preferences file; `none` explicitly disables an action. Modifier bits
are Shift 1, Control 2, Alt 4, Super 8. Caps/Num Lock are ignored. The native
Shell and compositor share the same catalog and validation. Administrator
keybinding restrictions apply to both recording and saving. No arbitrary
command execution or per-Workspace remapping is added.

Display and keyboard lighting use logind SetBrightness with driver-reported
ranges. Audio and microphone mute use wpctl; missing hardware/services and
denied operations report failure. Commands execute on a bounded worker with
timeouts. Screenshot uses the composed output, writes a private PNG under
Pictures/Screenshots, and is disabled at the greeter and lock screen. Lock,
Overview and Settings shortcuts remain compositor-owned. Camera privacy is
not represented as a software toggle; firmware-only Fn events cannot be
recorded if the OS does not receive them.

## Idle and hot corners

Global Settings → Keyboard & Input provides four independent corner actions and
one dwell time (two seconds by default). Corners start with No action. Disable
saver/automatic lock, Disable sleep, and Disable all idle actions apply only while
the pointer remains in the corner. Disable sleep covers display and system sleep.
Lock/saver/Overview/Settings fire once per visit; leaving rearms the corner.
Administrator-required locking cannot be inhibited, and waking never unlocks.

Screen Saver includes display sleep, default thirty minutes on any power source.
Power includes system sleep: Never plugged in or without a battery, ten minutes
idle on battery. Keyboard, pointer and touch activity restart the timers; held
inputs prevent sleep. Display sleep does not suspend the system. Automatic system
sleep locks first and respects operating-system inhibitors. Unsupported or denied
power operations report errors; the timers remain configurable, including Never.
Settings persist with the other global preferences; explicit saved values survive
updates. No automatic change is made to an existing explicit Never selection.
