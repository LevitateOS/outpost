# Design references

## Accepted visual architecture

The files in [`architecture/`](architecture/) are the authoritative visual
architecture for Outpost. They define the product being built:

- [`overview.png`](architecture/overview.png): flat Overview with complete,
  correctly proportioned live Workspace views and sparse bottom commands;
- [`applications.png`](architecture/applications.png): Applications panel and
  the narrow Workspace rail;
- [`files.png`](architecture/files.png): Files panel and chooser workflow;
- [`search.png`](architecture/search.png): unified local Search results; and
- [`settings.png`](architecture/settings.png): compact Settings and
  accessibility controls; and
- [`notifications.png`](architecture/notifications.png): Date/Time,
  notification history, and transient-toast placement.

These images define visual hierarchy, composition, rail structure, surface
placement, materials, color, typography, and intended polish. Production must
preserve the established runtime invariants: Overview samples complete live
Workspace framebuffers, shell panels are native GTK 4, and rendering and input
retain one authoritative geometry path.

## Mockups

The seven files in `mockups/` are retained visual-lineage references from the
earlier project. They cover populated work, adaptive rail behavior, Overview
composition, offline behavior, and system-update context.

They established the intended end-theme quality and informed the accepted
visual architecture. They are not literal behavior specifications. In
particular, the old projected-field treatment does not authorize a pseudo-3D
or reconstructed preview path.

The files in `canonical/` are Gate 2 behavioral and state references. They were
never intended to replace the original visual direction or define the final
theme.

Settings, dialog, modal, Applications, Files, and Search mockups were
intentionally not moved into this project.

The legacy paths are compatibility symlinks to these files so historical
documents and tests retain valid references without duplicate image data.

## Backgrounds

- `backgrounds/workspace-wallpaper.png`: Workspace background
- `backgrounds/summary-wallpaper.png`: Overview background retained under its
  legacy filename
- `backgrounds/frontier-signal.png`: sunset frontier signal station
- `backgrounds/canyon-relay.png`: night canyon relay settlement
- `backgrounds/moonlit-homestead.png`: moonlit high-desert homestead
- `backgrounds/dustline-depot.png`: warm desert rail depot
- `backgrounds/stormwatch-mesa.png`: violet stormwatch settlement
- `backgrounds/frostline-station.png`: frozen frontier station
- `backgrounds/icebound-beacon.png`: polar communications beacon
- `backgrounds/orbital-frontier.png`: off-world ringed-planet outpost
- `backgrounds/red-planet-relay.png`: rust-red planetary relay
- `backgrounds/storm-coast-array.png`: remote ocean-cliff sensor station
- `backgrounds/violet-solar-ranch.png`: indigo desert solar ranch
- `backgrounds/copperline-convoy.png`: frontier train and rover convoy
- `backgrounds/horizon-beacon.png`: distant centered salt-flat beacon
- `backgrounds/basin-grid.png`: aerial geothermal settlement
- `backgrounds/last-light-porch.png`: framed station-to-valley view
- `backgrounds/skybridge-crossing.png`: inhabited canyon bridge
- `backgrounds/nomad-trail.png`: polar rover caravan

Gate 2 established the shared visual foundation. Current Workspace and Overview
settings, background-derived palettes, scaling, and accessibility behavior are
documented in [`../docs/SETTINGS-SCOPE.md`](../docs/SETTINGS-SCOPE.md) and the
accepted appearance gate record.
