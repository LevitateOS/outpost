# Gate 5.7 — Outpost Solitaire

Approved for implementation. Owner review of the runnable build is pending.

Build native GTK4 Klondike with one rules engine and a resizable Cairo table.
Match the approved dark toolbar, emerald felt, ivory faces and radio tower deck.
Use the existing desktop catalog and workspace launcher. Store progress locally.

- Check legal moves, draw order, undo, hint validity, wins and recovery with deterministic tests.
- Check Vegas accounting with a virtual $52 stake and $5 per foundation card.
  In both scoring modes allow three stock passes for Draw 1 and unlimited
  passes for Draw 3. Keep records by mode.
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

## Interaction revision · owner playtest pending

- Keep deal configuration above the game and play controls below. Require
  explicit moves and hints. Replay uses the same deck. Bulk actions, including
  a verified Finish plan, undo and redo as one turn. The S2 reader imports S1.
- Cache the stationary board during drags. Use the leading card's overlap
  for legal target feedback and drops. Animate returns, reveals and wins.
  Queue writes to one background writer and flush on window close.
- Local make solitaire-check architecture-check qemu-check passed. Rocky
  release passed 18 tests including all four finish/undo sequences, migration,
  blocked stock cycles, replay, overlapping drops and chained collection.
- In applications/solitaire run
  `cargo test --release --locked drag_cost -- --ignored --nocapture`.
  On the same Rocky guest the same 960 × 540 Cairo probe with 10 warmups and
  200 measured redraws took 9574 / 9946 µs median / p95 before and 341 / 357 µs
  after. This excludes GTK presentation, compositing, display and input latency.
- Launched via launch-desktop in Workspace 1. Running SHA-256 matched
  `54aa6506f5e66bb478992427e3a1b4859dc23e7f84d666cbb0d03b5ce7b2feb9`.
  The live guest's shell catalog reader found entry 10 in All and matched
  solitaire, solitare and klondike. The default Favorites view is filtered.
  A new guest built from main still needs this branch until integration.
- Review pointer feel, sounds, visual feedback and both toolbars in Rocky.

## Statistics, animation and sound · pending owner review

- Stats (S) pauses the game clock. Check all four mode rows and summary
  totals. Reset is confirmed, excludes the current unfinished deal from
  completed records and preserves existing moves and preferences.
- S3 loads S1 and S2. Tests cover reset across undo, redo and reload,
  including a completed deal. No live records were reset for verification.
- Ordered opening deal, partial draws, transfers, flips, recycling and
  undo/redo use the legal action sequence. The original drag cache remains.
- Local and Rocky suites passed 22 functional tests. The separate Rocky
  redraw probe measured 339 µs median and 344 µs p95. Verified Stats and
  return to the restored Draw 3 game in Workspace 1. The installed running
  binary matched SHA-256
  `f0e2613c95da974bb9c2c3466060e378f1441eec75bed9f50f7a8a25ef0065de`.
- The guest ALSA player accepted the generated deal, one-card and
  three-card samples. Host audibility, mix and animation feel need owner review.
- Draw 1 now reveals the preceding waste face during pickup. Pile offsets
  and angles stay stable through redraws. Pixel tests cover eight successive
  pickups and hit tests cover the adjusted positions. All 24 tests passed
  locally and in QEMU. Guest drag redraw median was 636 µs and p95 was
  1380 µs. Verified the restored Draw 1 window and running binary SHA-256
  `0b704d6c4b7bb6b1243f83d9ec654a962593049ef130fda86c58fddc4faa6b6b`.
- Long tableau runs pack backs and middle cards first. Tested selection
  across 182 layouts and rendered move 75 from a copy of the completed
  game. All 25 tests passed locally and in Rocky. Architecture and QEMU
  checks passed. Verified the installed game reopened at the win screen.
- Each face-down card shows a narrow strip on a fresh deal. Verified the
  initial layout, 26 local and guest tests, and the running QEMU binary.

## Compact controls and paper table · owner playtest pending

- Game in the title bar (F10) holds deal, replay, draw mode, Vegas and Settings.
  Settings includes sound, table themes, help and View statistics.
  The lower row uses symbolic actions, fine dividers and amber counters.
- Paper is the new installation default. Emerald and Midnight retain their
  original save values. Verified Paper persisted on the live six-move Vegas
  deal after relaunch and visited Settings and Statistics via the keyboard.
- Local and Rocky suites passed 27 tests. Architecture and QEMU checks
  passed. Guest drag redraw median was 215 µs and p95 was 223 µs.

## Dark paper and Game menu revision · owner playtest pending

- The playing surface extends behind the transparent action row. Game lists
  Statistics directly. Settings holds Vegas scoring, sound and table themes.
- Local and Rocky suites passed 28 tests. Architecture and QEMU checks passed.
  Verified the menu, statistics, settings and scoring confirmation in Rocky.
  Cancel preserved the six-move Vegas deal. Escape did not return to play
  after the dialog closed in QEMU. Verified the restored table on relaunch.
- Outpost charcoal replaces Dark paper with a uniform surface. Removed
  the bottom line art across themes. Verified the live Rocky table and
  uniform pixels behind the actions. All 28 local and guest tests passed.
- Enabled footer actions use the overview's three amber gradient stops.
  The GTK pixel check passed on the macOS main thread. Rocky parsed the
  gradient and passed 28 standard tests, but the SSH test process could
  not initialize the guest display. Run the optional hover_glow test
  in a graphical Linux session. Verified the installed executable and
  restored game in QEMU.
- Applications now groups Solitaire, Minesweeper and Pinball under Games.
  The launcher and running sidebar share each game's icon. Verified the
  Solitaire resource, running sidebar and deployed executable hashes in
  Rocky. All 42 shell and 98 compositor tests passed, including Games
  filtering. Visual review of the open Games tab remains pending.

## Readability and celebration menu maintenance

- Give the first face-up tableau card a larger exposed strip and compress
  the middle while retaining full-size cards and corner artwork.
- Hovering a covered face-up card immediately shows a compact 62 by 32 pixel
  rank-and-suit summary. Selection and dragging suppress it. Hidden cards are
  never revealed.
- Opening Game pauses the animation clock and stops frame callbacks. Closing
  Game resumes the celebration and any card flight from the frozen time.
- Local Solitaire tests and strict Clippy passed. Rocky passed 46 tests with
  two optional tests ignored. Architecture and QEMU host checks passed.
- Updated guest binary installed. Live verification remains blocked by the
  current compositor rejecting unattributed control-socket and Wayland clients.
  No compositor policy was changed. Next action is owner launch and review,
  especially repeated Game menu opening during the win celebration.
