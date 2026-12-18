# Outpost Pinball · two-flipper playtest

Hold Space for about half a second and release to enter the upper
bumper bowl. At 65% power the gate switches to the full perimeter loop.
For a catch, hold Space about a second and release. Hold Left as the ball comes
around the back. Catch it near the hinge, release the flipper, then
flip again as it rolls out. Try hitting the center drop first. Wait
longer for the right loop. The ball should come back to the left inlane
for another shot. A short plunge can roll back for another try.

Use Left and Right or Z and / to flip, N to nudge, P to pause, V to
inspect the slope and R to restart. Each game has three balls. An early
drain gives one replay per ball. Pull Space again to launch it.

## Seven opening shots

| From left to right | Result |
| --- | --- |
| Left loop | A late right flip climbs around the back to the right inlane. |
| Spinner | Shoot into the raised bumper bowl. Each turn pays 250. Six turns pay 2,500 and double the vault. |
| Drops 1, 2 and 3 | Each pays 2,500 and stays down. Clear all three in any order to retract the door. |
| Kickout | The upper right scoop holds briefly, pays 3,500, doubles the vault and ejects downhill. |
| Right loop | A late left flip returns through the left inlane. |

A full loop doubles the vault and pays 5,000. Within eight seconds
hit a standing drop, shoot the spinner, kickout or open vault, or
complete the opposite loop for an additional 15,000. Repeating the
same loop before changing shots sends the ball through the gate
into the bumper bowl instead. That diversion pays 500 and clears the
chain. The launch does not count as a loop.

## Take the payout or build it

An open center is an eighth shot. Take 25,000 immediately or build it to
50,000, 100,000 or 200,000 before collecting. An unsaved drain costs the
increases. Downed targets carry across balls. A collection resets the
value and raises the targets once the ball is clear.

## Verification

Run `make pinball-check` from the repository root. In this directory use
`cargo test --locked --release --lib` and
`cargo test --locked --release --lib audit -- --ignored --nocapture`.
The audit runs 169 idle and 169 timed launches, stopping at the next
serve or 30 seconds. It checks recovery, device activity and collections.
The regular suite tests shooting from the inlanes, catching and aiming
from launch, both repeat diversions, the door, payouts and the two cameras.

This is the core playtest. Art, additional flippers and multiball are
outside this build. Judge whether you can call a shot before flipping,
control the return and choose when to risk the vault.
