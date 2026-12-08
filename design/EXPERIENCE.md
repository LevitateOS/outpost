# Outpost core experience

This document is the Gate 2 interaction contract for Work, Overview, and the
Workspace rail. It replaces the behavior implied by the retained mockups; those
images remain inputs only.

## Experience scorecard

Every core journey is evaluated in this order:

1. **Truthful** — the interface shows the current system state and never
   substitutes a reconstructed Workspace.
2. **Immediate** — the next action is visible, focus is unambiguous, and input
   produces a response without a hidden mode.
3. **Calm** — hierarchy comes from spacing, type, and restrained mineral color;
   motion explains a state change rather than decorating it.
4. **Recoverable** — interruption, offline, error, and recovery states preserve
   work and name the next safe action.
5. **Accessible** — pointer, keyboard, assistive technology, contrast, scaling,
   and reduced-motion behavior are first-class states.

## Mental model

- **Outpost** is the complete session.
- A **Workspace** is an isolated place containing applications and their
  windows. `Workspace` is the only user-visible name for it.
- **Work** is the normal view of one Workspace.
- **Overview** is a flat, always-live view of every complete Workspace
  framebuffer. It never rebuilds a Workspace from windows or shell fragments.
- The **rail** is the stable route between Overview, Workspaces, and session
  status. It uses icons plus accessible names and never becomes application
  chrome.

## Core journeys

### Begin work

1. Outpost opens the last active Workspace, or Workspace 1 on first use.
2. An empty Workspace offers three plain actions: open an application, open a
   file, or search.
3. Launching the first application replaces the empty state and, in tiled mode,
   fills the complete work area.

### Move between Workspaces

1. Select Overview from the rail or press `Control+Shift+Space`.
2. Overview displays every whole Workspace framebuffer in a flat grid with its
   name and status outside the live viewport.
3. Select a live view or press `Control+1` through `Control+9`, then
   `Control+Q` through `Control+P`, to return directly to Workspaces 1 through
   19. These direct Workspace shortcuts are active only while in Overview.
4. Focus returns to the previously focused application when it still exists.

### Change window behavior

1. Open the rail's Workspace behavior popover.
2. Select Tiled or Floating and Click focus or Pointer focus. The current value
   is always visible; the controls are not hidden in a general Settings app.
3. Tiled changes use the deterministic subdivision in `TILING.md`. Floating
   mode preserves explicit stacking, and click-to-raise changes that same
   stack.

### Interruption and recovery

1. A local interruption appears close to the affected action. A Workspace-wide
   problem appears as one status strip without covering healthy applications.
2. Offline mode states what still works. It never disables local work merely
   because a remote AI provider is unavailable.
3. A modal blocks only its owning Workspace and is visible inside that
   Workspace's authoritative framebuffer, including in Overview.
4. Recovery names the preserved state, the attempted action, and the next safe
   choice. Destructive recovery always requires explicit confirmation.

## Overview composition

Overview is intentionally flat. Each live viewport has the Workspace's real
aspect ratio, a single selection outline, and a label/status row outside its
pixels. There is no perspective, reflection, fake depth, window montage, or
separate preview decoration inside the framebuffer. Scaling is the only visual
transform applied to Workspace pixels.

While Overview is visible, an application update damages its Workspace
framebuffer and the scaled view updates from that same framebuffer. Labels,
selection, and Overview controls are shell-owned composition around the live
view; they are never inserted into or used to reconstruct it.

## Interaction and accessibility

- All rail and behavior controls have persistent accessible names and tooltips.
- `Control+Shift+Space` opens Overview from anywhere. While Overview is active,
  `Control+1` through `Control+9` then `Control+Q` through `Control+P` select
  Workspaces 1 through 19 when present. `Escape` returns to the active
  Workspace or dismisses the topmost modal.
- Keyboard focus uses a two-pixel high-contrast ring and is never communicated
  by color alone.
- Pointer targets are at least 44 logical pixels. Text and layout support 100,
  125, 150, and 200 percent scale without truncating essential actions.
- Reduced motion replaces spatial interpolation with a short cross-fade; live
  application content remains live because it is content, not decorative
  motion.
- High contrast strengthens borders, focus, and status symbols without changing
  geometry or removing text labels.

## State matrix

| State | Work | Overview | Required action |
|---|---|---|---|
| Normal | Applications and rail | Whole live framebuffer | None |
| Empty | Three starting actions | Whole empty Workspace | Open app, file, or search |
| Active | Focus and selection are explicit | Live changes remain visible | Continue work |
| Offline | Local work remains enabled; remote status strip | Same strip inside live view | Retry or view offline help |
| Modal | Owning scene is dimmed once; modal is topmost | Modal remains visible in live view | Complete or dismiss |
| Error | Local, attributable error with preserved work | Error remains visible in live view | Retry or inspect details |
| Recovery | Preserved state and safe next choices | Recovery remains visible in live view | Resume, restore, or stop |

## Motion

- Work to Overview: 180 ms ease-out scale and position transition.
- Overview to Work: 160 ms ease-out reverse transition.
- Rail selection: 120 ms color and indicator transition.
- Status appearance: 140 ms fade with no layout bounce.
- Reduced motion: 80 ms cross-fade, with no scale or travel.

These timings are design targets. Gate 3 measures feasibility and Gate 4 owns
production implementation.
