# Outpost semantic tokens

The runnable Gate 2 prototype defines the executable token source in
`prototypes/experience-gtk/src/tokens.rs`. This document names its public
contract; values are not duplicated here.

## Color

- `canvas` — session and Overview background
- `surface` — rail and low-emphasis application surface
- `surface-raised` — controls, windows, modals, and status strips
- `surface-soft` — alternate content surface
- `text` and `text-muted` — primary and secondary content
- `border` — containment without selection
- `accent` and `accent-soft` — active navigation and primary emphasis
- `success`, `warning`, and `error` — status meaning paired with text/symbols
- `focus` — keyboard focus and active-window outline
- `scrim` — one modal dimming layer inside the owning Workspace

## Type

The scale runs from caption through body, label, heading, title, headline,
display, and hero. Weight communicates hierarchy only within the scale. Shell
text uses the platform sans family; terminal demonstration content uses the
same family in Gate 2 and does not prescribe the production terminal font.

## Geometry

Spacing uses a four-logical-pixel base scale. Radii are small or medium; strokes
are hairline, selection, or focus. Interactive controls have a minimum
44-logical-pixel target. Output-dependent window and framebuffer coordinates
are layout geometry, not design tokens.

## Motion

Motion tokens cover short cross-fade, control, status, enter, and exit timing.
The exact behavior is specified in `EXPERIENCE.md`. Reduced motion uses the
short cross-fade token and never freezes live application content.

## Conformance

The Gate 2 audit rejects raw product colors outside `tokens.rs`. All prototype
text sizes, control metrics, radii, strokes, and GTK styling resolve through the
same module. Gate 4 may change implementation structure only if it preserves a
single generated token path for GTK and compositor-owned rendering.
