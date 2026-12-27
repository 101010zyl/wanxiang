# One observation from Earth

For the apparent center of the Moon over a WGS84 site, run the
[Rust example](../examples/observer.rs) with a verified local
[DE440s file](luminaries.md#state-sources).

```sh
export DE440S=/absolute/path/to/de440s.bsp
cargo run --locked --features astro --example observer
```

At 2024-01-01 14:00 UTC, 121.5° E, 31.2° N and ellipsoidal height
0 m, the Moon is low in the east. The example uses rounded Skyfield
1.55 built-in time corrections and explicitly neglects polar motion.

| Quantity | Result |
| --- | ---: |
| Apparent right ascension | 166.22049106° |
| Apparent declination | +9.12930007° |
| Azimuth east from north | 80.13145687° |
| Airless altitude | +1.33883238° |
| Range | 404674.990 km |
| One-way light time | 1.349850471 s |

## Inputs

```rust
use wanxiang::{DateTime, astro::{Body, De440s, Epoch, PolarMotion, Site}};

let bytes = std::fs::read(std::env::var("DE440S")?)?;
let kernel = De440s::new(&bytes)?;
let instant = DateTime::parse_from_rfc3339("2024-01-01T14:00:00Z")?;
let epoch = Epoch::new(instant, 0.008615642, 69.175384358)?;
let site = Site { east_deg: 121.5, latitude_deg: 31.2, height_m: 0. };
let moon = epoch.observe(&kernel, Body::Moon, site, PolarMotion::ZERO)?;
```

- **Time.** Supply [UT1 minus the clock label and TT minus UT1](astronomy.md#supply-one-instant-and-two-corrections)
  at reception in seconds. The call neither downloads Earth orientation
  data nor fills in missing corrections.
- **Site.** East longitude within ±180°, geodetic latitude within ±90°
  and height above the WGS84 ellipsoid within ±100,000 m. Convert
  elevations above mean sea level using a suitable geoid model first.
- **Polar motion.** Supply `PolarMotion { xp_arcsec, yp_arcsec }` from
  [IERS](https://www.iers.org/IERS/EN/DataProducts/EarthOrientationData/eop.html)
  at the same instant. The pole components run along 0° and 90° W,
  respectively, each within ±10 arcseconds. `PolarMotion::ZERO` selects
  the zero-pole approximation. The result retains the supplied values.
- **Target.** `body as i32` identifies the [DE440s target](luminaries.md#ten-bodies-and-their-motion).
  Mars through Pluto use system barycenters. The worked checks here
  cover the Moon (301). Both the original and the verified
  [civil subset](luminaries.md#civil-subset) supply the needed states.

For [daily Earth orientation](eop.md), use the same interpolated record
for both clock corrections and polar motion. The [Python and WASM
operation](../bindings/README.md#observations-from-earth) requires an
explicit choice of orientation source.

The numeric site and pole bounds check units and reject nonfinite inputs.
They cannot establish the accuracy of any reading.

## Calculation

1. Use SOFA `pvtob` with the WGS84 coordinates, pole components, TIO
   locator `sp00` and Greenwich apparent sidereal time. Using GAST
   places the result on the true equator and equinox of date. Rotate
   back by the transpose of the epoch's IAU 2006/2000A bias, precession
   and nutation matrix. The returned `station` has geocentric position
   in km on GCRS axes and rotation velocity in km per UT1 second.
2. Add these vectors directly to the simultaneous barycentric Earth
   state. Use the epoch's geocentric TDB correction and treat a UT1
   second as a dynamical second for the rotation velocity. Hold this
   observer fixed at reception while iterating the target's emission
   time in the [shared light-time solve](luminaries.md#apparent-directions).
   Range measures the resulting path before deflection. Divide by
   299792.458 km/s for light time.
3. Apply finite-distance solar deflection except for the Sun itself.
   Aberration uses the full receiver velocity once, including Earth's
   spin. Rotate the apparent ray into the true equator and equinox of
   date for right ascension in [0°, 360°) and signed declination.
4. For the horizon, rotate the same ray to terrestrial axes with
   `c2teqx`, including GAST and the polar motion matrix. Project onto
   local east, north and ellipsoid normal. Altitude can be negative.
   Azimuth is in [0°, 360°) east from north. It is `None` at either
   geographic pole or when the horizontal projection of the unit ray
   is below 10⁻¹² near zenith or nadir. Near a singularity compare
   directions by angular separation.

The model omits atmospheric refraction, limb, terrain, deflection of the
vertical, site displacement, length-of-day and celestial pole corrections,
gravitational delay and deflectors other than the Sun. It uses no local
relativistic clock or spatial transformation. The result alone cannot
establish visibility. Existing geometric states and geocentric positions
keep their separate origins and projections.

## Solar alignment

`solar_deflection_limited` is true when the finite-distance solar
deflection routine floors its denominator at 10⁻⁶. False for the Sun.
A limited direction is particularly sensitive to the deflection model.
This flag tests a different condition from the geocentric
[`near_sun`](luminaries.md#ten-bodies-and-their-motion) proximity warning.
Neither flag certifies visibility or accuracy. Mars through Pluto refer
to system barycenters. Near a station, even the direction of motion
can depend on the chosen center.

The extra field on `Observation` requires an update for callers that
construct the struct or match every field. For read-only patterns use
`..` to ignore unused fields.

For the [alignment test](../tests/observer.rs), let `r` point from the
observer at reception to the target at emission and `s` from the Sun
at reception to the observer. With unit vectors `q = unit(s + r)` and
`e = unit(s)`, the test compares `q · (q + e)` with the floor used by
`sofars::astro::ld`. For the Uranus system seen at 0° longitude and
latitude and 0 m height at 16:24 TT, 2029 June 4 and 5, the values are
about 1.35 × 10⁻⁹ and 1.36 × 10⁻⁴. Reproduce with the Skyfield setup
below, setting ΔT and polar motion to zero for these synthetic clocks.

```python
import os
from skyfield.api import load, load_file, wgs84

e = load_file(os.environ["DE440S"])
for day in (4, 5):
    t = load.timescale(builtin=True).tt(2029, 6, day, 16, 24)
    t.delta_t = 0.
    observer = (e[399] + wgs84.latlon(0, 0)).at(t)
    r = observer.observe(e[7]).xyz.km
    s = observer.xyz.km - e[10].at(t).xyz.km
    q = (s + r) / ((s + r) @ (s + r))**0.5
    print(q @ (q + s / (s @ s)**0.5))
e.close()
```

## Reproduce the checks

The [station tests](../src/astro/observer.rs) use a second height and
illustrative nonzero pole coordinates. PyERFA 2.0.1.5 follows the
celestial intermediate origin route for the station and Earth rotation,
sharing SOFA models with sofars.

```python
import erfa
import numpy as np

np.set_printoptions(precision=17)
tt = 2460310.5, (50400 + 69.184) / 86400
ut = 2460310.5, (50400 + 0.008615642) / 86400
xp, yp = np.deg2rad(np.array([0.25, -0.37]) / 3600)
pv = erfa.pvtob(*np.deg2rad([121.5, 31.2]), 3200, xp, yp,
                erfa.sp00(*tt), erfa.era00(*ut))
station = erfa.trxpv(erfa.c2i06a(*tt), pv)
print(station["p"] / 1000, station["v"] / 1000)
print(erfa.pnm06a(*tt), erfa.c2t06a(*tt, *ut, xp, yp))
```

The geocentric longitude check and [three lunar samples](../tests/observer.rs) use the same kernel
with Skyfield 1.55's own apparent-place model and deflectors. The
comparison checks these cases only. A shared ephemeris limits what
the differences can establish about absolute accuracy.

```python
import os
from skyfield.api import load, load_file, wgs84
from skyfield.framelib import ecliptic_frame

t = load.timescale(builtin=True).utc(2024, 1, 1, 14)
print(t.dut1, t.delta_t)
e = load_file(os.environ["DE440S"])
print(e[399].at(t).observe(e[301]).apparent().frame_latlon(ecliptic_frame)[1].degrees)
for lon, lat, h in [(121.5, 31.2, 0), (121.5, 31.2, 5000), (-58.5, -31.2, 5000)]:
    site = e[399] + wgs84.latlon(lat, lon, h)
    ray = site.at(t).observe(e[301])
    a = ray.apparent()
    ra, dec, _ = a.radec(epoch="date")
    alt, az, _ = a.altaz()
    print(ra.degrees, dec.degrees, az.degrees, alt.degrees,
          ray.distance().km, ray.light_time * 86400)
e.close()
```

```sh
cargo test --locked --features astro --lib --test observer --test luminaries --test civil_subset -- --include-ignored
```

Wanxiang uses unmodified sofars 0.6.3, derived from licensed IAU
SOFA software. SOFA does not provide or endorse Wanxiang. See the
[notices and terms](../bindings/NOTICE-SOFARS.txt).
