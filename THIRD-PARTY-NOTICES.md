# Third-party notices

Outpost contains third-party software and assets that remain under their own
licenses. The Apache License, Version 2.0 applies to Outpost's original code,
documentation, artwork, and other original materials, but does not replace the
licenses identified below.

## Rust dependencies

Release source archives vendor the complete locked Rust dependency set and
retain the license and notice files supplied by each dependency. Binary RPMs
install those files under `/usr/share/licenses/outpost/vendor/`.

## Solar Journey imagery and data

Solar Journey includes NASA, USGS, JPL, Caltech, Solar System Scope, and other
credited source material. The complete source, license, attribution,
modification, and checksum record is in
[`design/solar/CREDITS.md`](design/solar/CREDITS.md). Solar System Scope assets
are licensed under Creative Commons Attribution 4.0 International. NASA and
related government imagery remains subject to the terms and media guidance
identified in that record.

## Prototype fonts

The typography prototype contains DejaVu fonts under their existing Bitstream
Vera and Arev-derived terms. Those terms are preserved in
[`prototypes/experience-gtk/assets/LICENSE`](prototypes/experience-gtk/assets/LICENSE).
The prototype fonts are not installed by the Outpost binary RPM.
