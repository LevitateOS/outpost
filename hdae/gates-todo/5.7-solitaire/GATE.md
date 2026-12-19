# Gate 5.7 — Outpost Solitaire

Approved for implementation. Owner review of the runnable build is pending.

Build native GTK4 Klondike with one rules engine and a resizable Cairo table.
Match the approved dark toolbar, emerald felt, ivory faces and radio tower deck.
Use the existing desktop catalog and workspace launcher. Store progress locally.

- Check legal moves, draw order, undo, hint validity, wins and recovery with deterministic tests.
- Check Vegas accounting with a virtual $52 stake and $5 per foundation card.
  Allow one stock pass for Draw 1 and three for Draw 3. Keep records by mode.
- Verify a Rocky launch, try both draws, check card readability, click and drag,
  hints, sounds, restart and the win sequence. Review feel with the owner.
- Run make solitaire-check architecture-check qemu-check before handoff.

## Verification · partial, ready for owner playtest

- Local `make solitaire-check architecture-check qemu-check` passed.
  All 12 Solitaire tests also passed in a locked offline Rocky release build.
  Deterministic deals reached all four wins. Tests cover $208 net, pass limits,
  undo, withdrawing foundation cards, restoration, hints, click and drag
  handlers, hit testing and both finishes.
- The existing launch-desktop path opened org.resf.Outpost.Solitaire.desktop
  in Rocky Workspace 1. Verified draw, hint, undo and restoration of the
  15-move deal after replacement. The running executable matched the release
  build SHA-256 `7b6d9dd80f22fb3c2b16df4c3da2a36c00aa019fa194bd0d59a3cc729c8ef12d`.
- Owner review remains for pointer feel, live Draw 3 and Vegas interaction,
  card and victory sounds and end-of-game animation. No publication requested.
