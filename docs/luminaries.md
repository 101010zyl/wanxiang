# Geocentric Sun and Moon

Enable the `astro` feature. Resolve one civil time and offset, then
choose the [time corrections](astronomy.md). The observer stays at
Earth's center. Changing the site at fixed time changes the local axes
only. The Sun and Moon do not require coordinates.

```rust
use wanxiang::{DateTime, astro::{De440s, Epoch, Nakshatra, estimate_time}};

let birth = DateTime::parse_from_rfc3339("2000-01-01T20:00:00+08:00")?;
let t = estimate_time(birth)?;
let epoch = Epoch::new(birth, t.ut1_minus_clock_seconds, t.delta_t_seconds)?;
let pair = epoch.luminaries(None)?;
let n = Nakshatra::from_sidereal(pair.moon.lahiri_deg).unwrap();
assert_eq!((n.number(), n.pada()), (15, 4));

let data = std::fs::read("de440s.bsp")?;
let kernel = De440s::new(&data)?;
let refined = epoch.luminaries(Some(&kernel))?;
```

Both paths return true tropical longitude, [Lahiri longitude](astronomy.md#paired-zodiac-origins)
and signed ecliptic latitude in degrees. Subtract the origin only once.
Use unrounded values to classify the [lunar mansion and quarter](nakshatra.md).

## State sources

- **Built in.** Use the [SOFA](https://www.iausofa.org/2023-10-11c)
  approximations via unmodified sofars 0.6.3. EPV00 gives heliocentric
  and barycentric Earth states at TDB. Their difference gives the
  barycentric Sun. Add the geocentric Moon98 state at TT to Earth's
  barycentric state at emission. Over the Moon's light flight, hold
  TDB−TT at the reception value. EPV00 requires a time within 100 Julian
  years of J2000. Both reception and emission must qualify. Even a local
  1900 label can give `OutsideEphemeris` near the eastern date limit.
- **DE440s.** Obtain the unmodified [JPL SSD file](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp)
  separately. See [Park et al.](https://ssd.jpl.nasa.gov/doc/de440_de441.html)
  and [NAIF](https://naif.jpl.nasa.gov/pub/naif/generic_kernels/spk/planets/).
  Wanxiang ships no kernel. A different file fails with `InvalidEphemeris`.
  The [reader](../src/astro/spk.rs) uses the exact layout below, so keep
  checksum verification in front of all record access. The kernel can be
  borrowed or copied into owned storage for reuse.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| de440s.bsp | 32,726,016 | `c1c7feeab882263fc493a9d5a5b2ddd71b54826cdf65d8d17a76126b260a49f2` |

The little-endian [DAF](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/daf.html)
has 14 J2000 [SPK Type 2](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/spk.html)
summaries in record 62. Read the Sun directly from 0→10. Sum the Earth–Moon
barycenter 0→3 and center offsets 3→399 or 3→301 at the requested time.
Use the right-hand polynomial at an internal join and include the
last endpoint. Differentiate the Chebyshev series and divide by its
time radius for velocity in km/s. This is a numerical data reader.
No SPICE toolkit code is needed.

## Apparent directions

At reception keep Earth's position and velocity and the Sun's position.
Iterate geometric delay from zero for up to five passes. At each pass
evaluate the target at reception minus delay. Correct the position by
the emission velocity times the small remainder lost in floating-point
subtraction. Recompute the distance from Earth and divide by light speed.
Stop early if the change falls below 1 ns.

For the Moon use finite-distance solar deflection at reception with the
SOFA `ld` denominator floor of 10⁻⁶. Skip solar self-deflection.
Apply `ab` with Earth's barycentric velocity and heliocentric distance,
rotate by `ecm06` at TT and add the epoch's IAU 2006/2000A nutation
in longitude. Omit gravitational time delay, other deflectors, parallax
from a surface site, atmosphere and limb corrections. SOFA does not
provide or endorse Wanxiang. See the [terms](../bindings/NOTICE-SOFARS.txt).

## Reproduce the example

With the [generation environment](../AGENTS.md#regenerate-the-tables)
and a local kernel, this separate Skyfield calculation gives the
reference values in [the tests](../tests/luminaries.rs).

```python
from importlib.resources import files
from skyfield.api import load, load_file
from skyfield.framelib import ecliptic_frame

t = load.timescale(builtin=True).utc(2000, 1, 1, 12)
for path in (files("skyfield_data") / "data" / "de421.bsp", "de440s.bsp"):
    eph = load_file(str(path))
    for body in ("sun", "moon"):
        ray = eph["earth"].at(t).observe(eph[body]).apparent()
        lat, lon, _ = ray.frame_latlon(ecliptic_frame)
        print(body, lon.degrees, lat.degrees)
    eph.close()
```

For DE440s the approximate longitude / latitude pairs in degrees are
280.36892259 / +0.00022740 and 223.32380034 / +5.17073971.
Skyfield uses its own frame implementation and deflectors. A matching
instant does not bound accuracy at other dates. Near a boundary even
small model differences can change a classification. To exercise the
optional byte reader and both calculations, run from the crate root

```sh
DE440S=/path/to/de440s.bsp cargo test --locked --features astro --test luminaries -- --include-ignored
```
