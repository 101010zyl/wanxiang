# Solar clocks

A birth has one instant and several possible wall labels. Resolve any time
zone first. Use the original offset timestamp for the [year and month](calculation.md).
Only the day and hour read the selected clock, including its date carry.
`clock_time` returns a naive label. Attaching the original offset to that
label and feeding it back into the chart would change the instant.

## Clock definitions

Let G be the Greenwich label obtained by subtracting the **entire** resolved
civil offset, including any daylight saving, from the civil wall time.
The [epoch convention](ephemeris.md) uses reconstructed UT1 before 1972
and UTC thereafter. For longitude λ in degrees east, choose

| Clock | Wall label |
| --- | --- |
| `Civil` | Original date and time, including DST |
| `LocalMean` | G + 240λ seconds |
| `LocalApparent` | G + 240λ seconds + equation of time at the birth instant |

A full rotation spans 360° in 24 mean hours. Longitude accepts ±180°
inclusive. East and west labels at the antimeridian intentionally differ
by one day. The political date line has no effect on the solar calculation.
A microdegree is 240 µs of time. Use `from_microdegrees` for exact inputs.
This geocentric convention requires no latitude, elevation, refraction or
topocentric parallax. The coordinate and time functions can be used without
constructing a chart.

The `iana` resolver rejects nonexistent and repeated times. Resolve an
ambiguous occurrence by supplying its known offset. For example, Chicago's
2024-11-03 01:30 at −05 and −06 maps to 00:30 and 01:30 respectively
on the mean clock at 90° W. Do not subtract DST again. Only the **input**
civil year is limited to 1900–2052. A corrected label may enter 1899 or 2053.
Leap-second inputs are unsupported.

## Equation of time

Following the [US Naval Observatory](https://aa.usno.navy.mil/faq/eqtime),
the sign is apparent minus mean. At Greenwich the apparent Sun's hour
angle is apparent sidereal time minus the Sun's apparent right ascension
in the true equator and equinox of date. Add twelve hours to count from
midnight. Subtract the UT1 time of day and reduce to [−12 h, 12 h).

This isolates the seasonal effect of obliquity and orbital eccentricity.
After 1972, G approximates UT1 by UTC. The omitted DUT1 = UT1 − UTC
shifts **both** solar clocks relative to Earth rotation. Its magnitude
can be much larger than interpolation error. Future leap seconds and
Earth rotation are unknown. Historical ΔT and civil offsets are uncertain.
Close to a boundary, test the sensitivity of the chart to these effects.
Microsecond output precision describes the representation only.

## Reproduction and resolution

Use the Python environment from [the term generator](ephemeris.md).
The offline generator samples the same DE421 kernel and Skyfield time
scales every eight days, including padding for extreme time zones and
interpolation. The 6,991 signed 16-bit samples take 13,982 bytes.
Each tick is 1/32 second. The Rust evaluator uses Neville interpolation
through the six nearest nodes, then rounds to a microsecond. It requires
no trigonometric library, external data, allocation or runtime I/O.

```sh
OPENBLAS_NUM_THREADS=1 python tools/generate_eot.py
git diff --exit-code -- src/eot.rs
cargo test --locked --all-features
```

The generated LF file has SHA-256
`fb297f40ef47e18f7b11bdca221b05b3f10366afddd6ac2e9384a0e1cc9a1072`.
Tests recover every in-range knot and check four independent values in
the [2024 NAOJ calendar](https://eco.mtk.nao.ac.jp/koyomi/cande/pdf/cande2024.pdf)
within 0.2 second. This tolerance is specific to those samples.
