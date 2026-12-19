# Outpost Solitaire

Open Applications → Play → Outpost Solitaire. For a local GTK4 build use
`cargo run --locked --manifest-path applications/solitaire/Cargo.toml`.
Run `make solitaire-check` at the repository root for formatting, rules,
rendering, interaction tests and Clippy.

Build descending sequences of alternating colors. Only kings or runs headed
by a king can fill an empty column. Move each suit to its foundation from
ace to king. Drag a run or click its first card and then the destination.
Double-click an exposed card to send it home.

Space draws, Ctrl+Z undoes, H suggests a move and Escape clears the selection.
Click the empty stock to recycle when permitted. Only the top waste card
can move. Changing the draw count or toggling Vegas starts a new deal
after confirmation if a game is underway.

Classic allows unlimited passes. Vegas starts each deal at −$52 in virtual
credits and adds $5 per card currently home. A win nets $208. Draw 1 allows
one pass and Draw 3 allows three, including the first pass. Reaching the
limit leaves the board playable.

The menu shows wins, games played, fastest win and fewest moves by mode.
It also switches the deck and felt together and controls sound. Card sounds
use aplay on Linux. Progress, undo history, records and preferences live in
the user's XDG data directory under `outpost-solitaire/game-v1`.
