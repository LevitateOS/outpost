# Solar Journey texture credits

## Earth

`earth.png`, `earth_clouds.png`, `earth_nightmap.png`: Solar System Scope's
NASA Blue Marble-derived Earth day, cloud and night maps, CC BY 4.0:
https://www.solarsystemscope.com/textures/
https://creativecommons.org/licenses/by/4.0/
Downloaded from the 8k Earth links on that page and converted to 4096x2048 PNG
for bounded resident memory:
https://www.solarsystemscope.com/textures/download/8k_earth_daymap.jpg
https://www.solarsystemscope.com/textures/download/8k_earth_clouds.jpg
https://www.solarsystemscope.com/textures/download/8k_earth_nightmap.jpg
These replace the earlier 2048-wide NASA SVS 2915 land mosaic. The renderer
combines cloud opacity, ocean reflection, night-side cities and atmospheric
scattering with the photographic maps. They are composites, not live imagery.

## Other planets and Moon

`mercury.png`, `venus_atmosphere.png`, `mars.png`, `jupiter.png`, `saturn.png`,
`uranus.png`, `neptune.png`, `moon.png`, `sun.png`, `stars_milky_way.png`: Solar System Scope texture maps,
https://www.solarsystemscope.com/textures/
Copyright Solar System Scope. Licensed under Creative Commons Attribution 4.0
International: https://creativecommons.org/licenses/by/4.0/
Source files: https://www.solarsystemscope.com/textures/download/2k_NAME.jpg
where NAME is the bundled basename above. Downloaded 2026-12-22.
Changes: converted JPEG to PNG at original 2048x1024 resolution; runtime
sphere projection, rotation, illumination and shading. These maps are based
on NASA imagery/elevation data, with enhanced colors and some filled gaps.
They are not unmodified NASA photographs.

## Presentation

Planet centers use astronomical-unit distances from the dated model below.
Body radius ratios derive from NASA fact sheets:
https://nssdc.gsfc.nasa.gov/planetary/factsheet/ and
https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html . All bodies use real radii and orbital distances. Viewing distance is chosen
from logarithmic apparent size: Enceladus 12%, Moon 31%, Earth 44%, Jupiter 68%,
and Sun 90% of screen height. Saturn's rings are included in its framing extent.
Each viewing pass follows one continuous subject-centered orbit until the Sun
and included system companions have appeared, without a separate cutaway.
The shortest qualifying direction is selected from the dated geometry. During
a real parent-planet eclipse, the Moon/parent context is retained and the tour
moves on rather than drawing the Sun through an occluding body.
The corner readout says Target Altitude and reports the fixed planned viewing
altitude above the named destination, changing when departure aiming begins. No gravity meter is shown.
Camera speed changes deliberately; unresolved bodies remain points at whole-system distances. Ring geometry is procedural; its color/opacity comes from the credited radial map below.
No NASA or Solar System Scope endorsement is implied. These credits travel
with the source and install as `/usr/share/outpost/SOLAR-CREDITS.md`; the Solar Journey chooser also names the texture providers
and license. Runtime performs no downloads.

## Spacecraft moon flybys and ring profile

`europa.png`: USGS, JPL and Caltech Voyager mosaic, from NASA's 3D Resources:
https://science.nasa.gov/3d-resources/jupiter-europa/
`enceladus.png`: Voyager mosaic from JPL/Caltech planetary maps, published at
https://science.nasa.gov/3d-resources/saturn-enceladus/
`ganymede.png`: USGS, JPL and Caltech Voyager mosaic:
https://science.nasa.gov/3d-resources/jupiter-ganymede/
Downloaded 2026-12-22 from each page's JPEG download and converted to PNG.
Coverage and resolution vary with the original spacecraft observations.
NASA media guidance: https://www.nasa.gov/nasa-brand-center/images-and-media/

`saturn_ring.png`: Solar System Scope, CC BY 4.0 as above. Original 2048x125 RGBA:
https://www.solarsystemscope.com/textures/download/2k_saturn_ring_alpha.png
The radial profile is projected onto the physical ring plane with sphere
occlusion and the planet's shadow. Planet surfaces use perspective ray/sphere
intersections and Sun-relative shading. All eight planets retain photographic
maps; these are rendered reconstructions, not recordings of a real flight.
The 780-second route approaches the Sun, visits Mercury, Venus, Earth, Moon,
Mars, Jupiter, Europa, Ganymede, Saturn, Enceladus, Uranus and Neptune, then
rises above Neptune into a perpendicular whole-system view, holds all eight
planet positions for 15 seconds, withdraws, and loops into the Sun approach. Planet centers, body radii and moon distances use real physical units.
Travel time and camera motion are cinematic, not a feasible spacecraft flight.
Fractional UTC date/time is captured at the start of each thirteen-minute loop
and held fixed until the next loop (or preview reset). Planetary locations use
JPL's approximate Keplerian elements (Table 1, 1800–2050):
https://ssd.jpl.nasa.gov/planets/approx_pos.html
Earth uses the Earth/Moon barycenter approximation. Earth's Moon uses a
perturbed elliptical geocentric orbit, including changing node/perigee and the
principal solar perturbations, precessed to the J2000 ecliptic frame. Formulae:
https://www.stjarnhimlen.se/comp/ppcomp.html (sections 4, 6–9).
A published numerical example provides a regression reference:
https://www.stjarnhimlen.se/comp/tutorial.html (1990-04-19, section 8).
Other satellite phases remain illustrative; their distances and sizes are real.
Dates outside 1800–2050 are clamped to the nearest valid epoch. UTC is used
instead of TDB, appropriate for this visual approximation. Planet reference
tests use independent JPL Horizons heliocentric ecliptic vectors.
A brief Earth–Moon comparison uses a distant, narrow-angle camera with both
bodies in view and unchanged physical geometry. The same projection zoom is
used for sky, surface rendering, rings and labels. Solar glare is a soft optical
effect around the physical disc; it does not change the Sun's radius.
Most viewing arcs stay parallel to the solar-system plane; Saturn's arc clears
its ring plane. Small arrival height offsets come from the direct line between
the actual inclined body positions. The finale deliberately rises perpendicular to the
ecliptic for the whole-system overview; its camera orientation changes smoothly. The map is removed.
There is no bottom subject caption. All visible planet names remain above
their bodies, including the primary
subject, with no three-label limit. Moon names are restricted to the parent
system currently being visited (including its moon close-ups). Destination names remain eligible even when unresolved;
other moons must resolve to at least three pixels across. Floating labels remain fixed above their objects at 55% opacity. Labels may
overlap each other, including in the overhead view; a foreground body can still
occlude a background name. A smooth 16-pixel limb/ring margin fades names
out before occlusion and back in as they emerge. A 32-pixel screen-edge margin
also fades labels before they leave the viewport. Labels never move to avoid collisions.
The Sun retains its 45-degree camera arc. Other orbit lengths depend on the
dated Sun and companion bearings. The field of view stays fixed throughout;
there is no Earth–Moon telephoto cutaway.
The camera turns and clears the old body over six seconds, regardless of
the viewing duration, carrying nonzero velocity from the nearer flank into the subsequent
straight flight (6 seconds to moons, 20 seconds to planets), with no final
correction. Saved moon travel time is spent in the preceding viewing pass;
arrival and departure viewpoints remain outside the neighboring bodies.
Travel progress uses a steeper logarithmic body-scale curve for a faster cruise
peak and a continuous baseline velocity through departure. The shallower
departure tail starts cruise acceleration promptly instead of holding low impulse. The clearance and
flight share velocity and zero acceleration at their join; the baseline remains
until cruise takes over, then brakes smoothly to zero on arrival. Short-hop
velocity is bounded by the remaining flight distance.
A small bottom-right readout derives speed from camera displacement in AU per
second, divided by 299792.458 km/s. Impulse uses two decimal places;
nonzero motion below 0.005 displays <0.01 Impulse rather than rounding to a stop.
Only effectively zero speed (at or below 1e-10 impulse) displays Full stop.
No c unit or delimiter is shown. Warp displays the TNG factor: W=(v/c)^(3/10) through Warp 9.
Above 9, log interpolation of published reference points approaches the Warp 10
limit; it is an illustrative conversion, not an exact canonical equation.
Warp displays one decimal place, capped at 9.9 so it never rounds up to Warp 10. Reference scale and Okuda's
explanation of the hand-drawn high-warp curve:
https://www.calormen.com/star_trek/FAQs/warp_velocities-faq.htm
The Sun viewing camera moves through a smooth, level 45-degree arc. Its
surface retains only the earlier subtle rotation (one turn per 2500s). Rotation and travel remain cinematic rather than
physically timed. Surface textures
use area-filtered levels with continuous blending to suppress minification
shimmer. Earth has extended Sun and Moon viewing time. Each orbit reaches steady angular
motion with a one-second smooth ramp, rather than easing across the entire visit.
Earth surface longitude follows UTC-based Greenwich mean sidereal rotation,
with the ecliptic-to-equatorial tilt sign fixed for seasonal illumination.
It advances at real time from the epoch captured at each loop, not an artistic
spin rate. UTC substitutes for UT1; precession/nutation refinements are omitted
in this visual J2000 model. Formula reference:
https://astrogreg.com/snippets/greenwichMeanSiderealTimeMeeus.html . The existing Milky Way
texture is exposed 10x before filtering, with highlight rolloff, then shown
at a constant 75% exposure with the 55% galactic brightness multiplier. Point stars retain their separate brightness. It is drawn behind every body. Background stars are fixed
subpixel points; exposure is artistic so they remain visible near bright bodies.
No Star Trek imagery, music or shot sequence is included.

The Moon uses its real radius, about 27% of Earth's diameter. Long-flight
cruise acceleration begins during the latter half of the departure turn, with
continuous velocity into the straight flight.

### Photographic Sun and solar activity

`sun_sdo.png`: NASA/SDO HMI flattened white-light intensity observation at
6173 Angstroms, 2026-08-31 00:00 UTC, converted from JPEG to PNG.
Courtesy of NASA/SDO and the AIA, EVE, and HMI science teams.
Source: https://sdo.gsfc.nasa.gov/assets/img/browse/2026/08/31/20260831_000000_4096_HMIIF.jpg
The renderer reprojects this observed disc onto a sphere with a warm scientific
palette and limb darkening. It is a photographic reconstruction, not a complete
observed 360-degree surface or live data. It replaces the earlier generated
cellular detail and enhanced solar map in the active renderer.
The previously drawn prominence strands have been removed at owner request.
