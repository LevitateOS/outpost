# Outpost Pinball

Hold Space to pull the plunger, then release. A tap can roll back.
Left or Z operates both left flippers. Right or / operates both right
flippers. N nudges, P pauses, V changes perspective and R restarts.

## Shot card

- Keep the ball on the raised deck with the upper pair. Tap a flipper to
  rotate the lit rear lanes. Complete three lanes or a three-target bank
  to raise the center save post for ten seconds and increase your multiplier.
  Each outlane starts with one kickback. Clear its bank to recharge it.
- Shoot the left ramp from the right blade. Shoot the gold vault from
  the left. The vault holds the ball briefly and kicks it across the table.
  Alternate those shots within 12 seconds for 10,000 and a multiplier step.
- Each full spinner turn pays 150 before multipliers. Eight turns across
  the three paddles activate or renew 12 seconds of double scoring, stacking
  with the base multiplier up to 10×.
- Light six charge lamps. A target gives two, a ramp or vault gives three,
  and every second jet hit gives one. Shoot the center lock when lit to
  release two more balls. During multiball the ramp, vault and lock each
  pay 25,000 before multipliers.
- A game has three turns. Only the last drain ends a turn. An early drain
  can earn one replay per turn. Pull Space again to launch it.

## Verification

Run `make pinball-check` at the repository root. From this directory run
`cargo test --release --locked --lib` for the full flipper timing scan and
`cargo test --release --locked --lib audit -- --ignored --nocapture` for
169 launch strengths with and without timed play. The audit stops each
trial at the next serve or 45 seconds. Long rallies vary across platforms.
