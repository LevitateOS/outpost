# Gate 5.6 — Outpost Pinball

## Revision 39 • Timber default • owner approved the finish for PR review

- Timber opens on launch. T cycles Timber → Frontier → Flux → Timber.
  R keeps the current finish. The generated desert radio station print
  sits beneath live brass rosettes, leather slings and ivory flippers.
- From applications/pinball run
  `OUTPOST_FRAME=/tmp/Timber.png OUTPOST_FRONTIER_FRAME=/tmp/Frontier.png OUTPOST_FLUX_FRAME=/tmp/Flux.png cargo test --release --locked --lib view::`.
  Frontier and Flux matched the previous player renders byte for byte.
- All 51 release tests passed locally and in Rocky. Verified startup and the complete T
  cycle in Rocky Workspace 1. Built, installed and running SHA-256 matched
  `f0c60406765fa8d5aa5a07f0d58d733aebc75c4651378e38850191d7bf48926d`.

## Revision 38 • Flux • uncommitted, pending owner playtest

- Flux replaces Aurora. Press T to switch between Frontier and Flux.
  Relaunching defaults to Frontier. The graphite print comes from the
  approved mockup. The game renders the fluted glass caps, fan lenses
  and ivory flippers separately from the artwork.
- From applications/pinball run
  `OUTPOST_FRAME=/tmp/Frontier.png OUTPOST_FLUX_FRAME=/tmp/Flux.png OUTPOST_FLUX_SIDE_FRAME=/tmp/FluxSide.png cargo test --release --locked --lib view::`.
  The Frontier player render matched revision 37 byte for byte.
- All 50 release tests passed locally and in Rocky, including the full audit.
- Verified the T switch, flipper motion, launch, scoring and reset in
  Rocky Workspace 1. Built, installed and running SHA-256 matched
  `40b6a97f28b3d90dfff1a76f075654a4ff2cb785b670b5e8f0918c54f3ff21a8`.

## Revision 37 • raised cabinet and Aurora • uncommitted, pending owner playtest

- Press T to switch between Frontier and Aurora in the running game.
  The default remains Frontier. The new artwork adapts the Outpost
  summary wallpaper into a mountain lookout scene. The two finishes
  share the same camera and simulation. The inspection view cuts away
  the near panel to expose the launch lane.
- Compare the 125 mm side panels with lit recesses, top trim and back
  panel. From applications/pinball run
  `OUTPOST_FRAME=/tmp/Frontier.png OUTPOST_AURORA_FRAME=/tmp/Aurora.png cargo test --release --locked --lib view::`.
- All 49 release tests passed locally and on Rocky, including the full audit.
- Verified the default and T switch visually in Rocky Workspace 1.
  Built, installed and running SHA-256 matched
  `dddfaaa9fa4c492585b1fac3abf992367d58d557ac4535031ff987cf500a54c3`.

## Revision 36 • Frontier Outpost • uncommitted, pending owner playtest

- The selected concept is the golden desert sunset with a relay tower and
  two dishes. It supersedes the lunar preview. Check the copper flippers,
  illuminated radio tower slingshots, bronze rails and turquoise vortex.
  Press V for the inspection view. Gameplay geometry and scoring are unchanged.
- The sunset artwork was generated from the selected mockup. The native
  renderer draws the hardware separately. Reproduce both views from
  applications/pinball with
  `OUTPOST_FRAME=/tmp/player.png OUTPOST_SIDE_FRAME=/tmp/side.png cargo test --release --locked --lib render_table`.
- All 48 release tests passed locally and in Rocky. Verified the sunset
  build in Workspace 1. Built, installed and running SHA-256 matched
  `2c8d623494dd5bf83f791e6bafc41954757888f79d7ea9f355740811d4bfc436`.

## Revision 34 • Loft hardware • pending owner playtest

[Idle](evidence/revision-34.png) · [Simulated simultaneous hits](evidence/revision-34-hit.png)

- Build 79b0e07 shares the main pop assembly with the three smaller Loft
  bumpers. Check the continuous lit side rubbers, moving caps and shared
  lamp housing. Entry, exit, scoring and physics are unchanged.
- All 47 release tests passed locally and in Rocky, including both wall
  flashes and all three pop responses. Clippy, architecture and QEMU checks
  passed. Visible in Workspace 1. Built, installed and running SHA-256 matched
  `39670d18f71794cc9b9bebcc138b6b4acc5de043846c9da7811992de82392b7a`.

## Revision 33 • twin amber bumpers • pending owner playtest

[Rendered table](evidence/revision-33.png) · [Controls](../../../applications/pinball/README.md)

- Build 5177efc raises the Loft wall 58 mm. Try shooting beneath the
  spinner from the right flipper. Both lit walls rebound for 250 points.
  The lower bend stays passive to feed the inlane.
- Aim for the shoulders of the two amber bumpers. After three powered
  returns per ball, glancing hits let play return downhill until a new
  flipper strike or a visit to the lower field.
- All 46 release tests passed locally and on Rocky, including 145 launches,
  108 divider trials, all three Loft targets and the gameplay audit.
  Clippy, architecture and QEMU checks passed. Independent Loft physics
  remain. Kicker cues were tested programmatically only.
- Visible in Rocky Workspace 1. Built, installed and running SHA-256 matched
  `43e7c83f10fc06670170680738fb53925dd9f64b5cb7b1597761d2f5b4e8da5a`.

## Revision 32 • curved side return • pending owner playtest

[Rendered table](evidence/revision-32.png) · [Controls](../../../applications/pinball/README.md)

- Build 4d80478 keeps the top diagonal. The right wall runs from the pop
  into a rounded exit beside the lowered flipper. The simulation uses the
  same curve. Try a timed Left shot, then let a miss roll to the inlane.
- Tight bends blocked reverse feeds. The final bend passes that test and
  leaves at least a ball diameter plus 2 mm throughout the flipper sweep.
  All 45 release tests passed locally and on Rocky, including all three
  lamp shots and the full audit. Clippy, architecture and QEMU checks passed.
- Independent pocket physics and entry speed limits remain. Audio was
  not retested. Verified the visible game in Rocky Workspace 1. Built,
  installed and running SHA-256 matched
  `a75e0de40dfb2cc6919ba2379055cde737644910a3fb14ef8fd11b945f21f0f0`.

## Revision 31 • shared diagonal wall • pending owner playtest

[Rendered table](evidence/revision-31.png) · [Controls](../../../applications/pinball/README.md)

- Build 35d9d7e removes the curved wedge. The last turbine segment now
  sets the slope of one shared wall. The three targets and center pop
  moved uphill. Try the upper rebound into the rotor and the underside
  shot into the side game from the lower right flipper.
- The old rebound sent shots away from the rotor with the new geometry.
  Retuned that face, reverse exit and side bat. The separate pocket
  simulation caps entry at 230 mm/s and reverse feeds at 430 mm/s.
- All 44 release tests passed locally and on Rocky, including the
  shared slope, six inlane returns, three lamp shots and full audit.
  Clippy, architecture and QEMU checks passed. Audio was not retested.
  Verified the visible game in Rocky Workspace 1. Built, installed and
  running SHA-256 matched
  `6ad94a27617fb5a5adf092277015ad5c936d11f2c9ba942e791c841860a3f958`.

## Revision 30 • continuous spinner wall • pending owner playtest

[Rendered table](evidence/revision-30.png) · [Controls](../../../applications/pinball/README.md)

- Build 41fcac3 extends the spinner rim in one stroke to the catch tip.
  The three lamps sit on the underside of the solid curved wall.
  Lower castings frame the side bat and leave the inlane exit clear.
  Try the lower right shot and check the curve, entry and return.
- Early shapes blocked turbine shots. A passive tip restored the lane.
  A Rocky return failure prompted a bumper placement sweep on both
  platforms. A host stall on pull 219 prompted lower divider cap friction.
  All 44 release tests passed on host and Rocky, including both audits,
  the rim continuity check, six inlane returns and all three lamp shots.
  Clippy, architecture-check and qemu-check passed.
- The pocket still simulates each ball independently and limits entry
  speed to 430 mm/s. Audio was not manually checked.
  Verified the visible game on Rocky Workspace 1. Built, installed and
  running SHA-256 matched
  `0feb279f57ea51fa2aa0b544a8c3d6fdcdc643eb2306c22173f80b1cf6791cd0`.

## Revision 29 • open bank • pending owner playtest

[Rendered table](evidence/revision-29.png) · [Controls](../../../applications/pinball/README.md)

- Build e0330ba joins the spinner rim and three lamps on one curved
  wall. The open side replaces the scripted entrance. The pocket still
  simulates each ball independently and caps entry speed at 490 mm/s.
- Try banking a shot under the spinner from the lower right flipper.
  Use Left to play the three targets, or let the ball roll to the inlane.
  Check the wall transition and timing of the repositioned side bat.
- All 43 release tests passed on host and Rocky, including both audits.
  Six consecutive right bat timings entered and returned to the inlane
  without input. The host sweep recorded 4, 5 and 5 post-flip lamp hits.
  Clippy, architecture-check and qemu-check passed.
- Verified the visible game in Rocky Workspace 1 and matching build,
  installed and running SHA-256
  `dfed61e2d07f3dac88575d6bc50a194d8a7d3123e0d51179aa5c640c0794d9aa`.
  Audio was not manually checked this revision.

## Revision 28 • ground-level side game • pending owner playtest

[Simulated in-play frame](evidence/revision-28.png) · [Controls](../../../applications/pinball/README.md)

- Revision 27 (951b6a3) briefly tested a hole in place of the exit ramp
  and added three pops. Owner requested a flush field instead. Build
  be11d47 retains the pops and removes the hole, raised bed and drop.
- The walled side game feeds a lower left bat via an angled guide.
  The curved entrance remains guided. The side simulation still handles
  balls independently. Positions stay at main floor height through the
  open exit to the left inlane. Reverse shots retain velocity on entry.
- Try a right-flipper shot up the teal lane, wait for the ball to roll
  onto the left bat and tap Left or Z. Check the available reaction time,
  the exit to the lower left flipper and the separate gutter risk.
- 390 side-game runs tested across 65 entry offsets. With no button input
  each offset spent at least half a second in the bat area. In the host
  sweep, 142 of 158 button timings struck the same incoming shot. All
  three targets and all three bumpers registered. Live audio unverified.
- Host and Rocky passed 45 tests each including 338 launches without
  recovery. Verified the visible game in Workspace 1. Built, installed
  and running SHA256 091c76d97a8aadf7903ac2e82f63b98b86f67d34db68841ad5e6d973f4d608ab.

## Revision 26 • Loft entrance and midfield • pending owner playtest

[Simulated bank clear](evidence/revision-26.png) · [Controls and scoring](../../../applications/pinball/README.md)

- The 88 mm mouth narrows to the original 44 mm track over the opening
  portion of a smooth bend. Both guides and the ball follow the same curves.
  A shorter left divider allows loose shots below the return to drain.
- Two small Loft pops award 500 each. The larger right-of-center pop
  awards 750. The vortex feeds were retuned to clear it and reach both bats.
  The search timer recognizes slow downhill rolls off the lane dividers.
- Clearing the bank pays 25,000 or 50,000 with Loft 2×. Three lamps flash
  and a chase leads to the 100,000 vortex jackpot.
- Playtest the entrance, miss risk, and timing of the three Loft shots.
  The guided tracks and independent Loft balls retain revision 25 limits.
  No live audio check this revision.
- Host and Rocky passed 43 tests each including 338 launches without
  recovery. All 14 adjacent Loft timings returned to the left bat.
  Both miniature pops and all targets were hit. Of 15 loose shots aimed
  across the opening, 13 drained left. The left Loft target is hardest
  with five first hits in 127 timing samples.
- Verified build 1063337 running in Rocky Workspace 1 with SHA256
  f18e67dec015b9dd5814bdf512e9ab560d43492ca391b6944abcdfd469d5ea4a.

## Revision 25 • Loft • pending owner playtest

Build f4ead0e is running in Rocky Workspace 1.
[Simulated target hit](evidence/revision-25.png) · [Controls and theme](../../../applications/pinball/README.md)

- Shoot the teal ramp from the right main flipper. Tap Left or Z to play
  the raised left flipper. Light all three targets for 15 seconds of 2×
  scoring. A miss rolls down to the left inlane. Check whether entry,
  shot timing and return are clear and satisfying before accepting.
- The guides constrain ascent and descent. On deck, a local simulation
  handles rolling, wall rebounds and bat contacts. Balls on deck are
  independent. The main playfield still uses Rapier. No opacity changes.
- Host and Rocky each passed 40 release tests. Five adjacent right-flip
  timings entered and returned. Of 64 left-flip timings, first hits were
  35 left, 15 center and 10 right. Four missed. All 338 launch trials
  per system completed without recovery after correcting a false alarm
  during a slow multiball roll along a lower bat.
- Verified the visible game and matching release, installed and live
  SHA256 2d2e46fbd52fbbda2d55914c24f88ad29200e00b4846ba058bfc4921a7bd2fca.
  Sound cues tested in code. Live audio and play feel await owner review.

## Revision 24 • open pop bank • interim baseline

Build 262c8d9 runs in Rocky Workspace 1. [Simulated charge](evidence/revision-24.png)
and [controls and theme](../../../applications/pinball/README.md).

- Removed the opaque raised chamber, fade, guided paths and special
  simulation. Three physical pops now use the shared playfield. Lighting
  the full bank doubles scoring for 15 seconds.
- Owner wants a distinctive shot that changes play. Open pops alone do
  not meet this goal. Keep the approach visible and avoid fading parts.
  The next design decision is what mechanism opens or redirects a shot.
- Host and Rocky passed 38 release tests including 48 slow feeds without
  recovery and an 80-timing right bat sweep. Six host and seven Rocky
  timings lit all three. Turbine and direct target shots still pass.
  Verified live window and matching installed and running release SHA256
  6b80f51e6d828a243df4c4e7e615ac3a8bf11bcf34bc7f0a8d0c1d2ff2da1a72.

## Revision 23 • Reactor prototype • superseded

Build d3f5c45 runs in Rocky Workspace 1. [Simulated multiplier shot](evidence/revision-23.png)
and [controls and theme](../../../applications/pinball/README.md).

- Replaced Switchback with a round raised chamber, three charging pops,
  impeller, upper diverter and left return. A complete set gives 15s of
  double points. Guided sections and independent ball simulation inside
  the bowl remain limitations. The owner questioned the result. The
  stacked turbines and obscured ramp connection make it difficult to read
  at playing size. Pause visual iteration pending direction.
- Both platforms passed 39 release tests. The 1,386 simulated entries
  had zero stalls, 369 upper exits and 249 full charges. Both routes were
  reached from timed right flipper shots. Two palette and blade settings
  rendered differently with identical positions and scores for 605 ticks.
  Formatting, Clippy, pinball, architecture and QEMU checks passed.
  Verified live launch and reset. Running and installed SHA256 matched
  811fc39e71d576d5268f5663d818cdc1fe40f9b694b74cf69398fa30505cbbc2.

## Revision 22 • Switchback pop chamber • superseded

Build c22de86 runs in Rocky Workspace 1. [Rendered hit](evidence/revision-22.png).

- Owner rejected the cartoon styling and missing play after the lanes.
  Restored the dark finish and added two side pops and one lower pop.
  Guided entry gives way to local rolling and rebound physics, followed
  by a guided exit to the left inlane. Separate deck balls still do not
  collide with each other. Each powered contact flashes, triggers the
  power bumper sound and awards 750. Audio output awaits owner review.
- The first placement trapped balls against the wall. With wall-mounted
  pops and inward kicks, all 297 sampled entries exited within 2.62 s.
  The three pops fired 276, 272 and 278 times. Five timed right bat
  shots covered all lanes and reached the left bat. All 37 release tests
  passed on host and Rocky. Formatting and Clippy passed. Verified live
  window and matching release, installed and running binary SHA256
  4b14647d90e22836855ee56a9cd10b637b32c293be9418ecf346898f1d4e1a5e.
  Await owner review of rally feel and visibility.

## Revision 21 • arcade styling • superseded

Build 4c3fbb1 runs in Rocky Workspace 1. [Rendered lane shot](evidence/revision-21.png).

- Violet Switchback, bright rollover caps, red sling trim and a starfield.
  The Outpost beacon now displays the existing five-hit progress lights.
  No changes to geometry, scoring or input.
- Host passed all 36 release tests, formatting and Clippy. Rocky passed
  34 standard tests. Extended simulations ran on the host only. A renderer
  replay verified the lit lane and 25,000 payout. Verified the live window
  and matching installed and running release hash
  9d554a9216117680dbab205e8b7b784b1a7589edb4645b76d18f479ba50dcfe5.
  Await owner review of deck readability and style.

## Revision 20 • Switchback • superseded

Build 09ba4ee runs in Rocky Workspace 1. [Live launch](evidence/revision-20.jpg)
and [simulated lit shot](evidence/switchback.png).

- A firm diagonal shot enters the left deck. Offset and angle select
  a guided bend at entry. Shared track coordinates drive drawing and
  ball travel. Speed accounts for slope and a crown brake. Free collisions
  resume at the left inlane. Balls on the guide do not collide with each
  other. Soft or off-angle shots continue on the lower field.
- Tap the flippers during the ride to shift the lamp. A match earns 25,000,
  otherwise 2,500. The right flipper sweep at ticks 198–202 reached right,
  right, center, left, left on both platforms. All returned near x=116 at
  z=948. The turbine still accepts ticks 191–197 but lost some later timings.
- All 36 release tests passed on host and Rocky. Formatting, Clippy,
  pinball, architecture and QEMU checks passed. The live launch and reset
  were verified separately from simulated deck shots. Installed and
  running SHA256 matched the guest release build
  8db9a33281391c0fd9b6f01cb5dea3baedf4cc87dfa7bbac7dd60a1d76d8fa89.
  Await owner playtest of shot timing, visibility and return control.

## Revision 19 • directional amber bumper • superseded

Build 8a6499f runs in Rocky Workspace 1. [Live plunge](evidence/revision-19.jpg)

- Increased the shared amber radius from 25 to 42 mm. Twin chevrons
  indicate uphill rebounds. Underside hits peel sideways to clear the face.
- The initial stronger kick failed exit checks. After tuning, a 46 mm
  prototype sent 80 of 145 host launches toward center. The selected
  42 mm version at (245,414) reduced that to 58 on host and 63 on Rocky.
  Revision 18 measured 52 and 59. These are approaches, not drains.
- All 34 release tests passed on both systems including six contact
  angles, direct target shots, 108 divider trials and 338 simulated runs.
  Formatting, Clippy, pinball, architecture and QEMU checks passed.
  Installed and running SHA256 matched the Rocky build
  cc853422387b351fddd5360177ca17f4350c221d6cbca751bc4672de3a81809a.
  Verified launch and reset. Await owner assessment of kick and shot access.

## Revision 18 • open left lane • superseded

Build bb0f830 runs in Rocky Workspace 1. [Live plunge](evidence/revision-18.jpg)
and [shot guide](../../../applications/pinball/README.md).

- The owner found the bridge obstructive. Removed its deck, walls, rollers,
  support and award. Kept the relocated target bank.
- Both lower flippers hit each target directly in timing sweeps. The turbine
  was reachable at 17 sampled timings, up from 10. A new regression checks
  the old approach stays open at playfield height up to the slope.
- Host and Rocky passed 31 tests and both extended checks, including 338
  simulated runs per platform. Pinball, architecture and QEMU checks passed.
  The running binary matched the Rocky release build and installed file
  (SHA256 2c13a28a653192fab02f5114598cac506769ab36938165dbf5d7ade72c861ae8).
  A live launch scored 1,400. Reset for owner review of lane and target feel.

## Revision 17 • two levels and direct target shots • superseded

Build c414d5d runs in Rocky Workspace 1. [Live plunge](evidence/revision-17.jpg)
and [shot guide](../../../applications/pinball/README.md).

- The left bridge uses 17 shared cross sections for the deck, walls,
  drawing and shadow. A powered entry boosts firm shots. The ball
  rolls up under physics and earns 7,500 at the high exit. A separate
  test crosses beneath the span without triggering the bridge award.
- Moved the bank down and the center bumper behind it. Compared five
  bank angles and five bumper positions. In 22 sampled timings per bat,
  both bats reached every target directly without a prior rebound.
  Six timings on each side completed the bridge. These are selected
  timings, not probabilities. Rechecked the vortex feeds and turbine.
- The host recorded 104 upper rallies of three or more hits in 145 pulls
  and Rocky recorded 103. Center approaches measured 60 and 63, up
  from 56 and 58 in revision 16. These measure position, not drains.
- Rocky pull 126 stalled near the exit in the first audit. Added
  powered crest rollers and a slow-ball regression test. Host and
  Rocky passed 32 regular tests and two extended checks including
  338 simulations each without automatic recovery on the final build.
  Verified live plunge, scoring and reset. Guest build, installation
  and running process matched SHA-256
  cfd595cbc3cc85e9c2c55c85b26a0adc7989e3ed7cb4bfc9a0d9b5220260fc67.
- Pending owner review of shot difficulty, depth and center returns.

## Revision 16 • turbine and repeat vortex • superseded

Build 0ef5c55 runs in Rocky Workspace 1. [Live plunge](evidence/revision-16.jpg)
and [shot guide](../../../applications/pinball/README.md).

- Opened the right side of the former rebound pocket. Crossing the
  flush rotor spins it according to impact speed and steers the ball
  toward the other opening. Rotation is visual and score-bearing,
  with a powered impulse for the feed. No physical blade collisions.
- Cross both middle rollover lanes and collect 15,000 at the turbine.
  Floor switches leave the existing flipper shots open.
- Vortex capture now runs independently for every ball. Shared outlet
  timing separates overlapping captures. Four balls is the playtest
  limit. Further captures still spin, score and return the ball.
- Host tests found 17 right flipper timings for the turbine. Of 75
  approach shots, 51 emerged through the right exit and none stalled.
  Verified reverse feed, charged scoring, repeat capture, simultaneous
  entries and the four-ball limit.
- Host and Rocky passed 29 regular tests and two extended checks,
  including 338 simulations each without automatic recovery. Verified
  live plunge, scoring and reset. Guest build, installed binary and
  running process matched SHA-256
  13058bca5449d864203817f7ed4090f8934225023a83f56a75d45b68b1733688.
- Pending owner feedback on turbine feed, lane visibility and multiball pace.

## Revision 15 • upper shot variety • superseded

Build 669f543 runs in Rocky Workspace 1. [Live plunge](evidence/revision-15.jpg)
and [shot guide](../../../applications/pinball/README.md).

- Replaced eleven upper pops with two stronger orange bumpers and
  three small teal pops. Two striped spinners score per turn and
  together raise a ten-second, single-save center post.
- A traveling light selects a higher-value drop target. Successive
  drops within six seconds earn a combo. Clearing all three powers
  the top wall and lights a 100,000-point vortex multiball jackpot.
  The vortex remains the capture mechanism. No separate lock lane.
- Tested six bank placements. The offset bank leaves clearance at
  the upper flipper. Lower inlane timing sweeps reached all three
  drops and both gates. These include rebounds. Rounded the return
  rail tips and shooter divider after slow balls balanced there.
- Of 145 launches, 137 hit a bumper before leaving the upper field
  on both machines. At least three hits occurred on 89 host and 86
  Rocky launches, down from 107 on both in revision 14. Host timed
  flipper trials cleared the bank 33 times in 169 trials of up to
  30 seconds. Idle launches cleared it zero times.
- Rocky timed trials cleared the bank 26 times in 169 attempts.
  Both platforms passed 25 regular tests and two extended checks,
  including 338 simulations each without automatic recovery. Verified
  live plunge, scoring and reset. Guest build, installed binary and
  running process matched SHA-256
  2977d4f69e479d0e144dd1c2a63efdeb0cc916fab99ca12cab82592e18c0f460.
- Pending owner review of shot difficulty, post timing and audio.

## Revision 14 • fixed C and vortex release • superseded

Build 5a9e246 runs in Rocky Workspace 1. [Live plunge](evidence/revision-14.jpg)
and [shots](../../../applications/pinball/README.md).

- Removed the moving lip and shortened the fixed arc. Two more pops
  interrupt the exit, one guards the middle and two more powered
  faces kick balls back from the sides.
- Removed both side ports. After the spiral the vortex fires twice,
  300 ms apart. In the hands-off release test the first ball reaches
  the right lower bat and the second reaches the left.
- Both machines measured 143 of 145 launches hitting a pop and 107
  hitting at least three before leaving the upper field. First approaches
  near the center increased from 44 to 56 on the host. Outside approaches
  fell from 20 to 14 on the host and from 20 to 19 in Rocky. These are
  approach positions, not drain counts.
- Host and Rocky passed 20 regular tests and both extended checks,
  including 338 trials each without automatic recovery. Installed and
  running SHA-256 matched the tested guest build
  623b5cbf83d965752c0a389916bff9c57a97bdd8fb32d317eb0d08e823eb51ab.
- Pending owner review of the center approaches and multiball timing.

## Revision 13 • upper rallies and multiball feeds • superseded

Owner playtesting found repeated empty launch circuits, a difficult
rebound shot and immediate outlanes on multiball. Build 1a9a1de is
running in Rocky Workspace 1. [Live plunge](evidence/revision-13.jpg)
and [shots](../../../applications/pinball/README.md).

- Added three pop bumpers, varied cap sizes, added four powered wall
  faces, a moving divider tip and a five-hit lamp and sound bonus.
  The wall angles vary with time, keeping the simulation reproducible.
- Widened the left mouth. The right inlane sweep found 14 timings
  that scored on the pocket bumper, including ten consecutive ticks.
- The open vortex spirals down for 180 physics ticks. The release test
  follows both balls into flipper contact. The port speeds were chosen
  from a sweep of 30 candidate velocity pairs.
- In 145 host launches, zero-hit upper passes fell from 118 to 3.
  First crossings of z=930 in the outer 60 mm fell from 98 to 20.
  Rocky measured 5 zero-hit passes and 20 outside crossings. These
  counts measure first approaches, not full-game drain rates.
- Host and Rocky release builds passed 20 regular tests and two extended
  checks including 338 trials without automatic recovery per platform.
  Verified launch and scoring in QEMU and reset the game. Build, installed
  file and running process SHA-256 matched
  530c160ff6c4c1ec3c2aa6ccff09cc849f6735fa6de0da084e31890eadb1b8e2.
- Pending owner review of rally length, pocket aiming, sound balance
  and whether the two feeds give enough time to react.

## Revision 12 • open vortex • superseded

The owner approved the Open-vortex layout for implementation. Build
2548fd4 replaces the orbit and vault layout. Keep the middle open for
review. See [Rocky in play](evidence/revision-12.jpg) and the
[controls and shots](../../../applications/pinball/README.md).

- The native ready frame matched the approved PNG byte for byte on the host.
  The running Workspace 1 process, installed game and Rocky release had
  SHA-256 451c1b4b8a0f7eaafa3657a735ecc4f6323d63be66f279e4a1beb78574fd6367.
  Verified launch, score, save, left and paired right bats, and restart in QEMU.
- Host format, Clippy, architecture and QEMU checks passed. Host debug,
  host release and Rocky release passed 18 tests each. Both release
  builds passed the separate 338-launch audit with zero automatic searches.
  A sideways impulse fixed repeated radial contacts in the left pocket.
- Simulation covered 135 divider feeds, 75 rebound entries, 24 vortex
  directions and 17 direct left-flipper timings that released both balls.
  These are bounded checks. Review the shot difficulty, pocket exits,
  two-ball pacing and audio in person before accepting or changing the table.

## Revision 11 • foundation and orbit variation • superseded

Build 5fe8498 is installed and running in Rocky Workspace 1. The release
and process hashes matched. [Live gate](evidence/revision-11.jpg) and
[shot card](../../../applications/pinball/README.md).

- Removed floor graphics and labels. Raised the drain by 66 mm, shortened
  the plunger spring and reframed to 560 × 680 with unchanged flipper and
  inlane geometry. Inspected the deployed window for lower clearance.
- The old accelerator erased entry speed and the exit discarded spin.
  Retain part of both while still guiding the return. Repeating the same
  loop diverts the ball into the jets. Switching shots earns a timed bonus.
  Verified both gate positions and the bumper award on live plunges.
- Architecture, format, Clippy, debug and host and Rocky release checks
  passed. Each release suite passed 16 tests. Separate 338-trial audits
  on each platform triggered zero searches. Active play recorded 67 host
  and 57 Rocky combos. Trials are bounded and cannot judge enjoyment.
- Await owner feedback on framing, catch timing and whether the route
  changes reward deliberate shots. Keep artwork on hold.

## Revision 10 • shots first • owner playtest required

Revision 9 rejected for layout and feel. Retire that table. Keep the native
runtime, Rapier, audio and player projection. Bound this review to a new
two-flipper whitebox, before adding art or further mechanisms.

1. Sweep repeatable feeds for seven distinct shots. From left to right
   these are the left orbit, spinner climb, three independent drops,
   kickout climb and reverse orbit. Verify the exposed vault separately.
2. Trace full loop exits and subsequent playable returns. Test consecutive
   shots under normal gravity without teleporting between opportunities.
3. Separate a fast perimeter circuit from an asymmetric raised interior
   with bumper rebounds on one side and a controlled kickout on the other.
4. Drop the physical bank to open the vault. Offer a guaranteed base award
   and optional increases for risky shots. Reset hardware only when clear.
5. Share the cabinet, rail and elevation dimensions with physics and
   perspective projection. Inspect the alternate camera and ball clearance.
6. Deploy an unthemed playable build to Rocky. Check host and guest tests,
   launch sweeps, live controls and sound. Record misses and limitations.
   Stop for owner judgment of aim, return rhythm and risk versus reward.
   Passing simulations alone cannot establish that the table is fun.

### Revision 10 • ready for owner playtest

Rocky Workspace 1 runs 1e6fa0e. The installed process and release build
matched SHA-256 `3f8d9875c0d364c883333bf146c0afa7ee0a7d086343ffb303e48ad336d6c34e`.
[Shot card](../../../applications/pinball/README.md) · [Catch](evidence/caught10.jpg) ·
[Drop 3](evidence/feed1.jpg) · [Inspection camera](evidence/side10.jpg).

1. The repeatable 400 mm/s inlane test checks seven scores and the
   unlocked eighth shot. Contacts before the shot line are restricted
   to the deck and striking flipper. Both loops pass offsets 202–210.
2. Both directions returned the same ball to a second scoring flip.
   Reduced blade overrun and damped rolling on raised rubber. Both
   caught and released. Powered orbit rollers aid entry and exit.
3. Spinner and raised jets on the left, timed kickout on the right.
   Two Rocky recovery events led to widening the upper-left passage
   and shortening bumper cooldown. Both slow starts have regression tests.
4. Individual drops open a separate physical door. The vault test paid
   100,000 once and reclosed. A drain risks boosts up to 200,000.
5. Shared floor climbs 32 mm. Both views fit the rails. Adjusted the
   inspection camera after seeing clipping and overlapping labels.
6. Host architecture, format, Clippy and debug checks passed. Host and
   guest release suites passed 14 tests plus the separate audit each.
   Over 169 idle and 169 timed trials per platform there were zero
   searches after the correction and 20 host / 19 guest vault collections.
   Captured distinct stereo channels at 44.1 kHz before the final
   label-only correction. Verified live launch, left catch, drop 3 and
   restart. Scripted release and re-flip missed in QEMU despite passing
   the deterministic catch-to-center test. The live drop used the moving
   feed. Check timing by hand before accepting this table.

Await owner judgment of called shots, return control and vault strategy.
Keep expansion, multiball and artwork on hold.

## Revision 9 • direct ramp shots and player perspective

Keep the five flippers, missions and open upper exit. Align two ramp
entrances with the opposite main flippers, verify direct feeds without
relying on deflections, and deepen the default player view. Commit the
geometry and tests on the current branch, then record host and Rocky
suites, sweeps and deployed frame. Owner reviews shot feel and depth.

### Revision 9 ready for owner review

[Rocky Workspace 1](evidence/revision-9.jpg) runs 9856336.
The installed process matched the release SHA-256
`0aba6c8088fe0c96d538898da986c0e8d4308d16ebe936bb3640a292d8877797`.

- Applied [straight shot planning](https://missionpinball.org/latest/physical_building/layout_considerations/)
  and studied [opposite flipper feeds](https://www.pinballnews.com/games/spiderman/index5.html).
  The late right flip feeds the green lane. The late left flip climbs the
  new vault incline. The silver chute stays removed.
- Host architecture, formatting, Clippy and debug checks passed.
  Both release suites passed 22 tests. Each side has at least ten
  consecutive successful input ticks at 240 Hz with a 400 mm/s feed,
  excluding bank shots before the mouth. Entry speed changes timing.
  The camera test requires over 35% near-to-far ball enlargement.
- A Rocky replay found a stall on the green divider. Reproduced at
  (45.29, 127.78) mm and added a slow contact kick and regression.
  The final separate release audit passed 169 idle and 169 automated
  launches per platform without ball search. Host and Rocky completed
  19 and 23 final shots respectively. These are bounded trials.
- Confirmed two left and three right blades in live frames, launch,
  restart and stereo output in QEMU (44.1 kHz, peak 5941).
  Next step is owner playtesting both late shots and judging depth
  and control. Acceptance remains open.

## Revision 8 • upper game and shot strategy

Remove silver return chute, keep green left lane, add upper right flipper
while retaining mid-right and lower pair. Use visible shot sequences and
distinct rewards to guide play. Verify five blades, upper shots, mission
progress, payouts and live controls on the current branch using the same
host and Rocky checks. Commit game and tests then deployment evidence.
Owner reviews difficulty and feel.

### Revision 8 ready for owner review

Build 83118fc installed in Rocky Workspace 1. [Right button held](evidence/revision-8.jpg)
and [shot card](../../../applications/pinball/README.md). Before launch
choose Breach for a growing vault award or Rescue for an extra ball.
Complete both in either order to light the 500,000 base center shot.
The two upper blades drain through an open gap. The green lane remains.

- Host architecture and pinball checks passed, including formatting and
  Clippy. Host and Rocky release suites passed 21 tests each including
  control mapping, mission orders, extra ball on turn three, jackpot,
  open exit, specialty shots, ramp timing and previous checks.
- Adjusted upper feeds and jet spacing after stalls. Closed a gap at the
  green lane where the first Rocky sweep triggered recovery. Added a
  slow-ball test at the new tip. All 338 final launch trials per platform
  completed without searches. Host timed play recorded 43 super jackpots
  and 108 trials earning an extra ball. Rocky recorded 49 and 114.
  Idle play earned neither. Results cover scripted play up to 45 seconds
  or next serve, with 13 consecutive ramp timings in the host shot scan.
- Live executable SHA-256
  `84e8e6d892aa31f04c0982d9a59f3c587559da36969e1b452952e455cf927dec`
  matched the Rocky build. Verified two left and three right flippers,
  both mission prompts, launch and scoring. QEMU capture had 167936
  stereo frames at 44100 Hz with 28087 differing channel pairs.

Owner playtest remains pending for mission clarity, challenge and balance.

## Revision 7 • owner playtest changes

Replace the fork with one slim rightward return, add a raised breakable
bank, more round jets and a repeatable left ramp shot. Build a visible
choice between vault collection and further upper shots. Preserve the
specialty shots, side bank and multiball. Commit gameplay and tests on
the current branch, then record deployment. Verify consecutive right
flipper timings, target reach, payout progression, chute direction and
the existing host and Rocky suites, audits, live frame and audio.
Owner reviews playability. Revision 6 evidence below is the baseline.

Build 784c1a6 ran in Rocky. [Live frame](evidence/revision-7.jpg).
Both suites passed 19 tests and 338 replays each without searches after
clearing the jet gaps and feeding stalled balls off the right pivot.
Host right blade reached the ramp on 13 consecutive timings. QEMU launch,
stereo and both pairs verified. Owner superseded chute and strategy.

## Approved revision 6 • build and test

Owner approved [this table](mockups/revision-6.jpg) for implementation.
Stay on the same native branch. Commit layout, mechanisms and replay
tests together, then record Rocky deployment evidence. Check upper-left
and mid-right shots, side targets, one-way entry, three-way waterfall,
five spinners, active rails, rounded lower slings and drains. Verify
host and guest suites, shot and launch sweeps, live frame and sound.
Review stays with the owner. Minor tuning may follow.

### Revision 6 deployed for owner playtest

[Running Rocky frame](evidence/revision-6.jpg) · [Controls and shot card](../../../applications/pinball/README.md)

Approval checkpoint fe59ef6. Native implementation and replay tests 761d30e.
The live table uses the approved layout with staggered upper jets and a
higher bullseye to clear the shot from the raised flipper. The single
right deflector supports the cross-table shot. Five spinners, active rails,
rounded slings, one-way shooter gate and three physical descents are live.

- Host architecture and pinball checks passed including formatting and
  Clippy. The shot card release suite passed 18 tests on both host and
  Rocky, including the specialty flippers, all three drops, gate, spinners,
  vault, charge, multiball, jackpots and drains.
- The separate release audit ran 169 strengths twice per platform, idle
  and timed, up to 45 seconds each. Rocky timed pull 132 originally wedged
  two balls at the right outlane. Added a short spring pulse for stalled
  multiball pairs there and mirrored the regression test. Final sweeps
  recorded zero ball searches. Timed Rocky trials recorded 36/105/26
  waterfall passages, 123 multiballs and 747 jackpots. Host counts were
  36/105/27, 133 and 715. Long trajectories vary by platform.
- Installed and relaunched in Rocky Workspace 1. Running process SHA-256
  `0dc3b1eabfe1dd6442a146d50ce93a3c6aa448610cf9704e744e7fe012ebe226`
  matched the release binary. QEMU Space launch and left/right inputs
  moved both pairs and scoring advanced from 625 to 1225. Captured 131584
  stereo frames at 44100 Hz with 34887 differing left/right samples.
  Reset to a fresh game.

Technical checks passed. Next step is owner playtest of shot timing,
difficulty and sound balance. Gate stays open. Earlier records follow.

## Previous gameplay rebuild

Owner explicitly replaced the artwork and mockup requirement. Start the
board, rules and visual presentation over. Preserve the native GTK host,
Rapier runtime and Rocky audio integration. Previous edition at c1031ab.
Stay on the current gate branch. No artwork or mockup round in this pass.

- Check player perspective, raised surfaces, smaller relative ball and
  hardware dimensions and clean readable action in a running guest.
- Build dense connected zones. Test climbing and descending, live jets,
  rail feeds, flippers, banks and drains with fixed input replays.
- Demonstrate attainable multipliers, multiball and jackpot with a clear
  next shot. Assess idle survival, control and recovery.
- Couple moving parts, lamps and impact audio to device events. Verify
  PCM, host and guest suites and inspect deployed play at normal size.

Plan commits for the playable rebuild, tuning and guest evidence. Iterate
until the objectives are demonstrated. Owner reviews feel and retains gate
acceptance. All design instructions below are historical.

## Gameplay checkpoint for owner review

Gameplay implementation de953a1 follows the approved reset in 056a015.
The owner refined this pass to remove red side paths and bumpers, compress
the upper field, give it a matching pair of flippers, remove the second
ascent and use the middle for active devices. The rightmost tube is the
launcher. The left ramp returns to six raised jets. Seven middle jets,
three speed-sensitive spinners, two banks, a vault and a lock feed scoring.
The playfield and dynamic elements share the physical coordinates. Final
artwork remains deferred. See the [shot card](../../../applications/pinball/README.md)
and [live guest frame](evidence/playfield.jpg).

### Verification plan and results

- Host `make architecture-check` and `make pinball-check` passed including
  formatting and Clippy. Host and Rocky release suites each passed 13 tests.
  Run the shot card commands to repeat. Both lower blades reached every
  target and the lock in a sweep of 120 delays per blade. The upper pair
  returned feeds into jets. Tests cover the vault hold and ejection, spinner
  scoring and expiry, multiball, jackpot, saves, weak pulls and game end.
- The separate audit passed on both platforms. In 169 idle and 169 timed
  launches per platform no ball search fired. Idle play started no multiball.
  Timed play started 55 multiballs with 317 jackpots on the host and 69
  with 403 jackpots on Rocky. These count events, not distinct games.
  Tests use controlled feeds for individual rewards because identical
  pulls diverged in long rallies across builds. The sweep verifies
  attainability without promising identical rallies or human difficulty.
- The sweep exposed a vault roof trap, a deck seam and repeated sling
  rebounds. Reprofiled the roof, reduced contact tolerance and changed
  sling power and rearm time. A local ball search remains as a fallback.
- Installed the tested binary and verified the running process SHA-256
  `e5d8614569bb85060abada38e0435570426e09627f8de7f51cb892118316c4a9`.
  QEMU input and frames confirmed launch, scoring and both paired controls.
  Capture recorded 108032 stereo frames at 44100 Hz with peak 7372 and
  28108 frames differing between channels. This verifies signal, while
  mix quality and play feel remain for live review.

Next action is owner play review in Rocky. Gate stays open for acceptance.
Reload .agents/skills/hdae-development/SKILL.md and the project checkpoint
after a context shift.

## Historical implementation • approved mechanical concept

Owner approved [the mechanical reference](mockups/mechanical.jpg) and
[placement study](evidence/reachability.md). Preserve lighting. Remove
the entire side console and its hit region. Use a narrow score and stats
header above the playable table. R restarts. This supersedes earlier
concept holds and sidebar requirements. Goal is visual and functional
equivalence on Rocky, with final owner review.

Commit sequence: approval record, native table geometry and rules with
shot tests, cabinet rendering and header, playtest adjustments and evidence.
Compare the real frame to the art, verify each station and failure path,
run host and guest checks, redeploy to Workspace 1. Do not close the gate
without owner acceptance. Baseline 824bd13 remains available in Git.

### Revised cabinet • owner review pending

Owner rejected the earlier visual match. Compare the [approved reference](mockups/mechanical.jpg)
to the Rocky [idle cabinet](evidence/registered-cabinet.jpg) and
[raised flippers](evidence/registered-flippers.jpg). The owner requested
the 35 px stats strip in place of the illustrated console.

Local build 236ba2d fits the reference enamel, rider, silver ramp, mine,
Mesa, red slings and apron to the player camera. The printed finish is
view-specific. V exposes the physical rig without that finish. Live balls,
blades and targets retain collider depth. The rear deck tapers more, the
launch bend and return have physical guides, and the derrick is left of
the turbine to retain the proven wall feed. The turret sits at the exit.
These are deliberate differences. Check alignment in play, particularly
around the ramp and the two rear returns. No visual acceptance yet.

Host make pinball-check and release library tests passed (38 each).
Six architecture tests passed. Rocky release passed 38 tests. The running
Workspace 1 binary matched the guest build SHA-256
425a2f3fc4b19c993c249378759aff022dd5acb94204802e4cc57d068c54b606.
Observed right blade pair, launch and 750 orbit points, then restarted.
The new regression checks six target faces, six jet flashes, plunger
travel, registration bounds and stable rider artwork. Audio and the
long soak were not repeated for this finish revision. Next step is owner
comparison and playtest. Keep the gate open.

### Earlier implementation and Rocky review

[Live 1280 × 800 frame](evidence/rocky-mechanical.jpg) · [Shot card](../../../applications/pinball/README.md)

- Local signed-off history includes 2769f04 (approval), f6b26d7 (geometry
  and rules), 915a54b (turbine and mine clearance), e760476 (cabinet,
  score strip and return interlock), 75b2acd and 1a87a2e (finish and
  upper blade occlusion). No push. The playable build is installed and
  open in the running Rocky Workspace 1. Running process and guest build
  SHA-256 matched 961e76ad3e9b059a1eaf272fa79b2ef3ca80b5fe5c07e1392cbe4ed417b00b96.
- Real depth increased by 140 mm. The approved artwork supplies mounted
  details and enamel. Live controls, contacts and chrome use projected
  Rapier geometry. The 520 × 712 canvas includes a 35 px header. The
  silver approach is straighter than the illustration to retain the
  measured shot window. The right wall feed needs a clear opening below
  the lift. The two upper decks have different spacing from the painting.
- The mine and Satellite use timed underground transfers. The exposed
  derrick guide follows the same curve used to move the ball. The Satellite
  return feeds the Mesa split. Reactor accepts a rear skill shot or the
  Accelerator after all three keys. Keys and dropped banks carry across
  turns, timed awards expire. A game restart resets progress.
- Host and Rocky release suites passed 37 tests. Host make pinball-check
  passed, then the final guide change passed the expanded debug render
  test, release suites, formatting and strict Clippy. Architecture and
  QEMU host checks passed. Guest launch used the shell launch command
  after a direct SSH display launch failed. Observed launch, orbit score,
  both lower blades, upper blade and restart. Rechecked the upper blade
  above the outlet on the final build. Audio cues were not auditioned.
- Open ramp 60/390, longest 14 consecutive ticks. Separate fixtures cover
  six faces, all bank masks, both deck exits, catches and timed wall shots.
  Plunger replays 130/605, 117/584 and 143/598 cover the shield, mine and
  Satellite. With keys pre-earned, 171/598 and 211/605 reach multiball
  and the latter collects jackpot. These are separate replays, not a
  demonstrated single human game.
- The opt-in release stress matrix passed all 9,709 trials on the final
  physics after trapping above the Accelerator (124/623 and 141/612)
  and behind the closed Mesa bank (177/611). Regressions retained.
  Only presentation changed afterward. The sweep samples lead-ball
  motion and does not guarantee all possible multiball encounters.
- Next action is owner review in Workspace 1 for feel, difficulty, sound
  and visual agreement. Keep Gate 5.6 open until explicit acceptance.

## Previous review boundary — mechanical layout and discovery

Preserve playable baseline 824bd13 on this gate's branch. Owner feedback
supersedes the previous density target. First study actual shot envelopes,
clearances, misses and returns. Then produce a concept for review. Stop
before changing the playable machine. Commit brief, evidence and artwork
separately with sign-off. No new engine, alternate renderer or deployment
in this design step.

- Make the entire mechanism family and ball roughly 15–20% smaller in
  apparent scale. Add real playing depth and use both rear shoulders for
  activities. Perspective alone adds no capacity. Keep readable lamps,
  instrument panel and full lower flipper coverage. Slim triangular
  slingshots must leave working inlanes and separate visible drains.
- Give the narrower 2× High Mesa entrance a natural shot from the right
  blade. A bank of three physical drop targets blocks it until cleared.
  Right bank opens the mine. Keep the derrick lift and low rolling turret.
- Recess the upper right blade along the wall. A passive feed continues
  down, a timed stroke shoots across to Satellite Station. Completing
  all three destinations reveals Reactor multiball and a jackpot.
  Telegraph secrets with moving hardware, localized lamps and panel cues.
- Keep the native shared physics/render geometry, theme data, audio,
  Space pull, cradles, nudge, low returns and original frontier art direction.
  Earlier results below describe prior builds, not proof of new geometry.

### Verification plan for this revision

Measure loaded and open approaches from actual blade feeds. Require each
target individually, repeatable timing windows, weak rollbacks, clean
bypasses, gate resets safe under multiball and documented exits. Replay
full launches and test every unlock and award once. Recheck host and Rocky
suites, then redeploy the approved implementation and review it in motion
at 1280 × 800. A concept image cannot pass gameplay or visual acceptance.
Only the owner accepts this open gate.


## Current objective

Deliver an Outpost machine that matches the approved Frontier mockup in
look and feel and plays like a physical pinball table. Review the actual
Rocky Workspace 1 build at normal window size, at rest and in motion.
A rules demo, a gray test rig or a painted board with mismatched contacts
does not meet this goal.

### Quality criteria

1. Compare the live frame with the approved Frontier reference in
   applications/pinball/data/mechanical.png. Preserve the player perspective,
   physical depth and occlusion, western radio station and space skyline,
   dark enamel, copper trim, teal and amber routes, lit targets, ivory bats,
   legible steel ball and narrow score header per owner revision. Explain layout
   differences needed for real clearance and the extra upper deck.
2. Check control in motion. Short pulls roll back, harder shots climb,
   the blades respond promptly and repeatably, the ball can be caught,
   and lanes deliver to the blade instead of burying it in a hinge. No
   cosmetic rails, automatic relaunches or scripted paths through obstacles.
3. Demonstrate shots from actual flipper contacts. Include both decks,
   both return paths, every target, the kickout and all timed rewards.
   Check for stalls and immediate drains across launch strengths. Verify
   that light and sound feedback corresponds to real scoring events.
4. Iterate on observed defects before handoff. Record live evidence, test
   coverage and remaining subjective questions separately. Leave final
   visual and gameplay approval with the owner.

### Earlier feasibility checkpoint

## Source and scope
The owner requested a fresh branch, preserving audio and desktop fixes, and
approved a physics-first restart. The previous exploratory table remains in
the original worktree. Start with one runnable, untextured gravity experiment.
Do not import the projected table, masks, guided paths or legacy physics.

## Acceptance and verification
- Exercise the Rocky virtio audio path and degraded playback tests.
- Drop a real sphere onto a raised ramp. It must leave the edge under gravity,
  land on the lower deck and strike a stop without a path script.
- Draw from the same rigid transforms and dimensions. Change the viewing
  angle during the run without changing physics. Verify repeatable simulation
  with fixed steps and a bounded live demonstration on Rocky.
- Run make pinball-check, architecture-check and qemu-check. Open Pinball
  in Workspace 1 and use Space to replay and V to change the view.

## Decisions and limits
Evaluate Rapier with the existing native GTK window and CPU rendering first.
No acceleration requirement, gameplay, final engine commitment or decoration
at this checkpoint. Retain optional sound and no network use in the app.

## Delivery and review
Branch hdae/5.6-pinball-3d from origin/main 754e11c. Separate QEMU support
from the experiment. No PR until requested. Human review before proceeding
to physical flippers and plunger.

## Evidence and limits

- The QEMU harness, provisioning and its contract test match 21d7473.
  Commit e06e0de preserves these separately from game code.
- Six tests passed on the host and in a Rocky release build. Two independent
  simulations agreed at every 1/240 second tick through flight and rebound.
  Both camera tests use ray intersections with Rapier colliders.
- Strict Clippy, architecture checks, QEMU host readiness and harness checks
  passed. The running binary matched the separate guest build in ~/pinball3d.
  The existing Workspace launcher started it. Side view paused at 0.525 s,
  and player view showed the ball on the lower deck at 1.708 s.
- Observed aplay and RUNNING on the guest virtio PCM during replay.
  Host speaker output was not independently confirmed.
- The CPU renderer proves the geometry approach for this small static rig.
  Full table frame rate and Bevy remain unevaluated. The existing session
  already included the Pinball launcher. No clean VM reprovision was done.

The owner subsequently directed development of the Frontier table.

## Owner-directed Frontier iteration

The owner requested implementation of the High Mesa, Accelerator and Beacon
proposal after the ramp demonstration. Continue on this branch and keep
human review open. The playable shot card and proposed timing values live
in applications/pinball/README.md. Use the approved western space frontier
art for the cabinet. Retain the native 3D simulation and both camera views.
Verify flipper routes, the raised deck and both exits, capture and ejection,
timed protection, multiball and jackpot logic. Redeploy to Rocky for review.

## Frontier acceptance checklist

| Area | Required evidence |
| --- | --- |
| Controls | Variable launch, responsive flippers, pause, restart and nudge in the native app |
| Geometry | Camera reads Rapier shapes, no guided ball splines, real elevated surfaces and open returns |
| Shot access | Replay shots off both flippers and identify taps that reach each bonus and star |
| High Mesa | Right flipper feeds the left ramp, three jets, two rollovers for 2×, two distinct exits |
| Accelerator | Left flipper feeds the right lane, visible charge sequence, rising sound, spoken countdown, ejection toward jets and third capture multiball |
| Beacon | Three drop targets raise physical timed protection, then retract and reset |
| Overdrive | Both objectives in either order light the mine, double points and expire or award the jackpot |
| Presentation | Western space frontier cabinet, readable score and progress, visible ball, audible effects |
| Delivery | Host tests, Rocky release tests, application launch and live controls. Record what remains for human review |

## Owner review procedure

Open Applications → Play → Outpost Pinball in Rocky Workspace 1. Hold Space
and release. Aim across the field from each blade. Use V to inspect the
deck heights, P to pause and R to restart. Compare both exits and the
Accelerator return with the shot card. Report any visually impossible
contacts, unplayable shots or unwanted stalls. Only the owner accepts this
gate. This work does not authorize a push, PR, merge or release.

## Frontier review build • 2026-12-18

**Open for owner review.** Gameplay revision `6fc5686` on
`hdae/5.6-pinball-3d` is installed in the running Rocky guest. The
launcher in Workspace 1 opened the native GTK application. The process
executable compared byte for byte with the new guest release build.
The guest overlay is ephemeral. For another clean session use
`make qemu-test` from this worktree.

### What to try

Hold Space for about ¾ second and release. A quick tap returns to the
same plunger without spending a turn. Catch the ball with a raised blade,
release it and time the next flip. Follow the teal arrows from the right
bat and amber lamps from the left. The bright radar dot follows each ball
and the star marks a suggested shot. Try the three sheriff targets, watch
the physical post rise, then shoot the mine during Overdrive. Press P and
then V to inspect the height and position of the same paused ball.

### Evidence

- Host debug and release and Rocky release each passed 19 Pinball tests.
  Formatting, Clippy with warnings denied, six architecture tests,
  `make qemu-check` and `tests/check-qemu-harness.sh` passed.
- The release sweep sampled 81 plunger strengths and 37 repeated-flip
  cases. The extended host test passed all 9,709 timing combinations
  on the revised build and again with the committed test harness.
  The earlier diagnostic flagged 46 candidate stalls. It compared the
  final position after release, which could count a ball that moved
  away and came back. The final test monitors travel throughout the
  release period. This is a bounded check of the lead ball.
  See the [shot card](../../../applications/pinball/README.md) for commands.
- The first sweep exposed balances over the hinges and a fast ball clearing
  the rear bank. The revised returns slope onto the bats and the transparent
  glass bounds the jump. A physical ball-search pulse handles prolonged
  confinement. Tests cover a held catch, its release, an intentional
  temporary post, and a balanced ball. A stale contact after a multiball
  drain previously crashed the simulation. The regression drains one of
  two touching balls and verifies the other keeps playing.
- QEMU exposed virtio sound and the harness confirmed CoreAudio playback.
  In the game the guest reported active ALSA playback and aplay processes.
  The tests inspect generated audio levels, including the three countdown
  words. Human judgment of clarity, mix and latency is still pending.
- Live checks included both blades, launch, scoring, bumper illumination,
  radar motion, pause, camera change and restart. In the two paused views
  the ball was beside the upper-right jet and the display read 2,000.
  The most complex bonuses were exercised through automated physics
  replays. Human playability and visual sign-off remain open.

### Reproducible shots

These are test fixtures in `applications/pinball/src/tests.rs`. The first
five start with a rolling feed at Z 578, X 128 or its mirror, and downhill
velocity 210 mm/s. Delay is in 240 Hz ticks before pressing the blade.
The simulation handles every subsequent contact.

| Blade | Inward speed (mm/s) | Delay | Observed |
| --- | ---: | ---: | --- |
| Right | 240 | 51 | Mesa left exit |
| Right | 440 | 41 | Mesa jets, both rollovers and right exit |
| Left | 300 | 50 | Accelerator capture |
| Left | 500 | 23 | Mine kickout |
| Right | 180 | 6 | All three targets and raised post |

The full-game tests begin with a served ball. A 219-tick pull and a flip
threshold of Z 604 produce multiball, protection and a mine jackpot.
A 115-tick pull and Z 601 exercise multiball and protection. The controller
only presses the flippers after launch. Rapier enhanced determinism and a
common math implementation keep the fixtures reproducible on both systems.

### Visual comparison and limits

Compared the running 1280 × 800 guest against the supplied Frontier art.
The live cabinet uses its space-western skyline, enamel lettering, mesas,
cowboy panel and brass trim. The player camera looks down the tapered
field. A second oblique view is for inspecting contacts. The teal climb
is straighter and the upper deck wider to fit three extra jets and two open
drops. The amber lane terminates in a capture and kickback beside the jets.
The glass, rounded bats, walls, raised floor and drops are simulated in 3D.
The panel, lane lights and painted inserts are decorative or informational.
The scoops use timed sensors, and reserve balls enter above the deck. There
is no modeled underground ball transport. The hardware has simpler shading
and less ornament than the reference. No claim of an exact visual match
or stall-free play for every possible input.

## Owner revision • Oil Strike

The approved derrick concept supersedes open Mesa falls, the sheriff print
and arrow treatments above. Keep both Mesa feeds but catch them inside a
low sweeping launcher. Release tangent to the lower surface with rolling
spin and no drop or vertical kick. Test the sweep, timed button and fallback.
The mine feeds a single illuminated lift cycle then a shot at the upper
right blade. Keep the skill ramp, drops, post, multiball and jackpot.
Verify new fixtures, both cameras and the Rocky build before owner review.

### Oil Strike review build

Supersedes the earlier shot fixtures and reference. The approved art is
now the Frontier atlas. The silver ramp stays straight to match its
physical incline. The derrick shares the rear right capture station to
keep the plunger orbit clear. Both Mesa mouths feed a single sweeping
cannon. The transfer through the housing and the mine tunnel use timed
holds. Surface travel is simulated. Cabinet trim and mechanisms include
projected artwork. The theme settings are compile-time data.

Host debug, host release and Rocky release each passed 25 tests. Strict
Clippy, formatting and six architecture tests passed. The release tests
cover all 360 sweep ticks with zero vertical launch speed, rolling spin
and 12 follow-up steps, delayed firing behind another ball, a held button
and timeout. The mine test checks one rise and fall, returns to the upper
blade and flips back across the table. The rear lane stalled with a
separate tower base. The shared station passed 81 launch strengths and
37 repeated-flip cases. The longer historical soak was not repeated.

Rolling feeds (side, speed, delay) are right 240/51 and 440/41 for both
Mesa mouths, left 450/31 for the accelerator, left 150/5 for the mine
and right 210/5 for protection. Plunger replays use 150/605 for multiball
and 123/604 for the jackpot. Both raise the post.

Rocky Workspace 1 launched the installed release via Outpost Shell. The
running binary matched the guest build. Observed live launch and reset.
Device cycle verification used automated physics tests. Owner review
remains open for feel, artwork and sound. See the updated shot card.

### Cabinet density revision following owner review

Owner rejected the sparse Oil Strike presentation. Supersede the straight
incline and small clipped illustration with a curved physical ramp, a
full playfield print, closer framing, detailed switches and lamp banks.
The ramp must leave room for the steel ball and preserve both turret feeds.
Keep the original review boundary.

- Shared channel limits drive the silver surface, edge trim and physics.
  The first curve sent incoming balls back down the ramp. Reshaping the
  rear guide and shifting the first jet restored both feeds. Right blade
  fixtures are now 240/51 and 460/40. The latter lights both pads.
- The three approach switches and bullseye add a playable scoring sequence.
  Plunger fixture 123/604 collects Dead Center and the mine jackpot.
- Host debug and release and Rocky release passed 27 tests. Formatting,
  strict Clippy and six architecture tests passed. No extended soak this pass.
- Verified the running Workspace 1 executable against the guest release,
  inspected the 1280 × 800 cabinet, launched, operated the right blades
  and reset. The mockup has a longer left sweep and a more centered derrick.
  The live version retains space for the bank and rear orbit. Owner visual
  and play review remains pending.

### Smaller hardware and accessible High Mesa

Owner requested a denser table and a reachable 2× entrance. The mouth
now flares to 142 mm, the raised deck is 32 mm high, and a driven roller
helps uphill crossings. A turquoise tip mark cues the shot. The ball
diameter is 24 mm, jet radii are 12 and 17 mm and the main blades retain
their reach. A second spinner and paired return switches add scoring.

Across six feed speeds and 65 right blade delays each, successful climbs
increased from 16 to 48. The longest run increased from 4 to 14 ticks
at 240 Hz. These are simulated timings, not human odds. The release
regression checks roller engagement and Mesa arrival. A settled right
catch followed by release and a flip after 206, 210, 216 or 222 ticks
also reached the deck. Current feed fixtures are right 240/48 and 260/62,
left 280/33 and 200/37, right 240/24 for protection. Plunger replays
110/583 and 123/605 demonstrate multiball and jackpot respectively.

Host debug and release and Rocky release passed 31 tests. Formatting,
strict Clippy and six architecture checks passed. Verified the visible
Workspace 1 process against the installed guest build and inspected its
1280 × 800 frame. Review remains open for human timing and visual density.

### Mechanical study evidence

Brief committed in ba255f4. [Shot study and reproduction](evidence/reachability.md)
records the open and closed fixtures, six individual target faces, passive
and active wall feeds, rejected layouts, reserved rear volumes and remaining
risks. The study supports placement only. No gate passage or approval.

### Concept review following study 41a0fc2

[Mechanical layout concept](mockups/mechanical.jpg) keeps the rear shoulders
active, the HUD alongside, the six drop faces visible and the center open.
Rejected the first illustration's transverse fence and posts in the Mesa shot.
Use the study for dimensions. The art understates the inlane dividers and
omits the guided derrick discharge. Keep the physical guides, fit the mine
roof below the cross shot and prove the spinner and Reactor connections in
the rig. Next action is owner review of placement and progression. Do not
implement from pixels or replace the currently installed game before review.
