# Solar Journey texture credits

## Earth

`earth.png`: NASA Earth Observatory Blue Marble Next Generation, January 2004
with topographic shading. Credit: Reto Stöckli / NASA Goddard Space Flight Center.
https://science.nasa.gov/earth/earth-observatory/blue-marble-next-generation/base-topography/
Source (21600x10800, 2km/pixel at equator):
https://assets.science.nasa.gov/content/dam/science/esd/eo/images/bmng/bmng-topography/january/world.topo.200401.3x21600x10800.jpg
Source SHA-256: `da0b85bfeaeb2287a322b0a69375e96387e5e1da8ededd7a51352a5507c4821c`.
Converted with `sips -z 8192 16384 -s format png` to 16384x8192. This replaces
the reduced 4096x2048 terrain map; it is observed surface detail, not generated
noise or an enlargement of the old map. January's vegetation/snow is static,
not live or matched to the tour date.

`earth_clouds.png`, `earth_nightmap.png`: Solar System Scope's NASA-derived
cloud and night maps, CC BY 4.0, retained at their full 8192x4096 resolution:
https://www.solarsystemscope.com/textures/
https://creativecommons.org/licenses/by/4.0/
https://www.solarsystemscope.com/textures/download/8k_earth_clouds.jpg
https://www.solarsystemscope.com/textures/download/8k_earth_nightmap.jpg
Converted to PNG without resizing. These are photographic composites, not live
weather. The renderer composites clouds once into the day/night maps, preserves
filtered mip levels, and uses exact angular projection for Earth's finer detail.
Near-Earth viewport rays render up to 960 pixels wide (previously 640), in at
most four independent CPU row stripes sharing the same shader. Other bodies'
sampling, camera paths, night-side atmosphere and physical geometry are unchanged.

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
Planet viewing passes reveal the Sun and system context; moon passes prioritize
the parent body. Earth receives a full circle; the Moon gets a short parent-framing pass,
followed by a shared close ellipse.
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
The 1334-second route visits the Sun, all eight planets, eleven selected
moons, then rises to a perpendicular whole-system overview before returning to
the opening Sun approach. Body radii and center distances use physical units;
travel time is cinematic. UTC date/time is frozen for each loop and refreshed
on the next loop or preview reset. Planetary locations use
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
The Earth–Moon comparison keeps the standard field of view and sky projection. Solar glare is a soft optical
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
The renderer blends three world-fixed projections of the central observed disc,
with distinct projection orientations, a warm scientific palette and limb
darkening. Face-on weighting avoids stretching a single photographic strip
across the sphere at grazing angles. Both CPU and GPU use filtered mip levels. It is a photographic reconstruction, not a complete
observed 360-degree surface or live data. It replaces the earlier generated
cellular detail and enhanced solar map in the active renderer.
The previously drawn prominence strands have been removed at owner request.

`io.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/jupiter-io-a/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/jupiter---io-(a)/Jupiter%20-%20Io%20(A).jpg
Converted to PNG; spacecraft coverage and resolution vary.

`callisto.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/jupiter-callisto/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/jupiter---callisto/Jupiter%20-%20Callisto.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`mimas.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/saturn-mimas/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/saturn---mimas/Saturn%20-%20Mimas.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`tethys.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/saturn-tethys/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/saturn---tethys/Saturn%20-%20Tethys.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`dione.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/saturn-dione/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/saturn---dione/Saturn%20-%20Dione.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`rhea.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/saturn-rhea/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/saturn---rhea/Saturn%20-%20Rhea.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`iapetus.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/saturn-iapetus/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/saturn---iapetus/Saturn%20-%20Iapetus.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`miranda.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/uranus-miranda/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/uranus---miranda/Uranus%20-%20Miranda.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`ariel.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/uranus-ariel/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/uranus---ariel/Uranus%20-%20Ariel.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`umbriel.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/uranus-umbriel/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/uranus---umbriel/Uranus%20-%20Umbriel.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`titania.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/uranus-titania/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/uranus---titania/Uranus%20-%20Titania.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`oberon.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/uranus-oberon/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/uranus---oberon/Uranus%20-%20Oberon.tif
Converted to PNG; spacecraft coverage and resolution vary.

`triton.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/neptune-triton/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/neptune---triton/Neptune%20-%20Triton.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`phobos.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/mars-phobos/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/mars---phobos/Mars%20-%20Phobos.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`deimos.png`: NASA/JPL/Caltech/USGS spacecraft mosaic,
https://science.nasa.gov/3d-resources/mars-deimos/
Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/image/mars---deimos/Mars%20-%20Deimos.jpg
Converted to PNG; spacecraft coverage and resolution vary.

`titan.png`: NASA/JPL-Caltech/Space Science Institute, Cassini ISS PIA22770,
https://science.nasa.gov/photojournal/titan-mosaic-the-surface-under-the-haze/
https://assets.science.nasa.gov/content/dam/science/psd/photojournal/pia/pia22/pia22770/PIA22770.jpg
Real 938 nm near-infrared global mosaic, resized to 2048x1024 PNG. The view is
explicitly labeled infrared; it is not Titan's visible-light appearance.

Expanded satellite mean radii, orbital distances and periods:
https://ssd.jpl.nasa.gov/sats/phys_par/
https://ssd.jpl.nasa.gov/sats/elem/sep.html
Only Earth's Moon has a perturbed date-based ephemeris. Other satellite phases
are illustrative and are not precise predictions. Major satellite orbital
planes follow their parent tilt, with a retrograde Triton approximation.
Phobos and Deimos are distant context markers, not spherical close-up visits.
Voyager maps of the Uranian moons and Triton have incomplete coverage; unmapped
terrain is not a claim of observed detail. The Oberon JPEG on NASA's resource
page incorrectly links to Ariel; the bundled image uses the Oberon TIFF.

The expanded tour is 1334 seconds. Earth receives a complete viewing circle.
Moon views use short arcs toward their parent instead of full circles; actual
illumination can leave a parent-framed portrait dark. The shared in-plane
Earth/Moon ellipse makes a close pass of each with natural occlusion. The camera
tracks the nearer body, so the distant companion may leave the frame. The same
field of view and sky are used throughout. Viewing motion has no stationary
dwell between route segments.

The five major Uranian moons remain in the catalog with visibility-based labels.
Their close visits are omitted by owner choice because available Voyager maps
primarily cover the currently dark southern terrain. No invented northern
features are substituted for missing observations.

## Archived spacecraft geometry (not loaded or shown)

Removed from Solar Journey at the owner's request. The following provenance
records describe retained source assets only.

The following NASA models are converted offline into indexed meshes and material
atlases by `tools/solar/prepare-spacecraft.py` (numpy, Pillow, DracoPy tooling;
no additional runtime dependencies). Positions are illustrative encounters, not
live spacecraft ephemerides. ISS and Hubble use representative orbital altitudes
of 420 and 540 km. Voyager 1 is encountered on an illustrative outbound bearing
at 170 AU; its actual bearing is not represented.

- **ISS:** NASA Visualization Technology Applications and Development (VTAD).
  https://science.nasa.gov/resource/international-space-station-3d-model/
  Source: https://assets.science.nasa.gov/content/dam/science/psd/solar/2023/09/i/ISS_stationary.glb
- **Hubble:** NASA VTAD.
  https://science.nasa.gov/resource/hubble-space-telescope-3d-model/
  Source: https://assets.science.nasa.gov/content/dam/science/psd/solar/2023/09/h/Hubble.glb
- **Voyager:** NASA / Michael D. Carbajal.
  https://science.nasa.gov/3d-resources/voyager-probe-b/
  Source: https://assets.science.nasa.gov/content/dam/science/cds/3d/resources/model/voyager-probe-(b)/Voyager%20Probe%20(B).glb
- **Discovery One:** original Outpost geometry and panel textures, generated by
  `tools/solar/build-discovery.py`, depicting the fictional spacecraft from
  *2001: A Space Odyssey*. This is a fan tribute, not a NASA asset, licensed film
  model, historical spacecraft or claim of endorsement. Labeled fictional in
  the scene. Reference proportions: long equipment spine, spherical command
  module, antenna cluster and aft engine block. No film/game asset was extracted.

NASA model geometry and textures are retained; atlas tiles are resized to 512px
for bounded CPU sampling. Models share Solar Journey's perspective, lighting,
object ordering and labels. Fine structures receive 1.5x raster sampling.
