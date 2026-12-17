# Gate 5.4 — Fixed-size window snapping

## Source

Project-owner acceptance follow-up after Gate 5.3 Minesweeper demonstrated that
a fixed-size application could be assigned a large corner tile, producing a
false focus border, blank hit region, and clipped client content.

## Goal

Fixed-size application windows retain their exact client geometry when moved to
Workspace edges or corners: they snap position only, remain fully visible, and
keep compositor rendering, hit testing, focus borders, and protocol state aligned.

## Approved scope

- Detect exact fixed-size XDG toplevels whose nonzero minimum and maximum sizes
  match.
- Preserve ordinary maximize, half, and quarter snapping for resizable windows.
- For fixed-size windows, translate edge/corner snap requests into natural-size
  edge/corner anchoring inside the usable Workspace.
- Keep snap previews, stored floating geometry, XDG configured size/state,
  rendering, pointer hit testing, and focus borders on one authoritative geometry.
- Add deterministic compositor regressions and verify the behavior in Rocky QEMU
  with Minesweeper as the real fixed-size client.

## Non-goals

- Changing Minesweeper layout, game behavior, or application-owned constraints.
- Scaling fixed-size client buffers, adding letterboxing, or synthesizing empty
  window regions.
- Redesigning tiled Workspace mode, multi-window tiling, or resizable-window snap
  policy.
- Merging or releasing without separate project-owner authorization.

## Completed work

- [x] Reproduced and identified the compositor-wide geometry/state mismatch.
- [x] Project owner selected a separate corrective gate and pull request.
- [x] Implemented exact-size position-only snap geometry and protocol-state handling.
- [x] Added deterministic fixed-size and resizable-window regression tests.
- [x] Built, deployed, and completed the live Rocky QEMU corner-drag journey.

## Remaining work

- [x] Implementation and verification.
- [ ] Pull-request delivery and project-owner review.

## Acceptance criteria

- Moving a fixed-size window to the left or right edge anchors its same-size
  geometry against that edge without half-screen expansion.
- Moving it to either top corner anchors the same-size geometry to that corner
  without quarter-screen expansion or clipping.
- A fixed-size window never advertises maximized or tiled XDG states solely from
  edge/corner position snapping.
- Snap preview, stored geometry, client configuration, rendering, hit testing,
  and focus border agree exactly after the drop.
- The complete fixed-size window remains within the usable Workspace.
- Existing maximize, half, and quarter snapping remains unchanged for resizable
  windows.

## Verification plan

- Compositor unit tests -> exact fixed-size edge/corner geometry remains natural
  size and bounded; resizable placement geometry remains unchanged.
- `cargo test --manifest-path crates/outpost-compositor/Cargo.toml` -> compositor
  regression suite passes.
- Strict compositor Clippy and formatting -> no warnings or format drift.
- `make architecture-check qemu-check` -> architecture and host QEMU contracts
  remain green.
- `make qemu-redeploy` -> optimized ARM64 build installs in Rocky.
- Live Rocky drag journey -> Minesweeper moved to edges and corners remains fully
  visible with no blank focus-border region and no client clipping.

## Evidence

- Initial reproduction image supplied by the project owner on 2026-12-17 shows
  Minesweeper content retaining its narrow width while the compositor focus
  border expands to a half-screen region and the bottom of the game is clipped.
- Rocky compositor unit suite: 97 passed, 0 failed, including fixed-size snap,
  unchanged resizable snap, and oversized exact-geometry regressions.
- Rocky strict compositor Clippy completed with `-D warnings` and no findings.
- `make architecture-check qemu-check` passed 6 architecture checks plus the
  host QEMU contract.
- `make qemu-redeploy` built and installed the exact branch in Rocky without
  compiler warnings.
- Live Rocky drag verification moved Minesweeper into the top-left snap zone;
  its natural compact geometry, client content, and focus border remained
  aligned with no half-screen blank region or clipping. Evidence image:
  `/private/tmp/gate54-corner.png`.

## Decisions and limitations

- Exact fixed-size means nonzero equal XDG minimum and maximum dimensions.
- Fixed-size snapping is position-only. It does not scale or tile the client.
- Resizable clients retain the existing snap semantics.

## Delivery strategy

- Working branch: `hdae/5.4-fixed-window-snapping`
- Intended base: `origin/main` at `239ee69`
- Pull request: intended as a new dedicated corrective pull request
- Planned commits: gate and geometry regression; compositor implementation and
  verification evidence
- Actual commits: `0e4a238` gate alignment; verified implementation recorded in
  this branch history

## Review policy and outcome

Human checkpoint. The gate remains in `gates-todo/` until the runnable Rocky
result is reviewed and explicitly accepted by the project owner.
