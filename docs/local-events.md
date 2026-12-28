# Local altitude and meridian events

Enable `astro` and load the [original DE440s or civil subset](luminaries.md#state-sources).
Search one day at a WGS84 site with the same apparent topocentric
direction as [Epoch::observe](observer.md). The date is at Greenwich.
Group or filter adjacent days afterwards for a local civil date, including
a zone offset change. The [Python and WASM request](../bindings/README.md#local-events)
uses the same fields and clock rules.

## Example

Civil twilight at longitude 0°, latitude 51.5° N on 2024-06-21.

```rust
use wanxiang::astro::{Body, DayClock, De440s, Horizon, LocalEventKind, PolarMotion, Site};
use wanxiang::NaiveDate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read(std::env::var("DE440S")?)?;
    let kernel = De440s::new(&bytes)?;
    let date = NaiveDate::from_ymd_opt(2024, 6, 21).unwrap();
    let site = Site { east_deg: 0., latitude_deg: 51.5, height_m: 0. };
    let clock = DayClock::Estimate(PolarMotion::ZERO);
    let day = kernel.local_events(date, Body::Sun, site, clock, Horizon::center(-6.))?;
    for event in day.events {
        if matches!(event.kind, LocalEventKind::Rise | LocalEventKind::Set) {
            println!("{:?} {:.2}", event.kind, event.elapsed_seconds);
        }
    }
    Ok(())
}
```

With the offline estimate the rising and setting contacts are about
10,498.68 and 76,130.13 seconds after midnight. The lower and upper
meridian transits occur about 108.83 and 43,315.34 seconds after midnight.

## Choose a horizon

For center altitude `h` and station-to-target range `r`, search zeros of
`h + asin(radius_km / r) + refraction_deg − altitude_deg` in degrees.
A positive radius selects the upper limb of a sphere. Zero selects the
center. Use the distance and center altitude at the same event. Lunar
parallax is already in the ray. Site height affects the observer position.
Terrain, horizon dip and weather require separate assumptions.

| Question | Rule |
| --- | --- |
| Airless center on the geodetic horizon | `Horizon::center(0.)` |
| Civil, nautical or astronomical twilight | Sun center at −6°, −12° or −18° |
| Mars system over a 30° obstruction | `Body::Mars` with `Horizon::center(30.)` |
| Solar upper limb, example fixed refraction | `Horizon { altitude_deg: 0., radius_km: 695700., refraction_deg: 34./60. }` |
| Lunar upper limb, example fixed refraction | Same example with `Body::Moon` and `radius_km: 1737.4` |

See [USNO conventions](https://aa.usno.navy.mil/faq/RST_defs) for the
definitions and the sensitivity of observed times to refraction. The
radii above are example inputs. Wanxiang applies a constant offset
even away from the horizon. The [Shadbala solar day](shadbala.md)
retains its own geocentric convention. For NAIF 4–9 the observation
refers to a system barycenter. Do not interpret its limbs as a planet's.

Supply finite thresholds in [−90°, 90°], offsets in [0°, 90°] and
nonnegative finite radii smaller than every evaluated range. Invalid
rules give `InvalidEventSearch`. Use physically meaningful sizes for
the selected target.

## Time and event ownership

- The interval is half-open from midnight to the next midnight. The
  opening date must be in 1900–2052. `elapsed_seconds` counts UT1
  seconds before 1972 and UTC seconds afterwards. A positive leap day
  lasts 86,401 seconds. A result at or beyond 86,400 then lies in the
  inserted second. Do not feed this count to a POSIX clock as a duration.
  `tt_seconds` counts TT seconds since J2000.
- `DayClock::Iers { today, tomorrow }` needs both [daily records](eop.md).
  UT1−TAI and both pole coordinates vary over the actual day. There
  is no fallback on bad data. Day-level prediction status is the OR
  of the two input flags for each field. Retain the source with the pair.
- `DayClock::Estimate(pole)` uses a constant pole and reports the
  [offline model](astronomy.md#estimate-both-offline). ΔT is linear
  between midnight samples, held at the new value during an insertion.
  The last historical day ends on its UT1 convention. The model gap
  at the start of 1972 belongs to neither day. The separate
  [clock inversion](astronomy.md#event-time) has a TT range limit and
  cannot label the inserted second.

## Reading the list

`Rise` and `Set` give the upward and downward crossings. `UpperTransit`
and `LowerTransit` mark east-to-west and west-to-east crossings of the
local meridian. The east component changes sign even below the horizon.
At a geographic pole omit both transits. A transit need not be a height
extremum. Every result reports airless center altitude and the
[solar deflection diagnostic](observer.md#solar-alignment).

`AlwaysAbove` and `AlwaysBelow` describe the sampled track relative
to the rule. A `Crossing` day can have just one crossing or more than two.
`Grazing` denotes a turn within 10⁻⁹ degrees of the threshold, or a
zero at the opening with one-sided slope below 10⁻¹⁰ degrees/s in
magnitude. It takes precedence over ordinary crossings elsewhere.
`Unresolved` withholds altitude events on a flat contact or inconsistent
extrema. Meridian events remain available.

## Resolution and tests

Sample 96 intervals with extra near-midnight points at 0.01 s
(0.0001 s above 85° absolute altitude). Refine long cells touching
samples within 10⁻³ or 10⁻⁵ degrees of the threshold to 15 or 90
subintervals. Search bracketed turns by golden section. Bisect sign
changes on the resulting spans to a bracket no wider than 1 ms.
Meridian searches use the initial grid independent of the threshold.

Sampling assumes that successive turns can be separated on that grid.
It cannot certify completeness for arbitrary tracks. The bracket width
measures solver resolution only. Near a leap boundary, rounding can
move a reported time across the start of the inserted second. Near a
tangency, small direction or clock changes can alter the event count.

The [analytic tracks](../src/astro/local_events.rs) have known zeros
and repeated roots. [Kernel checks](../tests/local_events.rs) use
opposite signs around a polar lunar triple, a short pair straddling
a near-zenith transit and a transit in an inserted second. The
[subset test](../tests/civil_subset.rs) compares all ten targets on
both end dates. With `DE440S` set, run

```sh
cargo test --locked --features astro --lib local_events
cargo test --locked --release --features astro --test local_events --test civil_subset -- --ignored
```
