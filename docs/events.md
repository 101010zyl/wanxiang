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

The same geometric count works for all ten bodies. The seven classical
bodies form the planetary set in the [Indian natal calculation](nakshatra.md).
The node models are outside this search. For mansion boundaries use
`lahiri_events` with the 27 targets `k * 40.0 / 3.0` for `k` from 0 to 26.

## Reproduction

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
DE440S=/path/to/de440s.bsp cargo test --locked --features astro --test events -- --include-ignored
```
