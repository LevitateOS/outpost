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
| Keyboard/input and scrolling | Global | Existing wheel/touchpad speed and natural scrolling controls. No additional keyboard remapping implementation. |
| Audio | Global | Existing default output volume and mute controls through PipeWire. |
| Host networking | Global | Existing NetworkManager status and Wi-Fi radio control. Connection editing/VPN configuration is not implemented here. |
| Date/time | Global | Clock format, calendar, current date and zone. System time synchronization and time-zone administration remain managed by Rocky Linux. |
| Power | Global | Existing power-source/battery status. Restart/shutdown remain in the Overview Power dialog. Power-profile configuration is not implemented. |
| Notifications | Global | Toast location and duration across the session. |
| Accessibility | Global | Reduced motion and high contrast. |
| Screensavers and screen lock | Global | Scene, preview, idle delay and unlock requirement, bounded by machine policy. |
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
