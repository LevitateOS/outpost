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
https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html . All bodies use real radii and moon orbital distances. Moon phases remain
illustrative. Viewing begins 20,000 km above each surface, pulling back only
when needed to fit the full disc within 90% of the frame height. Saturn
retains extra clearance outside its tilted rings.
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
planet positions for 15 seconds, withdraws, and loops into the Sun approach. The Saturn
pass stays level with Saturn and outside the tilted A ring. The former 25% orbital compression is inverted: planet centers now use real
AU distances, while bodies, local moon systems and the distant opening are
enlarged fourfold to preserve the approved appearance. Travel time and camera
motion are cinematic, not a feasible spacecraft flight. The current UTC date
is captured for each thirteen-minute loop and held fixed throughout it. Planetary
locations use JPL's approximate Keplerian elements (Table 1, 1800–2050):
https://ssd.jpl.nasa.gov/planets/approx_pos.html
Earth uses the Earth/Moon barycenter approximation; satellite phases are
illustrative enlarged circular orbits, not accurate lunar or
satellite ephemerides. Dates outside 1800–2050 are clamped to the nearest valid
epoch. UTC is used instead of TDB, appropriate
for this visual approximation. Reference tests use independent JPL Horizons
heliocentric ecliptic vectors for 2000-01-01 and 2026-12-22.
Orbits stay parallel to the solar-system plane; their small arrival height
offsets come from the direct line between the actual inclined body positions. The finale deliberately rises perpendicular to the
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
Each visit uses the shorter arcs to frame the Sun and an included moon; moon
visits frame their parent planet. Wider arcs are used only for these contextual
views, without a prescribed full circuit. The camera turns and clears the old body over six seconds, regardless of
the viewing duration, carrying nonzero velocity from the nearer flank into the subsequent
straight flight (6 seconds to moons, 20 seconds to planets), with no final
correction. Saved moon travel time is spent in the preceding contextual view;
arrival and departure viewpoints remain outside the neighboring bodies.
Travel progress uses a steeper logarithmic body-scale curve for a faster cruise
peak and a continuous baseline velocity through departure. The shallower
departure tail starts cruise acceleration promptly instead of holding low impulse. The clearance and
flight share velocity and zero acceleration at their join; the baseline remains
until cruise takes over, then brakes smoothly to zero on arrival. Short-hop
velocity is bounded by the remaining flight distance.
A small bottom-right readout derives speed from camera displacement in AU per
second, divided by 299792.458 km/s. Impulse rounds to the nearest quarter step above one-eighth impulse. Below
that it displays a decimal fraction down to 0.01. Speeds below 0.01 are treated
as zero and display Full stop. No c unit or delimiter is shown. Warp displays the TNG factor: W=(v/c)^(3/10) through Warp 9.
Above 9, log interpolation of published reference points approaches the Warp 10
limit; it is an illustrative conversion, not an exact canonical equation.
Warp displays one decimal place, capped at 9.9 so it never rounds up to Warp 10. Reference scale and Okuda's
explanation of the hand-drawn high-warp curve:
https://www.calormen.com/star_trek/FAQs/warp_velocities-faq.htm
The Sun viewing camera moves through a smooth, level 45-degree arc. Its
surface retains only the earlier subtle rotation (one turn per 2500s). Rotation and travel remain cinematic rather than
physically timed. Surface textures
use area-filtered levels with continuous blending to suppress minification
shimmer. Earth has extended Sun and Moon viewing time. The existing Milky Way
texture is exposed 10x before filtering, with highlight rolloff, then shown
at a constant 75% exposure with the 55% galactic brightness multiplier. Point stars retain their separate brightness. It is drawn behind every body. Background stars are fixed
subpixel points; exposure is artistic so they remain visible near bright bodies.
No Star Trek imagery, music or shot sequence is included.

The Moon uses its real radius, about 27% of Earth's diameter. Long-flight
cruise acceleration begins during the latter half of the departure turn, with
continuous velocity into the straight flight.
