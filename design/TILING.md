# Tiled Workspace layout

Tiled mode covers the complete available work area whenever at least one
application window exists. The Workspace wallpaper is never visible between or
behind tiled windows.

## Deterministic subdivision

The layout starts with one tile covering the complete work area. Each new
window splits one existing tile into equal halves:

1. choose the tile with the largest area;
2. when areas tie, choose the most recently created tile;
3. split along its longest axis; a square splits vertically; and
4. keep the existing window in the first half and put the new window in the
   second half.

This produces the required layouts:

- one window: 100%;
- two windows: 50% + 50%;
- three windows: 50% + 25% + 25%; and
- four windows: a 2 by 2 grid.

The same rule continues for every higher count without gaps or overlaps. Pixel
remainders belong to the second half, so integer output geometry is covered
exactly. Closing a window collapses its sibling branch into the parent region;
swapping windows changes occupants, never geometry.

The rail and any reserved system edge are removed before this function receives
the available work area. Full coverage therefore means every pixel of that
work area, not pixels owned by the shell.
