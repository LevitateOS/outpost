# Outpost GTK 4 experience prototype

This is the runnable Gate 2 interaction demonstration. It is intentionally a
prototype, not production compositor or shell code.

The renderer uses the included pristine DejaVu Sans 2.37 regular and bold font
files for identical typography inputs on macOS and Rocky Linux. Their license
is retained in `assets/LICENSE`.

The prototype renders each Workspace exactly once into one authoritative Cairo
image surface. Work paints that surface at full size; Overview paints the same
surface scaled into the viewport geometry shared with hit testing. It does not
rebuild cards from application windows.

## Run

Install Rust, GTK 4 development files, and their ordinary pristine upstream
packages, then run:

```sh
cargo run --manifest-path prototypes/experience-gtk/Cargo.toml --locked
```

Use the visible controls or these shortcuts:

- `Super+O` — show Overview
- `Super+1` through `Super+3` — enter a Workspace
- `Escape` — return from Overview to the active Workspace

The simulated browser, terminal, document, and status content changes while
Overview is visible so direct sampling is visually testable. The controls also
exercise tiled/floating layout, click/pointer focus, reduced motion, and the
normal, empty, offline, modal, error, and recovery states.

Gate 3 replaces the simulated clients with real Wayland applications in Rocky
Linux 10 ARM64 QEMU and selects final dependency versions.

## Canonical references

The same renderer used by the interactive prototype exports the canonical Gate
2 references; there is no second mockup renderer:

```sh
cargo run --manifest-path prototypes/experience-gtk/Cargo.toml --locked -- \
    --export design/canonical
```

This writes Work references for every required state plus the flat live
Overview reference.

The contract check compares decoded dimensions and pixel buffers rather than
PNG container bytes, so harmless encoder differences cannot hide or create a
visual mismatch.
