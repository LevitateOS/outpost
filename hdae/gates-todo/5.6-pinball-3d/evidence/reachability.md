# Frontier mechanical layout study

Design review only. The playable reference is 824bd13. A temporary copy of
its actual Rapier rig tested placement before illustration. No change to the
installed table. Positions are millimetres from the rear left, x rightward
and z downhill. The shooter occupies x400–444. Measurements use the existing
24 mm ball, 95 mm blades and 240 Hz physics. Retain this control geometry
as the starting point. All new dimensions below are proposals.

## What the player can shoot

| Player action | Measured result | Design consequence |
|---|---|---|
| Right blade to left 2× | Baseline 48/390 climbs. Of those, 44 first crossed z374 at x47–113. Narrow version 58/390. Combined open version 59/390, longest run 14 ticks (58 ms). | Move the mouth center from 71 to 80. Guide edges x32–128 at z374 and x14–96 at z346, then x0–74 at z320. Keep roller above the lip. A weak return must clear the retracted faces. |
| Right blade to three raised Mesa targets | 11, 28, 27 isolated first contacts from left to right. Example speed/delay pairs 300/56, 180/55, 180/45. | Faces centered x50,80,110 at z374. All three descend flush. After partial clearance a separate interlocked threshold stays up. |
| Left blade to three raised mine targets | 35, 27, 8 isolated first contacts. Examples 180/48, 180/55, 240/3. | Centers x244,274,304 at z440. Keep the outer face lit until hit. Fewest samples on that face, retest with a settled catch. |
| Left blade to open mine | A bare bank allowed 18 left feeds around it. Narrow enclosure gave only 7/390 open captures. Recentered pit (282,403) and open rock arch gave 79/390, including delays 34–39 at speed 480. | Side walls x229 and 325 and rear wall z378. Keep the entrance clear of the right sling. Closed sample saw no mine entry or right Mesa climb before first contact. Test glancing rebounds and partially open states separately. |
| Mine to right blade to Satellite | Original derrick discharge failed to feed the recessed bat reliably. A guided outlet at (368,258) at 525 mm/s downhill passed x368,z381 untouched. Delays 13–20 after release crossed x144 near z329–339 (33 ms span). | Recess pivot (392,247), tip down at rest, sweep 1.571 to 0.56 rad. Remove old contacts in the return. Reserve a side-facing receiver at x144 spanning z310–358. Keep the cross shot free of raised switches. |

The receiver is a proposed flush directional scoop with a retracting shutter.
A solid box here would interfere with uphill shots. The probe measured crossing,
not capture. A 48 mm opening leaves 24 mm of center travel before trim. The
timing band is narrow. Broaden the feed window before claiming easy control.
The shortened outlet test starts at the end of the proposed guide. The physical
guide from the derrick to that point still needs to be built and checked.

## How to add depth and secrets

Extend the rear by approximately 140 mm (z−140 to 0), nearly 20% more floor
before obstacles. Framing 845 rather than 705 mm at the same height reduces
apparent scale by about 17% before perspective. Keep the flipper reach.
Use slimmer housings, smaller caps, switches, wall thickness where safe, and
compact markings throughout. Use the extra width visible beside the far deck
for playable shelves, with separate supports and returns. Preserve the central
view of the ball. Fit the 3D camera after placing the geometry.

| Zone | Input, visible mechanism, payoff and return | Check before production art |
|---|---|---|
| Far left, x0–180 | Left ramp extends into a banked rear turn. A skill rollover splits into two lit lanes feeding the three High Mesa pops. Collect both pads for 2×. Either existing exit feeds the low sweeping turret. | Two 38 mm clear lanes plus 6 mm divider fit in 82 mm. Prove both feeds, no resting shelf and rolling release with no vertical kick. |
| Far right, x244–400 | Shooter sweeps behind the derrick through a lit skill gate, down past the Accelerator spinner. Short plunge rolls back. A clean central shot through the spinner also charges the Accelerator. Release toward the main jets. | Carry the shooter divider into the new bend. Reserve 40 mm inside width for each of orbit and return. No blind intersection with the lift. Verify the central approach after moving the mine. |
| Left shoulder and rear center | Timed right bat opens Satellite. A subsurface return runs under the left ramp to a dish behind the jets. Track the ball with sequential lights. Release through a short visible loop to the center pops. | Keep a full 36 mm clear bore below the deck, well away from turret machinery. Model the lift, hold and downhill exit. Avoid an implied uphill gravity run. |
| Rear center, x180–244 | Three station lamps represent Mesa pads, mine lift and Satellite completion. Together open the Reactor door. A center spinner shot then releases two stored balls in sequence. Relight the mine for jackpot. | A 40 mm clear throat plus two 6 mm cheeks fits within 64 mm. Connect via the Accelerator diverter, never through a jet. Prevent repeat launches while active. This replaces automatic third-capture multiball if approved. |
| Lower field | Keep center rollovers, bullseye, timed save post, spinners and return awards. Use flush inserts instead of raised obstacles. Slim red triangular slings above two distinct inlane/outlane pairs. | Preserve at least 34 mm clear lanes. Inlanes must roll onto the rubber above each pivot. Outlanes drain outside the bats. Test both cradles and the center drain. |

All rear extensions and progression above are reserved space and intended
behavior, not simulated routes. Lock the mine throat and ramp threshold until
each full bank is down. Defer rearming while occupied. Test a miss at each
lip, slow descent, stalls, consecutive balls and reset. Keep earlier shield
reward on left completion. Use physical movement, local light and a short
panel prompt to reveal the next shot. No floating route arrows.

## Reproduction from repository root

Run with the host dependencies for the existing Pinball release tests.
Each invocation extracts only the pinned application into temporary storage.

```sh
probe=hdae/gates-todo/5.6-pinball-3d/tools/survey.sh
sh "$probe"
sh "$probe" narrow
sh "$probe" combined
BANKS=1 sh "$probe" combined
sh "$probe" upper
```

PATH gives blade, feed speed, delay, first uphill x at z440/410/374/346
(−1 if absent), and roller-assisted arrival. Sum last column for R. MINE
counts captures. Each blade uses six speeds × 65 delays from the existing
rolling fixture, one 30-tick press, up to 500 steps. Contacts may follow
rebounds. HIT gives blade, speed, delay, contact bitmask and center x,z.
Count only masks 1,2,4 with R x<137 and 380<z<391 or L x>225 and
445<z<457. Closed runs end at first bank impact. FEED gives delay, tick
and position at first x<144 or z>380 or ready state. Delay 100 is the
passive example. Upper probe isolates the lift and blade without enclosure
or banks. These are deterministic samples, not human success rates.
The discarded narrow mine and unguarded bank were exploratory runs.
Final acceptance needs real launches, individual drop states, full-scale
rear geometry, hot and cold returns and owner play on Rocky.
