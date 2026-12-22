# Solar Journey texture credits

## Earth

`earth.png`: NASA Blue Marble, Scientific Visualization Studio visualization 2915.
Blue Marble data courtesy of Reto Stockli (NASA/GSFC); visualization Eric
Sokolowsky. Downloaded 2026-12-22 from:
https://assets.science.nasa.gov/content/dam/science/cds/svs/a000000/a002900/a002915/bluemarble-2048.png
Source: https://svs.gsfc.nasa.gov/2915/
NASA media guidance: https://www.nasa.gov/nasa-brand-center/images-and-media/
Bundled at 2048x1024; sphere projection, rotation, lighting and atmospheric rim
are applied at runtime. This is a satellite mosaic, not a live Earth image.

## Other planets and Moon

`mercury.png`, `venus_atmosphere.png`, `mars.png`, `jupiter.png`, `saturn.png`,
`uranus.png`, `neptune.png`, `moon.png`, `earth_clouds.png`,
`earth_nightmap.png`, `sun.png`, `stars_milky_way.png`: Solar System Scope texture maps,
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
The camera visits Earth, Moon, Mars, Jupiter, Europa, Ganymede, Saturn,
Enceladus, Uranus, Neptune, Mercury and Venus. Orbits and time remain illustrative.
