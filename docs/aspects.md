# Aspects

## Western longitude aspects

Use `astro::major_aspect(a_deg, a_rate, b_deg, b_rate, orb_deg)` for two
directions in the same zodiac at the same instant. Use unrounded
longitudes in [0°, 360°) and signed degrees per day, including negative
rates during retrograde motion. The [natal request](../bindings/README.md#natal-placements)
uses tropical [geocentric longitudes and rates](luminaries.md#ten-bodies-and-their-motion).
This calculation ignores ecliptic latitude.

| Angle | Aspect |
| --- | --- |
| 0° | Conjunction |
| 60° | Sextile |
| 90° | Square |
| 120° | Trine |
| 180° | Opposition |

The [five angles][aspects] use the shorter arc between longitudes.
The caller supplies one maximum orb from 0° to 10° inclusive. This
project limit leaves the five windows disjoint. The returned
`Aspect::orb_deg` is the actual distance to the angle. Round that
distance once to binary64 before the inclusive comparison. For
example, the distance from a square at 2⁻⁵⁰° and 90° is 2⁻⁵⁰°.
Rounding the separation first would turn this into an exact square.

For each oriented target, let Δ be the signed separation minus that
target, choosing the equivalent angle across 0° if needed. Its local
rate is the difference of the two signed longitude rates in the same
order. Exchanging the two inputs preserves the result.

1. Zero distance gives `Exact`, including at zero relative speed.
2. An absolute relative speed at or below 0.00001°/day gives
   `Unresolved`, using the same threshold as [motion](luminaries.md).
3. Opposite signs of Δ and the relative rate mean the distance is
   decreasing (`Applying`). Like signs mean it is increasing
   ([`Separating`][separating]).

For example, at 359° and 1° with rates −1° and −2° per day, the gap
of 2° is closing. A later turn can prevent an exact conjunction.
Outside all five windows the result is `Ok(None)`. Invalid longitudes,
a nonfinite rate difference or an invalid orb give `Error::InvalidAspect`.

## Indian full graha drishti

Use the [D1 placements](nakshatra.md#d1-and-d9-placements) for both
the body and the Ascendant. `body.graha_drishti(from, asc)` returns
directed targets in the following order. Count forward with the
body's sign as 1. Each `Drishti` gives that inclusive `count`, the
target `sign` and its whole-sign `house` from the Ascendant.

| Source | Counts |
| --- | --- |
| Sun, Moon, Mercury, Venus | 7 |
| Mars | 4, 7, 8 |
| Jupiter | 5, 7, 9 |
| Saturn | 3, 7, 10 |

This uses the full aspects of [BPHS 26.4][bphs] with the whole-sign
counting convention of [Rao §10.2][rao]. A target sign can be empty
or have multiple occupants. For example, Jupiter in Taurus reaches
Capricorn by count 9. Saturn in Capricorn does not reach Taurus.
Only the seven listed bodies cast aspects. The other three `Body`
values give an empty iterator. The node positions can be compared
to the targets like any other occupants. The rule makes no assignment
of outgoing aspects to the nodes. Partial strengths, D9 aspects and
rashi drishti are outside this convention.

[aspects]: https://www.astro.com/astrology/in_aspect_e.htm
[separating]: https://www.astro.com/astrowiki/en/Separating_Aspect
[bphs]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-26/
[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=112
