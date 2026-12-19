# Outpost Pinball · upper playfield playtest

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates the lower left flipper. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- Switchback is the raised three-lane deck on the left. Shoot the teal
  chevrons with the lower right flipper, slightly later than a turbine
  shot. A firm diagonal shot climbs the ramp. A weak or glancing shot
  stays on the lower playfield. Entry angle and position select the bend.
  While the ball is on the track, tap either flipper to shift the amber
  light left or right before the ball crosses the lane switch. A match
  pays 25,000 and a miss pays 2,500. All three lanes feed a sloping
  chamber with three pop bumpers. Each powered hit earns 750 before
  the ball rolls into the left inlane. The flipper buttons still operate the bats during multiball.

- Keep the ball up top with the upper right bat. The two orange power
  bumpers kick harder and pay 750 each. Three teal pops and the center
  bumper pay 350. Catch the shoulder of the big amber bumper to
  kick the ball back uphill. Every fifth hit adds 5,000.
- Aim straight at the three drop targets below the middle bumper.
  A hit earns 1,000 or 3,000 on the traveling gold light. Hit another within six seconds for 5,000 more.
  Clearing the bank earns 10,000 and lights the vortex. Until collection,
  the top wall changes its kick and pays 2,500 instead of 200.
- Collect the lit vortex for 100,000 and multiball. The bank resets
  on the next serve. An unlit vortex still awards 25,000 and multiball.
- Shoot through the striped gates from either direction. Each complete
  turn pays 250. Spin both to raise the center post for ten seconds or
  one save, whichever comes first. Both gates must spin again to renew it.
- Cross both striped floor lanes above the targets. Each pays
  1,000 and turns gold until collected. Shoot the turbine under the
  left curve for 15,000 when both lanes are lit, or 1,500 otherwise.
  The floor rotor pays 500 per revolution. Shoot from the right bat
  through the lower mouth to feed the upper field. A side entry
  from the right sends the ball down through the lower opening.
- From the lower left, aim at the turquoise vortex beneath the right
  flipper. Every ball can spiral in, even during multiball. The spiral
  takes 0.75 seconds. The outlet releases the captured ball and a second
  ball 0.3 seconds apart. Overlapping captures take turns at the outlet.
  With four balls in play the vortex scores and returns the captured
  ball alone. Only the last drain ends a turn.

## Verification

Run `make pinball-check` from the repository root. From this directory run
`cargo test --locked --release --lib` and then
`cargo test --locked --release --lib -- --ignored --nocapture`.
The launch distribution test samples 145 pulls. The audit runs 169 idle and
169 timed launches for up to 30 seconds each, checking for automatic
recovery. The regular tests include flipper catches, left lane clearance,
direct shots from both flippers, post saves, target combos, exits, vortex
capture from 24 angles, turbine feeds, concurrent captures, multiball
drains, audio samples and both camera views.
