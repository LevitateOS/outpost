# Outpost Pinball · upper playfield playtest

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates the lower left flipper. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- Aim the lower right flipper at the two teal arrows on the left.
  A firm diagonal shot climbs the banked ramp into the Reactor. A weak
  or glancing shot stays below. Entry pays 1,500. Each powered pop earns
  750 and lights that bumper amber. Charge all three for 15 seconds of
  double scoring across the table. Charge carries between visits until
  the next serve. The multiplier starts after the third distinct hit.
- The central impeller spins and deflects a crossing ball for 500.
  After a pop, hold right as the ball crosses the impeller to divert it
  up the short chute toward the left spinner for 2,500 base points.
  Balls that miss the impeller or leave through the bottom roll to the
  left flipper. The right button still moves both right flippers.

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

## Reactor theme

The packaged defaults live in [data/reactor.theme](data/reactor.theme).
Copy it or supply just the keys to change. Launch with
`OUTPOST_PINBALL_REACTOR_THEME=/absolute/path/to/custom.theme outpost-pinball`.
Restart the game process after editing. Invalid or unreadable files
fall back to the bundled defaults.

- `rim`, `steel`, `bed`, `idle` and `power` take six RGB hex digits.
- `blades` sets the visible blade count from 3 to 16. `glass` controls
  reflected light from 0 to 60 percent.
- The renderer owns these settings. Geometry, contacts, scores and timing
  live in `src/reactor.rs`. The guided ramps and sloped bowl share positions
  with the renderer. Balls in the Reactor simulate independently during
  multiball.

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
