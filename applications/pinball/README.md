# Outpost Pinball · upper playfield playtest

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates the lower left flipper. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- Launch around the curved back rail. Eleven upper pop bumpers pay 350
  each. Each fifth pop in a ball earns 5,000 and flashes the five lamps
  on the curved divider. The pocket and center bumpers also count.
  Six powered wall sections and the angled right kicker pay 200 each.
  Two pops near the shortened divider interrupt straight returns.
  Use the upper right flipper to keep a falling ball in the cluster.
- Shoot from the lower right toward the opening below the left arc. The
  pocket bumper adds a sideways kick so the ball can work around the ring
  and return through the same opening.
- From the lower left, aim at the turquoise vortex beneath the right
  flipper. The entire rim is open. The ball spirals down twice in 0.75
  seconds. Capture awards 25,000 and fires two balls from the vortex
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
catches, direct shots, exits, vortex capture from 24 angles, multiball
drains, audio samples and both camera views.
