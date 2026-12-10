# Design-system contract

The design system is a first-class module, not a collection of local CSS.

## Layers

1. **Tokens** — semantic color, typography, spacing, radius, stroke, elevation,
   motion, focus, and density names.
2. **Primitives** — text, icon, surface, stack, row, column, separator, scroll,
   and focus ring.
3. **Components** — rail item, button, field, list row, card, menu, popover,
   dialog, toast, status, and chooser.
4. **Patterns** — Workspace empty state, Overview card, application selection,
   Settings section, confirmation, progress, failure, and recovery.

Components consume semantic tokens only. Product surfaces compose shared
components and cannot create private token palettes or duplicate controls.

## Product terminology and behavior

- **Workspace** is the only user-visible name for an environment containing
  applications and windows; an individual Workspace is never called a desktop.
- **Overview** presents always-live views of every Workspace. Designs may scale
  or transform the authoritative Workspace framebuffer but may not imply a
  screenshot, cached preview, reconstruction, or independently rendered card.
- Tiled/floating mode and pointer-focus behavior are configurable and must have
  discoverable, accessible controls and visible current state.

## Visual principles

- Matte graphite and mineral tones provide structure without washed color.
- Warm light is reserved for hierarchy and selection, not decoration everywhere.
- Typography is compact, calm, aligned, and never used to compensate for weak
  hierarchy.
- Borders and shadows explain containment and depth; they are not stacked for
  ornament.
- Motion explains state change and obeys reduced-motion settings.
- Native application content remains native. The shell styles only shell-owned
  surfaces and supported platform integration points.

## Source of truth

Gate 2 created the token schema, behavioral references, and canonical component
gallery. The authoritative product-level visual architecture is now the
accepted set under [`../design/architecture/`](../design/architecture/).
Production surfaces must match those references through the shared token and
component system rather than local styling.

The retained files under `design/mockups/` define the original visual lineage
and end-theme quality. The files under `design/canonical/` define Gate 2
behavior and state coverage; they are not the intended final theme.

## Conformance

Every first-party surface must prove:

- all style values resolve through semantic tokens;
- controls come from the shared component library;
- keyboard, pointer, focus, screen-reader, scale, contrast, and reduced-motion
  states are present;
- normal, empty, pending, error, disabled, and recovery states are covered when
  applicable; and
- a human visual checkpoint compares the live Rocky QEMU result with the
  accepted reference.
