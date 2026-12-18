# Outpost Pinball

Hold Space to pull the plunger, then release. A tap can roll back.
Left or Z controls the lower left and raised-deck flippers. Right or /
controls the lower right and mid-field flippers. N nudges, P pauses,
V changes perspective and R restarts.

## Shot card

- Aim up the green left ramp from the lower right blade. Work the upper
  jets with the left flipper. The gold bullseye pays 4,000, adds three
  charge lamps and restores the right outlane kickback.
- The three waterfall paths share a mouth. Entry position and speed
  determine which channel the ball takes. Complete all three to gain
  a multiplier step and a ten-second center save post.
- Flip across the field from the right side flipper to the three amber
  drop targets against the left rail. Each drop adds two charge lamps.
  Complete the bank for a multiplier step, center save and left kickback.
  The targets reset after two seconds once the ball clears them.
- The vault on the right holds the ball briefly and kicks it across the
  field. Alternate the ramp and vault within 12 seconds for 10,000 and
  a multiplier step.
- Each full turn of any of the five spinners pays 150 before multipliers.
  Eight turns activate or renew 12 seconds of double scoring, stacking
  with the base multiplier up to 10×.
- Light six charge lamps. The ramp or vault gives three, a waterfall
  gives one and every second jet hit gives one. Shoot the lit center
  lock to release two more balls. During multiball the ramp, vault and
  lock each pay 25,000 before multipliers.
- A game has three turns. Only the last drain ends a turn. Each outlane
  starts with one kickback. An early drain can earn one replay per turn.
  Pull Space again to launch it.

## Verification

Run `make pinball-check` at the repository root. From this directory run
`cargo test --release --locked --lib` for the full flipper timing scan and
`cargo test --release --locked --lib audit -- --ignored --nocapture` for
169 launch strengths with and without timed play. The audit stops each
trial at the next serve or 45 seconds. Long rallies vary across platforms.
