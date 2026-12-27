# Bhava Bala

With the `astro` feature, call `epoch.shadbala(kernel, east, latitude)?`
and use `bhava_bala()` on the resulting [Shadbala](shadbala.md). This
reuses the same seven planetary strengths and Lahiri angles. The result
has twelve rows in house order. Each reports the house center, its
sign and ruler and the three terms in [Raman §§124–133][raman].

## House centers

Use the Sripati construction. Place the centers (*madhyas*) of houses
1, 4, 7 and 10 at the Ascendant, IC, Descendant and MC respectively.
Divide each forward arc between successive centers into three equal
parts to locate the intervening centers. Wrap from house 10 back to
house 1. For an arc crossing Aries, subtract 360° from its start.
Compute each third as `(2 × nearer angle + farther angle) / 3`,
carrying the addition error through the division. This preserves
the side of a sign boundary when an intermediate sum rounds to
the boundary. Normalize a rounded 360° to zero. Two houses can have the
same sign and ruler, as in [Raman Example 8][rulers]. The chart's
D1 whole-sign placements stay unchanged.

If the solar day is unavailable, `epoch.shadbala` returns the original
[solar-day error](shadbala.md#kala-and-the-solar-day). The house method
returns `None` if any angle is outside [0°, 360°), a quadrant arc falls
outside (0°, 180°), or a required ruler is missing.

### A center on a boundary

Classify the returned binary64 center directly, without rounding it
for display. At 239.99999999999997° the ruler is Mars in Scorpio.
At 240° the ruler is Jupiter in Sagittarius. A difference in the last
bit of a computed axis between native and WebAssembly math can therefore
change a score even when both applications display 240°. The same
sensitivity applies to the directional changes at 255° and 285°.

To reproduce a classification, preserve the unrounded Lahiri axes,
center and calculation version. When birth time or location is uncertain,
check each end of the plausible range before relying on one ruler.
See the [limits of the rotation model](astronomy.md).

## Three strengths

**Adhipati** is the total Shadbala in virupas of the classical ruler
of the sign at `madhya_deg`.

**Dig** is ten virupas per house from the weak house, using the shorter
of the two distances on the twelve-house circle. The center's longitude
selects a row. The second half of a sign starts at 15° inclusive.

| Class | Sign at the center | Weak house | Strongest house |
| --- | --- | ---: | ---: |
| Human | Gemini, Virgo, Libra, first half of Sagittarius, Aquarius | 7 | 1 |
| Aquatic | Cancer, second half of Capricorn, Pisces | 10 | 4 |
| Quadruped | Aries, Taurus, Leo, second half of Sagittarius, first half of Capricorn | 4 | 10 |
| Insect | Scorpio | 1 | 7 |

**Drik** sums aspects at each center. For each planet take the forward
arc from that planet to the center. Apply the [Shadbala aspect
curve and special bonuses](shadbala.md#chesta-naisargika-and-drik).
Add the full results for Jupiter and Mercury. Mercury always contributes
positively here, even if its Shadbala polarity is negative
([Example 59, footnote][mercury]). For the other planets take one
quarter of the result. Add for Venus and a waxing Moon, subtract for
the Sun, Mars, Saturn and a waning or new Moon.

Following Raman §133, `total_virupas()` adds these three terms with their
signs. There is no further occupancy or day/night adjustment. Divide
by 60 for `rupas()`.

## Reproduce the example

Use the [J2000 example](shadbala.md#reproduce-the-example) with zero
time corrections and coordinates. At the equator, the ecliptic point
with right ascension GAST + 90° gives the Ascendant. The MC has right
ascension GAST. Convert both angles using true obliquity and subtract
the Lahiri origin. The first center is 347.520677° in Pisces. Jupiter
contributes 526.371073 virupas as ruler and the three steps from house
10 give 30 for Dig.

Using Skyfield apparent ecliptic longitudes with DE440s at JD 2451545
TT, the signed aspects in chart order are −11.124283, −0.485243,
+40.257114, +5.047749, −1.676396, 0 and 0. Their sum is 32.018941
virupas to six decimals. The total is 588.390013 virupas.
The [kernel test](../tests/bhava.rs) checks aspects for all twelve houses.

[raman]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=97
[rulers]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=26
[mercury]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=103
