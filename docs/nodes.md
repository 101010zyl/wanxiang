# Lunar nodes

The nodes mark the two directions where the Moon's orbital plane
intersects the ecliptic. The Moon crosses northward at the ascending
node (Rahu) and southward at the descending node (Ketu). Each pair
has zero ecliptic latitude and longitudes 180° apart.

Enable `astro` and supply one [resolved instant](astronomy.md). Use
`mean_nodes()` for the long-term trend. For the instantaneous orbital
plane, pass a [verified DE440s kernel](luminaries.md#state-sources)
to `true_nodes()`. Neither calculation uses a surface location.

```rust
use wanxiang::{DateTime, astro::{De440s, Epoch, Motion}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let time = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z")?;
    let epoch = Epoch::new(time, 0.355, 63.829)?;
    let mean = epoch.mean_nodes();
    assert_eq!(mean.tropical_motion(), Motion::Retrograde);

    let bytes = std::fs::read("de440s.bsp")?;
    let kernel = De440s::new(&bytes)?;
    let pair = epoch.true_nodes(&kernel)?;
    assert!((pair.ascending.tropical_deg - 123.95402267).abs() < 1e-7);
    Ok(())
}
```

## Two definitions, one ecliptic

- **Mean.** Evaluate the Moon's mean ascending node argument Ω from
  IERS Conventions (2003), Technical Note 32, via SOFA `faom03`. Use
  Julian centuries of TT from J2000.0. At that epoch Ω is
  450160.398036 arcseconds before nutation.
- **True (osculating).** Subtract Earth's position and velocity from
  the Moon's at the same TDB instant. Use the 3→301 and 3→399 states
  directly. Adding the common 0→3 offset before subtraction loses
  precision when differencing the node for speed. In inertial axes form the orbit
  normal `h = r × v`. Rotate this vector with `ecm06` at TT to the IAU
  2006 ecliptic of date. Ecliptic north crossed with the rotated
  normal gives the ascending direction `(−h_y, h_x, 0)`. Its longitude
  is `atan2(h_x, −h_y)`. This geometric construction omits light time,
  deflection, aberration and the velocity of the rotating frame.

For both models add the epoch's IAU 2006/2000A nutation in longitude
to refer the result to the true equinox. Subtract the [Lahiri
offset](astronomy.md#paired-zodiac-origins) once to get the sidereal
longitude. Wrap each longitude into [0°, 360°).

Compute both longitudes again at TT ±60 s. Multiply the shortest
signed change from earlier to later by 720 for degrees per TT day.
The opposite node shares both rates. Use the [planet motion
thresholds](luminaries.md#ten-bodies-and-their-motion) independently
in each zodiac. On 2000-01-08 at 06:07:38 UTC the true node moves
direct in tropical longitude and retrograde in Lahiri longitude.

The choice can change signs as well. At 2023-10-31 00:00 UTC,
Rahu is at about 359.97155° Lahiri using the mean node and 0.68693°
using the true node. These fall in the last and first quarters of
the [27 nakshatras](nakshatra.md), respectively.

For the rate threshold tests, use the two kernel links above with
the [jplephem SPK reader](https://pypi.org/project/jplephem/) and
the three TT epochs, using PyERFA `dtdb` to evaluate the state times.
At 2024-01-18 03:53:41 TT the tropical rate is about −0.000009999°/day
(unresolved). At 2024-05-15 11:40:00 TT it is about +0.000010002°/day
(direct). Use unrounded rates for classification.

## Reproduce the checks

At noon UTC on 2000-01-01 the TT Julian date is 2451544.5 +
43264.184 / 86400. The [tests](../tests/nodes.rs) use these ascending
node examples, rounded here for display.

| Model | Tropical | Lahiri | Tropical °/day | Lahiri °/day |
| --- | ---: | ---: | ---: | ---: |
| Mean | 125.04064567° | 101.18742331° | −0.05295172 | −0.05299201 |
| True | 123.95402267° | 100.10080031° | −0.05473604 | −0.05477633 |

Use [ERFA](https://github.com/liberfa/erfa) through PyERFA for the
mean argument and [Skyfield's osculating elements](https://rhodesmill.org/skyfield/elements.html)
for the true node. ERFA shares SOFA's model lineage. Skyfield's
ecliptic of date already includes nutation. For Lahiri apply the
offset formula above at each of the three times before differencing.

```python
import erfa
import numpy as np
from skyfield.api import load, load_file
from skyfield.elementslib import osculating_elements_of
from skyfield.framelib import ecliptic_frame

ts = load.timescale(builtin=True)
t = ts.utc(2000, 1, 1, 12)
jd = t.whole
f = t.tt_fraction + np.array([-60, 0, 60]) / 86400
omega = erfa.faom03(((jd - 2451545) + f) / 36525)
mean = np.degrees(omega + erfa.nut06a(jd, f)[0]) % 360

eph = load_file("de440s.bsp")
moon = eph[301] - eph[399]
true = []
for fraction in f:
    sample = ts.tt_jd(jd, fraction)
    orbit = osculating_elements_of(moon.at(sample), ecliptic_frame.rotation_at(sample))
    true.append(orbit.longitude_of_ascending_node.degrees)
eph.close()
for a, b, c in (mean, true):
    print(b, ((c - a + 180) % 360 - 180) * 720)
```

To include the optional kernel test, run from the crate root

```sh
DE440S=/path/to/de440s.bsp cargo test --locked --features astro --test nodes -- --include-ignored
```

Wanxiang uses licensed IAU SOFA-derived routines through unmodified
sofars 0.6.3. SOFA does not provide or endorse Wanxiang. See the
[notices and terms](../bindings/NOTICE-SOFARS.txt).
