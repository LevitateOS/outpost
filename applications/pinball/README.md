# Outpost Pinball · upper playfield playtest

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates the lower left flipper. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- Keep the ball up top with the upper right bat. The two orange power
  bumpers kick harder and pay 750 each. Three teal pops, the center
  bumper and the pocket bumper pay 350. Every fifth hit adds 5,000.
- Aim for the three drop targets. A hit earns 1,000 or 3,000 on the
  traveling gold light. Hit another within six seconds for 5,000 more.
  Clearing the bank earns 10,000 and lights the vortex. Until collection,
  the top wall changes its kick and pays 2,500 instead of 200.
- Collect the lit vortex for 100,000 and multiball. The bank resets
  on the next serve. An unlit vortex still awards 25,000 and multiball.
- Shoot through the striped gates from either direction. Each complete
  turn pays 250. Spin both to raise the center post for ten seconds or
  one save, whichever comes first. Both gates must spin again to renew it.
- Shoot from the lower right toward the opening below the left arc. The
  pocket bumper adds a sideways kick so the ball can work around the ring
  and return through the same opening.
- From the lower left, aim at the turquoise vortex beneath the right
  flipper. The entire rim is open. The ball spirals down twice in 0.75
  seconds. Capture fires two balls from the vortex
  0.3 seconds apart. The first heads across the table and up toward
  the jets. The second takes a shorter route to the left flipper.
  The vortex rearms when one ball remains clear of the rim.
  Losing one of two balls does not spend a turn.

## Verification

Run `make pinball-check` from the repository root. From this directory run
`cargo test --locked --release --lib` and then
`cargo test --locked --release --lib -- --ignored --nocapture`.
The launch distribution test samples 145 pulls. The audit runs 169 idle and 169 timed launches for up to 30 seconds
each, checking for automatic recovery. The regular tests include flipper
catches, post saves, target combos, direct shots, exits, vortex capture from 24 angles, multiball
drains, audio samples and both camera views.
