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

Planet radii and orbital distances use the same AU scale, with NASA fact-sheet
ratios: https://nssdc.gsfc.nasa.gov/planetary/factsheet/ and
https://nssdc.gsfc.nasa.gov/planetary/factsheet/sunfact.html . Circular coplanar
orbits, fixed starting phases and accelerated rotations are illustrative, not a
dated ephemeris. Earth has its Moon at the corresponding physical scale.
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
The 600-second route approaches the Sun, visits Mercury, Venus, Earth, Moon,
Mars, Jupiter, Europa, Ganymede, Saturn, Enceladus, Uranus and Neptune, then
returns through every planetary region to a solar pass and retreat. The Saturn
pass stays above and just outside the A ring. Physical body radii and their ratios are retained. Planetary orbital distances
are compressed nonlinearly and the Earth/Moon gap is reduced sixfold to make
comparisons legible. Distances, time and camera choreography are cinematic,
not a feasible spacecraft flight or an ephemeris. Orbital phases reset only at the distant loop boundary,
where planets are unresolved. The stellar background is fixed in world space;
its exposure is artistic so stars remain visible alongside illuminated planets.
No Star Trek imagery, music or shot sequence is included.
