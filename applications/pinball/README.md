# Outpost Pinball • Frontier

Space pulls the launcher. Release to shoot. Use the arrow keys or Z and /
for the left and right flippers. N nudges the cabinet, P pauses, V changes
the camera and R starts a new game. Each game has three turns. Losing one
ball during multiball does not cost a turn until the last ball drains.

## Shot card

- **High Mesa** — use the right blade to drop all three targets across the silver ramp. Catch on the right flipper and release. Flip again as the ball
  reaches the turquoise dot near the tip. The flared silver entrance feeds a
  powered roller that helps uphill crossings. Climb onto the
  elevated deck, play three jets and light both rollover switches for a
  2× multiplier. Both front openings feed the same low cannon. When LEFT TO FIRE
  appears, tap Z or Left to fire. Holding the key before loading does
  not fire. It releases automatically after 2.5 seconds if clear.
- **Mesa save** — completing the left bank raises the center post for
  eight seconds. A downhill return behind the locked bank retracts it
  temporarily without granting hits.
- **Oil Strike** — clear the three targets across the mine, then fire into
  the cave. The derrick raises and lowers the ball and feeds the right wall.
- **Satellite** — tap Right or / as the ball rolls along the upper blade.
  Hit the dish across the table to travel under the ramp and return through
  the rear Mesa lanes. Wait instead to let the ball pass.
- **Accelerator** — the right spinner lane feeds a voiced countdown and
  a kick toward the jets. Completing both Mesa rollovers and capturing the
  Accelerator in either order earns a timed scoring multiplier.
- **Reactor** — earn both Mesa pads, Oil Strike and Satellite to light the
  three lamps. Shoot the rear Reactor or Accelerator. The countdown releases
  two reserve balls in sequence. Collect the mine jackpot within 20 seconds.
- **Scoring** — the mine bank pays 7,500, the three center rollovers pay
  5,000, and each spinner pays 750. The rear turbine kicks a ball out of the
  pocket above the right lane.
- **Round Trip** — collect both inner return lamps in one turn for 4,000
  points before multipliers. The pair resets on completion.

- **Dead Center** — roll over the three red inserts beside the jet bank
  in any order. Each pays 500 and lights amber. Hit the lit bullseye
  below the upper blade for 15,000 before multipliers. An unlit hit pays
  500. A lit hit clears the three inserts for another run.

## Theme and handoffs

Frontier uses compile-time device settings in `data/frontier.rs`. The
simulation and renderer share the muzzle bearing, device locations and
playfield units. The engine handles deck contact. Capture devices
own transport while the ball is disabled. The turret lowers it inside the
housing and releases at one radius above the deck with zero vertical
velocity and matching rolling spin. An occupied outlet delays ejection.
The player camera registers the cabinet finish from `data/mechanical.png`
with the `CABINET` rows in `data/frontier.rs`. Rows map display coordinates
to the artwork. Only the material is resampled. The depth buffer, blade
contacts and ball positions use the physical camera. V shows the geometry
with the cabinet finish removed for inspection. Changes to the camera,
table or channel require checking the registration and shot tests again.

## First playtest values

The post lasts 8 seconds. Overdrive lasts 20 seconds or until collection.
The jackpot is 50,000 base points. Station keys, dropped banks and Mesa 2× carry across turns. A drain clears
timed awards. Restarting resets the whole machine.
These timings and scores are tuning choices.

## Geometry and review

Rapier uses millimetres, Y up and positive Z toward the player. Gravity is
resolved along and into the inclined playfield. Ramps and their walls are
physical surfaces. Only the launcher and capture devices hold a ball.
The camera raycasts the colliders. The illustration supplies cabinet art,
never collision edges. Test both flippers, the two elevated exits, returns,
center protection and the three station keys before approving the playfield.

## Reading the cabinet

The top strip displays score, ball, multiplier, station lamps and a live
prompt or launch strength. Lamps from left to right represent Mesa, Oil
Strike and Satellite. The outer red lanes drain. The lanes inside them
return the ball to the flippers. Press R to restart.

## Reproducing a playtest

Run `cargo test --locked --release --lib` in this directory. The release
suite exercises 81 launch strengths and 37 repeated-flip trials. The shorter
debug suite samples those sweeps. Both include the full-game replays.
The release ramp sweep samples 65 flip delays at six feed speeds. The
right-cradle test also checks a settled catch and four release timings.
The input controller in `src/tests.rs` reads ball position and velocity and
presses the corresponding blade for 27 physics ticks. It never moves the ball.
The smaller shot tests start with a rolling feed 32 mm above the hinge line.
Their launch conditions are in millimetres, millimetres per second and
240 Hz ticks. Recheck the shots if tuning geometry, spin or coil strength.

The static cabinet artwork uses `data/mechanical.png` and `data/frontier.png`. The two views
sample the same Rapier surfaces. Static surfaces are supersampled at startup,
then moving parts are depth tested against that cache. The lamp inserts and
plunger are projected details. The mine and coil use timed captures, and
multiball serves the two reserve balls from above the elevated deck.

For the longer stress test run
`FRONTIER_SOAK=1 cargo test --locked --release --lib launch_and_flip_matrix -- --nocapture`.
It tries 133 pull durations against 73 flipper trigger positions. This tests
the lead ball for up to 30 simulated seconds per trial. If it stays within
35 mm for three seconds the controller stops flipping and gives the ball
three more seconds plus the remaining post time to travel clear.

In play, a ball confined to a 32 mm radius for 2.5 seconds gets a small
physical nudge and the header reports BALL SEARCH. This preserves its position
and momentum. A held flipper catch, the center post and device holds suspend
that search. N is always available for a manual nudge during free play.
