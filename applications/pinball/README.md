# Outpost Pinball • Frontier

Space pulls the launcher. Release to shoot. Use the arrow keys or Z and /
for the left and right flippers. N nudges the cabinet, P pauses, V changes
the camera and R starts a new game. Each game has three turns. Losing one
ball during multiball does not cost a turn until the last ball drains.

## Shot card

- **High Mesa** — catch on the right flipper and release. Flip again as the ball
  reaches the turquoise dot near the tip. The flared silver entrance feeds a
  powered roller that helps uphill crossings. Climb onto the
  elevated deck, play three jets and light both rollover switches for a
  2× multiplier. Both front openings feed the same low cannon. When LEFT TO FIRE
  appears, tap Z or Left to fire. Holding the key before loading does
  not fire. It releases automatically after 2.5 seconds if clear.
- **Accelerator** — aim the left flipper at the amber lane. A capture starts
  a light chase and voiced countdown. The coil fires back toward the main
  jets. Every third capture releases two more balls, up to three in play.
- **Beacon** — knock down all three brass targets to raise a temporary center
  post. The bank resets when the post retracts.
- **Beacon Overdrive** — complete both Mesa rollovers and capture the
  Accelerator in either order. Follow the lit mine to collect the timed
  jackpot. Overdrive doubles scoring on top of the Mesa multiplier.
- **Oil Strike** — the mine feeds the derrick from below. The lift makes
  one illuminated round trip and kicks to the upper right blade. Use Right
  or / to take a cross shot. This also works when the jackpot is dark.
- **Relay** — hit all three red contacts for 7,500 bonus points. Complete
  the three center rollovers for 5,000. Each spinner pays 750 per crossing.
- **Round Trip** — collect both inner return lamps in one turn for 4,000
  points before multipliers. The pair resets on completion.

- **Dead Center** — roll over the three red inserts beside the jet bank
  in any order. Each pays 500 and lights amber. Hit the lit bullseye
  below the upper blade for 15,000 before multipliers. An unlit hit pays
  500. A lit hit clears the three inserts for another run.

## Theme and handoffs

Frontier uses compile-time device settings in `data/frontier.rs`. The
simulation and renderer share the muzzle bearing, device locations and
playfield units. The engine handles deck contact. The two capture devices
own transport while the ball is disabled. The turret lowers it inside the
housing and releases at one radius above the deck with zero vertical
velocity and matching rolling spin. An occupied outlet delays ejection.
The art atlas includes cabinet and hardware details. The camera samples
`data/enamel.png` in table coordinates. The ramp walls and copper trim
share the channel limits in `CHUTE`. Wall geometry, rules
and atlas coordinates still require Rust changes for a different table.

## First playtest values

The post lasts 8 seconds. Overdrive lasts 20 seconds or until collection.
The jackpot is 50,000 base points. Mesa progress, multipliers and the post
reset on a new turn. Accelerator capture count lasts through the game.
These timings and scores are tuning choices.

## Geometry and review

Rapier uses millimetres, Y up and positive Z toward the player. Gravity is
resolved along and into the inclined playfield. Ramps and their walls are
physical surfaces. Only the launcher and capture devices hold a ball.
The camera raycasts the colliders. The illustration supplies cabinet art,
never collision edges. Test both flippers, the two elevated exits, returns,
center protection and the third capture before approving the playfield.

## Reading the cabinet

The white radar dot tracks the ball. The gold star marks the next suggested
shot. Look for the silver 2× ramp and checkered spinner and red lamps into the two outlanes. The lanes immediately inside those
outlanes return the ball to the bats. The three lamps above New Game show
which brass targets have dropped. Use the New Game button or R to restart.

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

The static cabinet artwork comes from `data/frontier.png`. The two views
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
physical nudge and the panel reports BALL SEARCH. This preserves its position
and momentum. A held flipper catch, the center post and device holds suspend
that search. N is always available for a manual nudge during free play.
