# Outpost Pinball · upper playfield playtest

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates the lower left flipper. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- Launch around the curved back rail. Six pop bumpers pay 350 each. The
  angled right wall kicker pays 200 and redirects the ball up and inward.
  Use the upper right flipper to keep a falling ball in the cluster.
- Shoot from the lower right toward the opening below the left arc. The
  pocket bumper adds a sideways kick so the ball can work around the ring
  and return through the same opening.
- From the lower left, aim at the turquoise vortex beneath the right
  flipper. The entire rim is open. Capture awards 25,000 and sends two
  balls out of separate ports. The vortex rearms when one ball remains.
  Losing one of two balls does not spend a turn.

## Verification

Run `make pinball-check` from the repository root. From this directory run
`cargo test --locked --release --lib` and then
`cargo test --locked --release --lib audit -- --ignored --nocapture`.
The separate audit runs 169 idle and 169 timed launches for up to 30 seconds
each, checking for automatic recovery. The regular tests include flipper
catches, direct shots, exits, vortex capture from 24 angles, multiball
drains, audio samples and both camera views.
