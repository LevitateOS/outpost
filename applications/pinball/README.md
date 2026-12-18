# Outpost Pinball

Hold Space to pull the plunger, then release. A tap can roll back.
Left or Z drives both left flippers. Right or / drives all three right
flippers on the upper, middle and lower playfields. N nudges, P pauses,
V changes perspective and R restarts.

## Aim from the lower flippers

Let the ball roll toward the tip. A late left flip shoots the amber
incline into the vault, which kicks back down through the spinner.
A late right flip shoots the green lane back to the raised deck.
The lit chevrons show which climb advances the mission. Flip earlier
for the center lock. V switches to the side view to see the slopes.

## Choose a mission

Tap a flipper before launching to choose the first mission. Progress
carries across balls. Completing one automatically starts the other.

- **Left · Breach.** Use both upper flippers to break three blocks.
  Shoot the right vault from the lower left flipper for 25,000 or
  keep breaking blocks for 50,000, 80,000, 120,000 or 200,000 before
  multipliers. Collecting raises the multiplier and activates a
  ten-second center save. Use a late right flip to re-enter via the
  green left lane. Balls leave through the gap between the upper bats.
- **Right · Rescue.** Aim the mid-right flipper at two distinct amber
  drops on the left. Then shoot the green lane for 25,000 and an
  extra ball. Subsequent rescues award 100,000 instead.
- **Final shot.** Finish both missions to light the center lock for
  500,000 times the current multiplier and a ten-second save. This
  shot takes priority over normal lock awards. A new cycle follows.

## Shot card

- The gold bullseye pays 4,000, adds three charge lamps and restores
  the right outlane kickback.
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
- Light six charge lamps. The ramp or vault gives three, an upper-deck descent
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
169 launch strengths with and without timed play. The shot scan checks
120 offsets per lower flipper with a 400 mm/s return feed. Each ramp
must score on at least ten consecutive timings without another contact
between the striking blade and the entrance except the playing surface. The audit stops each
trial at the next serve or 45 seconds. Long rallies vary across platforms.
