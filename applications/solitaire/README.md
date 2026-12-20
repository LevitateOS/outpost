# Outpost Solitaire

Open Applications → All → Outpost Solitaire. For a local GTK4 build use
`cargo run --locked --manifest-path applications/solitaire/Cargo.toml`.
Run `make solitaire-check` at the repository root for formatting, rules,
rendering, interaction tests and Clippy.

Build descending sequences of alternating colors. Only kings or runs headed
by a king can fill an empty column. Move each suit to its foundation from
ace to king. Drag a run or click its first card and then the destination.
Double-click an exposed card to send it home. A single click only selects.
A dragged run lands on the legal destination with the greatest overlap
with its leading card. Gold outlines show where it will land.

The top bar controls the deal. Replay starts the same shuffle again.
The bottom bar contains the move controls, score and clock.

- Send all home or right-click the table to collect every available card,
  including newly exposed cards, without turning the stock.
- Finish appears when the stock and waste are empty, all tableau cards are
  face up and foundation moves can win the deal. Both buttons undo in one step.
- Hint only highlights a move on request. No moves left means no useful
  transfer is available even after looking through the remaining stock passes.
  It does not try to prove that every position with legal moves is winnable.

Space draws, Ctrl+Z undoes, Ctrl+Y redoes, H suggests a move and Escape clears the selection.
Click the empty stock to recycle when permitted. Only the top waste card
can move. Changing the draw count or toggling Vegas starts a new deal
after confirmation if a game is underway.

Classic scores 10 per card currently home. Vegas shares a running balance
across both draw modes and app restarts. Each deal or replay costs $52 in
virtual credits and adds $5 per card currently home. Classic games and
statistics resets leave that balance alone. A win nets $208. In both scoring modes, Draw 1 allows three
passes through the stock, including the first pass. Draw 3 allows unlimited
passes. Reaching the limit leaves the board playable.

Open Stats with S or the top toolbar. Escape returns to the deal.
The clock pauses while you review statistics. Games, wins, win rate,
fastest win and fewest moves are tracked across four modes. A started
game counts when won or abandoned, including when replaced by Replay.
Reset statistics asks for confirmation before clearing all four modes.
It preserves the current cards, preferences and undo history.

The options menu switches the deck and felt together and controls sound.
A fresh deal plays a staggered series of card sounds. Drawing plays one
swipe per card, even for a short final packet. Moves, stock flips, bulk
transfers and their reversals animate from the same game history.
New input can interrupt the animation without interrupting the move.
 Card sounds
use aplay on Linux. Progress, undo and redo history, records and preferences live in
the user's XDG data directory under `outpost-solitaire/game-v1`.
