# Earth rotation and chart angles

Enable the optional `astro` feature. Both axes and [Sun and Moon
positions](luminaries.md) use the same epoch. Choose explicit time corrections
or [estimate both offline](#estimate-both-offline). The
calendar and Four Pillars keep their [existing time model](ephemeris.md).

## Supply one instant and two corrections

Resolve the civil offset once. Keep the original instant, including
fractional seconds. Local years 1900–2052 are supported. A corrected
solar clock or a lunar date cannot stand in for the instant.

1. Remove the civil offset to obtain the Greenwich clock label. From
   1972 we treat it as UTC. Before that we conventionally treat it
   as UT1, including the early years of UTC. For other historical
   conventions supply the appropriate difference explicitly.
2. Add `ut1_minus_clock_seconds` to get UT1 for Earth rotation.
   With UTC input this quantity is DUT1. Obtain it for the instant
   from an [Earth orientation series][iers]. [Daily interpolation](eop.md)
   handles UTC days of different lengths. Across a leap insertion
   interpolate a continuous scale such as UT1−TAI, then use the
   TAI−UTC value valid at the instant. We reject leap-second labels.
3. Add `delta_t_seconds` (TT−UT1) to UT1 for terrestrial time.
   On modern UTC dates this equals TAI−UTC + 32.184 s − DUT1.
   A pair of zeros would make both scales equal to the label.
   Both corrections are required. Each magnitude must be less than
   86,400 seconds. This unit guard cannot verify the data source.

Keep the Julian date of midnight and the fraction separate. For
timestamp zero, midnight is JD 2440587.5. Use Euclidean division
for dates before 1970. The geocentric TDB correction uses `dtdb`
evaluated at TT with zero observer displacement. `tdb_seconds()`
returns seconds since JD 2451545.0 TDB. It rounds to binary64 at
that scale. Retain the original civil timestamp for precise labels.

## Estimate both offline

`astro::estimate_time(birth)` returns the two corrections and the
time model. Pass the same resolved birth instant and these two values
to `Epoch::new`. The [viewer](../app/README.md) uses this path. Supply
explicit corrections instead when you have better rotation data.

| Greenwich date after resolving the offset | Model | Basis |
| --- | --- | --- |
| Before 1972 | Historical | Treat the Greenwich label as UT1. This approximates historical civil clocks, including early UTC. |
| January 1972 to June 2025 | Estimated | Use the UTC label and the leap schedule. Interpolate TT−UT1. |
| July 2025 onwards | Projected | Allow for predicted rotation. Keep TAI−UTC at 37 s. |

July 2025 is a conservative reporting cutoff, independent of leap
dates. It does not mark a jump in the model. Recheck [time-scale
decisions](ephemeris.md#time-scales-and-accuracy) before extending the
projection. At the start of 1972 the change in clock convention
introduces a small step. A physical elapsed-time measurement across
that switch needs historical clock corrections.

[Generation](../tools/generate_delta_t.py) uses the existing pinned
[Skyfield time model](https://rhodesmill.org/skyfield/time.html) without
a planetary kernel. Starting 28 days before 1900-01-01, sample ΔT at
midnight every 28 civil days with padding for offsets. Store 1,998
signed millisecond values, rounded to nearest with ties to even.
Interpolate linearly by elapsed clock seconds at 86,400 per date.
The first two stored values are −2,062 and −1,975 ms.

From 1972 use the [leap history](https://hpiers.obspm.fr/iers/bul/bulc/ntp/leap-seconds.list)
via `sofars::ts::dat` at the resolved UTC date. Compute DUT1 as
TAI−UTC + 32.184 s − ΔT. This applies the one-second change at midnight
without smearing it over the interpolation interval. At noon UTC on
2000-01-01 the estimate gives ΔT ≈ 63.826607 s and DUT1 ≈ 0.357393 s,
adding up to 64.184 s. Millisecond storage does not imply millisecond
accuracy. Close to a grazing horizon even this interpolation can
change the selected intersection.

## Event time

`Epoch::tt_seconds()` gives seconds since 2000-01-01 12:00:00 TT for
[event searches](events.md). To display an event, first recover the
Greenwich label with `astro::clock_from_tt`. This inverts the automatic
clock over 1900-01-01 00:00 TT through 2053-01-01 00:00 TT, end
exclusive. It returns a zero-offset `DateTime<FixedOffset>`. TT zero
corresponds to 2000-01-01 11:58:55.816 UTC. The conversion requires
no planetary kernel and uses no corrections from a birth record.

With the `iana` feature, parse an IANA name as `Tz` and call
`zone.at(instant)`. It keeps the instant and uses the offset in force
at the event. The *resulting* local year must be 1900–2052. For a
known fixed offset use `instant.with_timezone(&offset)`. Keep offsets
in whole seconds, including historical values such as +08:05:43 in
Shanghai in 1900 under the bundled data. Historical profiles of the
same tzdb version can differ. For Chicago on 2024-11-03, 06:30 and
07:30 UTC both project to 01:30, at −05 and −06 respectively. Pass
the resolved offset to select that occurrence on input.

### Clock boundaries

For each ordinary Unix second `s`, its TT start is `s − 946728000`
plus the correction at that second, rounded to binary64. The correction
is ΔT before 1972 and [TAI−UTC + 32.184 s](https://aa.usno.navy.mil/faq/TT)
after the switch. Search for the last start at or before the requested
TT. Invert the linear historical interpolation within that second or
subtract the constant UTC correction. If the old rule ends before the
next start, the intervening TT values have no supported clock label.

| Interval, start inclusive and end exclusive | Result |
| --- | --- |
| At 1972-01-01, add 42.128 + 0.093 × 5/28 s to the nominal midnight for the old limit, and 42.184 s for the new start | `Error::ClockGap` for about 39.4 ms, caused by the model change |
| A positive [leap second](https://tf.nist.gov/pubs/bulletin/leapsecond.htm), e.g. from 536500868.184 through just before 536500869.184 TT seconds at the end of 2016 | `Error::LeapSecond` |
| Outside the TT search dates, including nonfinite input | `Error::OutOfRange` |

Preserve the original TT value for numerical work. On input the
last nanoseconds can round to the next clock second. Cap the result
at the preceding representable TT value to retain second ownership.
On output round to nanoseconds within the recovered second. At the
earliest dates binary64 spacing reaches about 477 ns, so the extra
step can make a round trip differ by more than half a microsecond.
The split Unix timestamp retains the original civil precision on input.
This rounding is separate from the uncertainty in ΔT or the event model.

## Find both intersections

Take Greenwich apparent sidereal time from `gst06` and the
rotation matrix returned by `pn06a`. Add east-positive
longitude to get local angle θ. Use geodetic latitude φ
and true obliquity ε from the same `pn06a` evaluation. This uses IAU 2006
precession and adjusted IAU 2000A nutation. Ignore atmospheric refraction,
polar motion, height and deflection of the vertical.

For a point on the ecliptic with longitude λ form the equatorial vector
`(cos λ, cos ε sin λ, sin ε sin λ)`. The Ascendant has zero dot product
with the local zenith `(cos φ cos θ, cos φ sin θ, sin φ)` and positive
dot product with east `(−sin θ, cos θ, 0)`. For the Midheaven set
the east projection to zero and choose the point with positive
projection along `(cos θ, sin θ, 0)`. This selects the upper transit
even if it lies below the horizon. Each opposite point is 180° away.
Compare with the [USNO horizon equations][usno].

Reject geographic poles. Return `UndefinedAxes` if the intersection
norm or the absolute normalized east projection is below 1e−12.
This guard detects numerical degeneracy. In nearby high-latitude
cases small clock changes can swap the two horizon intersections.
Keep both coordinates in binary64. The [solar clock](solar-time.md)
rounds longitude to microdegrees for its own calculation. Using that
rounded longitude here can select a different intersection. Check the
time and location uncertainty before relying on an axis near grazing.

## Paired zodiac origins

`axes` returns tropical longitudes in [0°, 360°). `lahiri_axes`
subtracts `lahiri_deg()` from the Ascendant and Midheaven and wraps
again. In either zodiac compute the opposite directions from these
normalized values so the Descendant agrees exactly with the seventh
[equal-house cusp](houses.md). This is a scalar origin shift on the ecliptic of date. It does
not rotate to the orbital plane of another epoch.

Our convention follows the [IAE revised value and scalar
precession][iae]. At JD 2435553.5 TT (21 March 1956) take the true
offset 23°15′00.658″. Subtract IAU 1980 nutation in longitude there
to obtain the mean origin. The [Indian calendar explanation][pac]
states the older 23°15′00″. The two starting values differ.

With T = (2435553.5 − 2451545.0) / 36525 and t the Julian centuries
from the initial TT epoch, advance the mean origin by these arcseconds.

```text
(5029.0966 + 2.22226 T − 0.000042 T²) t
  + (1.11161 − 0.000127 T) t² − 0.000113 t³
```

Add the chart's own nutation in longitude from `pn06a` exactly once
to pair the offset with the true tropical coordinates. At J2000.0 TT
the mean offset is about 23°51′25.5324″. Do not assume agreement with
a different Lahiri version, a fixed-star origin or a different
nutation model.

## Worked check

At 2000-01-01 12:00:00 UTC use illustrative DUT1 +0.355 s and ΔT
63.829 s. The UT1 and TT day fractions from JD 2451544.5 are
43200.355 / 86400 and 43264.184 / 86400. In [ERFA][erfa], evaluate
`gst06a`, `obl06`, `nut06a` and `dtdb` with those inputs. At 0° E,
51.5° N the two plane intersections above give the following values.
ERFA and the Rust dependency share a model lineage.

| Quantity | Approximate result |
| --- | ---: |
| Greenwich apparent angle | 280.458555577° |
| True obliquity | 23.437676829° |
| TDB seconds from J2000.0 | 64.183900714 |
| Tropical Ascendant / Midheaven | 24.29054815° / 279.61245569° |
| Lahiri offset | 23.85322236° |
| Sidereal Ascendant / Midheaven | 0.43732579° / 255.75923333° |

This calculation covers the four axes. It makes no house assignments.
A resolved instant and site are still subject to errors in the recorded
time, location and Earth rotation data.

## Attribution

Wanxiang uses computations derived from licensed IAU SOFA software
via unmodified sofars 0.6.3. SOFA does not provide or endorse Wanxiang.
Preserve the [notices and terms](../bindings/NOTICE-SOFARS.txt) with
source and builds using this feature.

[iers]: https://www.iers.org/IERS/EN/DataProducts/EarthOrientationData/eop.html
[usno]: https://aa.usno.navy.mil/faq/alt_az
[iae]: https://www.astro.com/swisseph/swisseph3.htm
[pac]: https://packolkata.imd.gov.in/panchang/en/explanation
[erfa]: https://github.com/liberfa/erfa
