# Outpost Pinball · Timber, Frontier and Flux

Hold Space to pull the plunger and release to launch. A weak shot can roll
back for another try. Left or Z operates both left flippers. Right or /
operates both right flippers. N nudges, P pauses, V changes the camera and
R restarts the game. Each game has three turns. A drain within the first
seven seconds gives one replay per turn. Launch again with Space.

## Shots to try

- From the lower right flipper, shoot just under the sloping wall
  beneath the spinner to reach the Loft.
  The side game sits flush with the table. Tap Left or Z to aim its
  small flipper at the three lamps. Each new target pays 3,000 and stays
  amber until the set is complete or the next serve. Repeats pay 750.
  Entry pays 1,500. The large center pop and two side pops each pay 500.
  Hard hits on the illuminated side rubbers kick back and award 250.
  After four powered hits, the kicks soften until the next bat strike.
  The spinner and lamp bank share a diagonal wall. Loose balls can cross
  below the exit and drain outside the left divider.
  Complete the set for 15 seconds of double scoring.
  The right wall curves around the flipper tip and guides misses into
  the left inlane. A reverse shot can reenter through this gap.

- Keep the ball up top with the upper right bat. The two orange power
  bumpers kick harder and pay 750 each. Three teal pops and the twin amber
  bumpers pay 350 each. The off-center midfield pop pays 750. Catch the
  shoulder of either amber bumper to kick the ball back uphill. After
  three kicks the pair deflects the ball downhill until it returns to
  the lower field or you strike it with a flipper. Every fifth hit adds 5,000.
- Aim straight at the three drop targets below the middle bumper.
  A hit earns 1,000 or 3,000 on the traveling gold light. Hit another within six seconds for 5,000 more.
  Clearing the bank earns 25,000 (50,000 during Loft 2×). Gold lamps
  lead to the lit vortex. Until collection,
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

## Cabinet and themes

Press **T** to cycle through Timber, Frontier and Flux during play. All three use
the same playfield and score. Restarting the game with R retains the
selection. Relaunching the application restores Timber. The V inspection
view cuts away the near wall to keep the shooter visible.

The game embeds [Timber](data/timber.png), [Frontier](data/sunset.png) and [Flux](data/flux.png) at build time. The artwork
uses the player camera framing, including the area under the status bar.
The inspection camera maps the artwork onto the floor at startup. Keep
moving parts, lights and obstacles out of the image. The renderer draws
those from the live game state in both views.

## Loft theme

The previous theme path still works. The packaged defaults live in [data/reactor.theme](data/reactor.theme).
Copy it or supply just the keys to change. Launch with
`OUTPOST_PINBALL_REACTOR_THEME=/absolute/path/to/custom.theme outpost-pinball`.
Restart the game process after editing. Invalid or unreadable files
fall back to the bundled defaults.

- `rim`, `steel`, `bed`, `idle` and `power` take six RGB hex digits.
- `segments` sets the number of spokes on the central Loft bumper from 3 to 16.
  `highlight` is reserved for compatibility with older themes.
  Older themes can still use `blades` and `glass` for these settings.
- These settings affect only the renderer. The entry, feed guide and flipper
  share their geometry with the simulation in [src/loft.rs](src/loft.rs).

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
