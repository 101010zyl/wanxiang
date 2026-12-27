# Longitude events

Use `kernel.tropical_events(body, start, end, targets)` or
`kernel.lahiri_events(body, start, end, targets)` with a verified
[DE440s kernel](luminaries.md) and one of the ten bodies. Both use
apparent geocentric longitude of date. The `Body` center choices
and ±60 TT second rates match `Epoch::planets`. For Lahiri subtract
the [moving origin](astronomy.md) at every evaluation, including
both rate samples. A constant correction can create false crossings.

## Time and target conventions

`start` and `end` are **TT seconds since 2000-01-01 12:00:00 TT**.
Use `epoch.tt_seconds()` after resolving a [civil time](astronomy.md).
For local display use [the event's clock and zone](astronomy.md#event-time).
Keep the original TT value to sort events or split the search.
UTC labels, Unix seconds and TDB seconds have different meanings.
The interval must have positive length of at most 366 × 86,400 seconds,
from 1900-01-01 00:00 TT through 2053-01-01 00:00 TT as an exclusive
upper bound. The corresponding limits are −3,155,716,800 and
1,672,574,400 TT seconds. The grid and rate samples use a small amount
of surrounding DE440s coverage.

Include up to 360 **distinct** target longitudes in [0°, 360°).
Use an empty slice for turns only, multiples of 30° for sign changes,
or a natal longitude for returns to that degree. For an exact aspect
to a fixed direction, supply the longitudes at the chosen angular
distance on either side, wrapped and deduplicated. The target remains
fixed throughout the search. Invalid bounds, longitudes, counts or
duplicates return `Error::InvalidEventSearch`.

## Output and method

Return `LongitudeEvent` rows in time order with `tt_seconds`,
`longitude_deg` and `kind`. Use the half-open interval [start, end)
on the computed times. Adjacent windows on the same build therefore
share no returned events. The same body can cross one degree repeatedly.

| Kind | Longitude | Meaning |
| --- | --- | --- |
| `Direct`, `Retrograde` | Target | Passage in increasing or decreasing longitude |
| `StationDirect`, `StationRetrograde` | Position at the turn | Rate changes sign into the named motion |
| `Grazing` | Target | Within 10⁻⁹° of a turn, so the number of passes is uncertain |

Start with a half-day grid anchored at the TT origin and padded on
both sides. Bracket sign changes of the signed rate before applying
any station dead band. Insert each turn in the grid, removing the
nearest regular point if closer than six hours. This divides a reversal
into two paths even when both sampled endpoints are on the same side
of a target. Crossings use signed short arcs to each target and skip
the discontinuity at the antipode. A station within the grazing
tolerance reports a separate contact at the same time for each such
target, in input order. Suppress uncertain crossings on the two
segments touching that station.

Bisect brackets until the width is at most 0.001 seconds, preserving
exact midpoint hits. Small floating-point and rate differences can
shift an event across a time boundary. The bracket width gives no
physical accuracy bound. The method assumes at most one rate reversal
per half day and less than 90° of longitude travel per segment.
It can miss shorter unresolved reversals. A rate touching zero
without reversing is outside this search.

### Screening the sign of a residual

The search first tests grid signs with the 77-term IAU 2000B
nutation in longitude. The ephemeris, TDB, light time and ecliptic
rotation stay the same. On the Lahiri path the same nutation enters
both the direction and the moving origin, so it cancels up to rounding.

Use the full IAU 2006/2000A model to recheck grid points whose angular
distance from any target is within 0.000005° of 0°, 90° or 180°.
For a grid rate use twice this margin over 120 s, or 0.0072°/day,
since the two errors can have opposite signs. Refine turns and evaluate
their longitudes with the full model. In a crossing bisection, switch
to the full model at the first midpoint inside the margin, rechecking
that midpoint before choosing a side. The grazing tolerance and the
time bracket above apply unchanged.

The 0.000005° margin is 18 milliarcseconds (mas). To reproduce the
bound, use the `nut00a`, `nut00b` and `nut06a` series in
[sofars 0.6.3](https://docs.rs/crate/sofars/0.6.3/source/src/pnp/).
The padded dates satisfy |T| < 1.01 Julian centuries from J2000.

- For each longitude term (a + bT) sin θ + c cos θ, take
  A = |a| + 1.01 |b| + |c|. Summing A for the 601 omitted luni-solar
  terms gives < 6.71 mas. The 687 planetary terms give < 5.54 mas.
  Allow another 0.135 mas for the fixed 2000B offset.
- The first 77 terms share coefficients. Dropping the nonlinear parts
  of the five arguments (l, l′, F, D, Ω) changes them by less than
  (33, 1, 14, 7, 8) arcseconds respectively. Multiply these limits in
  radians by the absolute argument multipliers in each term and sum
  to bound |Δθ|. Sine and cosine each change by at most |Δθ|, so the
  sum of A |Δθ| bounds this contribution by 1.20 mas.
- The 2006 adjustment contributes < 0.065 mas, using the full amplitude
  sum below 19,500 mas and a relative change below 3.28 × 10⁻⁶.

These model differences total less than 14 mas before rounding.
Recheck the bound if the series or the date range changes.

## Western transits and solar returns

Use `birth.western_transits(&kernel, moving, start, end)` on the birth
`Epoch`. For each of the ten natal bodies, hold its geocentric tropical
longitude fixed. Search the moving body's tropical longitude for the
[five major aspects](aspects.md) at offsets 0°, ±60°, ±90°, ±120°
and 180°. These [transits](https://www.astro.com/astrowiki/en/Transit)
use the exact angle, with no orb. This search excludes axes and houses.

Each `Transit` contains the natal body, the shorter angle in degrees
and a contact event. Search each distinct binary64 target once. If
several natal bodies give the same target, return all matches in
`Epoch::planets` order. Preserve direct and retrograde passages and
grazing candidates. Standalone turns appear only in the lower-level
event searches.

`birth.solar_returns(&kernel, start, end)` selects just the Sun at the
Sun's birth longitude. It gives the [return instants](https://www.astro.com/astrowiki/en/Solar_Return_Chart).
A site would be needed to compute the local houses for each return.
A search window can contain zero or multiple returns. It can also
include the initial conjunction at birth.

Both searches know when a body is at its own natal longitude. Before
clipping, use `birth.tt_seconds()` for the passage on the same side of
every turn within half a day of birth. A different pass after a turn
retains its own time. A grazing contact keeps the station time. The
generic fixed-target search lacks this birth information and can give
a slightly different estimate. Split intervals using the returned TT
values, preserving full precision.

## Indian transits

`birth.indian_transits(&kernel, moving, start, end)` searches Lahiri
longitude for all twelve D1 boundaries. Each `Ingress` gives the
contact, the sign entered (Aries = 1) and the inclusive forward count
from the natal Moon's sign ([Rao §25.2](https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=326)).
For a retrograde passage use the sign **below** the boundary. For
example, crossing 0° backwards enters Pisces. From a natal Moon in
Libra this gives count 6. A grazing candidate leaves both fields
unknown. Turns alone and signs already occupied at the window start
produce no ingress.

For a timeline, `birth.indian_events(&kernel, moving, start, end)`
returns both `ingresses` and `stations` from one scan. The first list is
identical to `indian_transits`. The second matches an empty-target
`lahiri_events` search. Each list is in TT order.

The same geometric count works for all ten bodies. The seven classical
bodies form the planetary set in the [Indian natal calculation](nakshatra.md).
The node models are outside this search. For mansion boundaries use
`lahiri_events` with the 27 targets `k * 40.0 / 3.0` for `k` from 0 to 26.

## Birth-time windows

Use `kernel.birth_changes(start, end, east, latitude, system)` to vary
the birth instant at one site. Resolve both endpoints on the
[automatic clock](astronomy.md#event-time). Use the same TT limits as
above and **at most 86,400 TT seconds**. Split longer intervals, including
civil days with a clock rollback. The search uses east longitude ±180°
and geodetic latitude ±66°. Beyond this latitude the scan lacks the
rate margin below, so it returns `Error::UnsupportedLatitude`. The
[single-epoch house rules](houses.md) still apply to natal charts.

Each `BirthChange` gives `tt_seconds`, `body` (None for the ascendant),
`kind` and one-based `before` and `after` labels on either side.
Rows use [start, end) on the returned times. Split at the exact returned
TT to put an entire simultaneous group in the second interval.

| Kind | Targets | Labels |
| --- | --- | --- |
| `TropicalSign` | Ascendant and ten bodies | Aries 1 through Pisces 12 |
| `House` | Ten bodies | Tropical 1–12, using whole sign, Equal or Placidus |
| `LahiriPada` | Ascendant and seven classical bodies | Quarter 1–108 from Ashwini through Revati |

Pass either quarter to `indian::Nakshatra::from_quarter` to obtain
the same classification as in a natal chart. For a quarter q set i = q − 1. Using integer division, the mansion is
i / 4 + 1, its pada is i % 4 + 1, the D1 sign is i / 9 + 1 and D9
is i % 12 + 1. Thus 90 → 91 gives D1 10 → 11 and D9 6 → 7. Compute
[D1 and D9 houses](nakshatra.md#d1-and-d9-placements) from the respective
rising signs. Node changes and aspects are outside this search.

Body contacts use the station search above. With `grazing` true the
labels give adjacent candidates in increasing longitude order. The
number of crossings is uncertain. For whole signs merge the rising
and body sign streams in time order. Apply exact ties together.
Treat the order of contacts less than 1 ms apart and any intervening
placement as unresolved. The automatic clock also has
[model uncertainty](astronomy.md). A narrow numerical bracket cannot
resolve uncertainty in Earth rotation or in the input birth time.

### Moving boundaries

Sample the ascendant and moving cusps on a 120 s TT grid anchored to
J2000. Compute UT1 as TT minus interpolated ΔT. During a leap second
or the 1972 gap, hold ΔT at the next midnight value while TT advances.
Check every rising boundary, including multiple quarters within one
step. For Equal and Placidus, refine each changed house at the instant
its starting cusp overtakes the body. Use the same bisection as above.

Here is the rate estimate behind the grid. Assume sidereal rotation of
360–362° per day, true obliquity ε ≤ 23.5° with drift below 0.01° per day,
and body speeds below 20° per day. At latitude φ let k = |tan φ tan ε|
≤ 0.97661. The diurnal semi-arc D obeys cos D = −tan φ tan ε sin α,
so |∂D/∂α| ≤ k at right ascension α.

- At rising, local sidereal angle θ = α − D. Its derivative with respect
  to ecliptic longitude lies between (1−k) cos ε and (1+k) / cos ε.
  Equal cusps gain about 0.20–23.48° on a body per step, below 30°.
- At a Placidus crossing, use each body's ecliptic longitude at zero
  latitude. Its [semi-arc offsets](houses.md) from the meridian are
  separated by at least arccos(k) / 3 > 4.13°. The difference between
  sidereal angle and the required angle advances about 0.44–0.57° per step.

Both estimates allow 0.14° per day for tilt drift in the required angle.
At fixed longitude |∂α/∂ε| ≤ sin ε / (2 cos² ε), and at fixed α
|∂D/∂ε| ≤ tan(66°) / (cos² ε √(1−k²)). These are conditional estimates,
not a proof of the speed limits for every instant.

## Reproduction

For a whole-sign example, vary the birth time from 03:06 to 03:08 TT
on 2024-03-20 (764,175,960 to 764,176,080 TT seconds) at latitude
66° N. At 45.23744609° E the Sun enters Aries about four seconds
before the ascendant. Its house changes 1 → 2 → 1. Move east to
45.27087068° to reverse the order and get 1 → 12 → 1. To reproduce,
compare `Epoch::axes` and `Epoch::planets` on either side of 03:07:33 TT,
when the Sun crosses 0°, using one-second steps and automatic ΔT.

For Mercury at 765,281,739 TT seconds (2024-04-01 22:15:39 TT),
search ten minutes on either side for 27.2186187°. There are two
crossings about 236 seconds apart, with a turn to retrograde between
them. The [test](../tests/events.rs) also reuses the computed peak
as a grazing target and splits the search at each event.

For the same turn, the Lahiri maximum is about 3.0241374°, 48 seconds
earlier. Subtracting the March 1 offset throughout would instead give
3.0252075°. The test verifies that only the frozen calculation reports
two passes through 3.025°.

For a synthetic birth at J2000 TT, set both clock corrections to zero
at 2000-01-01 noon with zero offset. The natal Sun is at about
280.3681653° tropical. Searching 2024 TT gives returns on January 1
at 07:46:19 and December 31 at 13:32:04 to the nearest second.
The natal Lahiri Moon is in Libra. Mercury crosses Lahiri 0° on
March 25, April 9 and May 10, entering Aries, Pisces and Aries.
These windows can be located by stepping the same unrounded
`Epoch::planets` positions by one hour and refining each short-arc
sign change. All dates and times in these checks use TT.

```sh
DE440S=/path/to/de440s.bsp cargo test --release --locked --features astro --test events -- --include-ignored
```
