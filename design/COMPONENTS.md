# Outpost core component gallery

All core components consume semantic values from the Gate 2 token source. No
surface owns a private palette, spacing scale, typography scale, focus style,
or motion curve.

| Component | Purpose | Mandatory states |
|---|---|---|
| Rail | Stable Overview, Workspace, and status navigation | normal, hover, active, keyboard focus, disabled |
| Rail item | One named destination with icon and optional status | normal, hover, selected, attention, error |
| Workspace viewport | Scaled complete live framebuffer | normal, selected, focused, error; never stale |
| Workspace label | Name and concise status outside live pixels | normal, active, offline, attention |
| Button | One immediate action | normal, hover, pressed, focus, disabled, destructive |
| Segmented choice | Tiled/Floating and Click/Pointer choice | normal, selected, focus, disabled |
| Status strip | Attributable interruption without hiding work | information, offline, warning, error, recovery |
| Empty action | First-use application, file, or search action | normal, hover, focus, unavailable |
| Modal | Workspace-owned blocking decision | normal, focus trap, error, recovery |
| Toast | Non-blocking confirmation | normal, action available, timed, persistent |

The runnable GTK 4 prototype is the canonical interactive gallery for this
gate. Production components are implemented only after Gate 2 acceptance.
