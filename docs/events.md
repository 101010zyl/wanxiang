# Tropical longitude events

Use `kernel.tropical_events(body, start, end, targets)` with a verified
[DE440s kernel](luminaries.md) and one of the ten bodies. The search
uses apparent geocentric longitude of date. The `Body` center choices
and the ±60 TT second rate convention match `Epoch::planets`.

## Time and target conventions

`start` and `end` are **TT seconds since 2000-01-01 12:00:00 TT**.
Use `epoch.tt_seconds()` after resolving a [civil time](astronomy.md).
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

## Reproduction

For Mercury at 765,281,739 TT seconds (2024-04-01 22:15:39 TT),
search ten minutes on either side for 27.2186187°. There are two
crossings about 236 seconds apart, with a turn to retrograde between
them. The [test](../tests/events.rs) also reuses the computed peak
as a grazing target and splits the search at each event.

```sh
DE440S=/path/to/de440s.bsp cargo test --locked --features astro --test events -- --include-ignored
```
