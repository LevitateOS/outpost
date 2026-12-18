# Outpost Pinball • Frontier

Space pulls the launcher. Release to shoot. Use the arrow keys or Z and /
for the left and right flippers. N nudges the cabinet, P pauses, V changes
the camera and R starts a new game. Each game has three turns. Losing one
ball during multiball does not cost a turn until the last ball drains.

## Shot card

- **High Mesa** — aim the right flipper at the teal ramp. Climb onto the
  elevated deck, play three jets and light both rollover switches for a
  2× multiplier. Either front opening drops the ball back to the main deck.
- **Accelerator** — aim the left flipper at the amber lane. A capture starts
  a light chase and voiced countdown. The coil fires back toward the main
  jets. Every third capture releases two more balls, up to three in play.
- **Beacon** — knock down all three sheriff stars to raise a temporary center
  post. The bank resets when the post retracts.
- **Beacon Overdrive** — complete both Mesa rollovers and capture the
  Accelerator in either order. Follow the lit mine to collect the timed
  jackpot. Overdrive doubles scoring on top of the Mesa multiplier.
- **Mine** — a recessed scoop captures the ball briefly and fires it back
  toward the jets. It works even when the jackpot is dark.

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
