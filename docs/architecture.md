# Architecture

Wanxiang aims to provide deterministic calculations across platforms
and chart traditions. A caller should be able to trace a result to a
specific event, date rule or cycle convention and change one choice
without changing unrelated results.

For available interfaces and tests, see the [feature guide](README.md).
The [draft rules](spec/README.md) distinguish proposals from observed behavior.

The core crate covers Four Pillars, modern Chinese calendar conversion,
stem–branch relations, ten-year periods, Zi Wei natal charts and six-line
figures. The optional `astro` feature enables four modules.

- [astro](../src/astro.rs) owns time scales, geometric states,
  apparent positions, local angles, solar horizon crossings, lunar nodes,
  both zodiac origins and longitude searches. The event solver takes a
  longitude function.
  Tests can supply analytic tracks without loading a planetary kernel.
- [western](../src/western.rs) uses those measurements to build tropical
  charts, place bodies in houses, pair aspects and find transits, returns
  and progressed contacts. Synastry and composites use two natal charts.
  Progressed angles reuse the natal house geometry.
- [indian](../src/indian.rs) uses the same measurements for Lahiri natal
  charts, lunar quarters, sixteen divisional placements, graha drishti,
  yoga placements, divisional strength, Shadbala, Ashtakavarga, Bhava Bala,
  Vimshottari periods and transits.
- [sensitivity](../src/sensitivity.rs) combines house and sign changes
  with Lahiri quarter changes for a birth window.

The two chart modules can use astronomy independently of one another.
Their calculations never run inside the astronomical primitives. The
original `astro` paths remain available through re-exports. Methods on
`Epoch` and `De440s` are implemented in the module that owns each rule.

The optional [adapter](../bindings/README.md) builds separately from the
core. Both host languages call the same Rust function. The adapter owns
the wire names, input validation and formatting. A known integral offset
preserves historical seconds. Storing the Unix second and nanosecond as
separate numbers keeps both exact in JavaScript. The core owns all
calendar, zone, chart and period calculations. The [offline viewer](../app/README.md) chooses
requests, filters, local labels and diagrams. It reads placement values
from the results and uses integer offsets to filter the period table.

## Where a result comes from

The [crate root](../src/lib.rs) exports the chart, clock and cycle APIs.
Calendar dates have their own namespace, `wanxiang::lunisolar`. Chrono
supplies Gregorian dates, times and offsets with its system clock disabled.

| Question | Code | Inputs and dependencies |
| --- | --- | --- |
| Which instant does a local time identify? | [zone.rs](../src/zone.rs), optional `iana` | `resolve_local` uses tz-rs and the embedded tzdb. A known fixed offset skips this step. |
| What local label describes a TT event? | [clock.rs](../src/astro/clock.rs), optional `astro` | [Invert the clock model](astronomy.md#event-time), then project the instant with a fixed offset or `Tz::at`. |
| Where do the eastern horizon and upper meridian intersect the ecliptic? | [astro.rs](../src/astro.rs), optional `astro` | Use the original instant, explicit or estimated [time corrections](astronomy.md), geodetic latitude and east longitude. Apply the zodiac offset after finding the directions. |
| What is the state relative to the Sun, Earth or solar system barycenter? | [spk.rs](../src/astro/spk.rs) | [Geometric Cartesian vectors](luminaries.md#geometric-states) for the ten targets and Earth at one TDB instant. |
| Where are the ten targets? | [luminaries.rs](../src/astro/luminaries.rs) and [spk.rs](../src/astro/spk.rs) | Geocentric [positions and motion](luminaries.md#ten-bodies-and-their-motion) with verified local DE440s bytes. Analytical positions are available for the Sun and Moon. No site input. |
| Which corrections and pole coordinates apply at reception? | [eop.rs](../src/astro/eop.rs) | Interpolate caller-supplied [daily measurements or predictions](eop.md) on the continuous atomic time scale. Report gaps without substituting estimates. |
| How does a target appear from a site on Earth? | [observer.rs](../src/astro/observer.rs) and [luminaries.rs](../src/astro/luminaries.rs) | [Station state and airless directions](observer.md) for explicit polar motion. The shared light-time solve keeps the receiver fixed at reception. |
| When does a body cross the horizon or meridian? | [local_events.rs](../src/astro/local_events.rs) | [Topocentric events](local-events.md) on one Greenwich day. Keep the separate solar day used by Shadbala. |
| Where are the lunar nodes? | [nodes.rs](../src/astro/nodes.rs) | Choose the [mean argument or the osculating lunar plane](nodes.md). Only the latter needs DE440s. |
| Where are the house boundaries? | [houses.rs](../src/western/houses.rs) | Use the rising sign, rising degree or [Placidus semi-arcs](houses.md). |
| What does a body aspect? | [aspects.rs](../src/western/aspects.rs) and [indian.rs](../src/indian.rs) | [Major longitude aspects and graha drishti](aspects.md) use separate geometric and counting rules. |
| When does a planet turn or cross a fixed longitude? | [events.rs](../src/astro/events.rs) | Search [continuous TT](events.md), bracketing turns before crossings. |
| What changes during a possible birth interval? | [sensitivity.rs](../src/sensitivity.rs) | Combine [sign and quarter crossings](events.md#birth-time-windows) with moving houses and automatic Earth rotation at one site. |
| What does the moving body cross relative to the natal chart? | [Western](../src/western/transits.rs) and [Indian](../src/indian/transits.rs) | Use tropical [natal targets and solar returns](events.md#western-transits-and-solar-returns) or [D1 entries](events.md#indian-transits) with the Lahiri offset evaluated at each sample. |
| Which Vimshottari periods contain birth? | [vimshottari.rs](../src/indian/vimshottari.rs) | [Major and minor periods](vimshottari.md) use lunar longitude, a fixed year length and offsets from birth. |
| What moves in secondary progressions or solar arc? | [progressions.rs](../src/western/progressions.rs) | Map [target TT to ephemeris TT](progressions.md) and reuse the transit solver for moving-to-natal contacts. |
| How are progressed houses calculated? | [progressions.rs](../src/western/progressions.rs) and [houses.rs](../src/western/houses.rs) | `Epoch::progressed_houses` applies the chosen [meridian progression](progressions.md#angles-and-houses), then calls `houses_at` to reuse the natal geometry for axes and cusps. |
| How are two charts compared? | [relationships.rs](../src/western/relationships.rs) | Use [cross-chart pairs or zodiac midpoints](relationships.md) with static aspects. |
| How do two charts change over time? | [Davison](../src/western/davison.rs), [composite transits](../src/western/composite_transits.rs), [progressed synastry](../src/western/progressed_synastry.rs) | Use a [midpoint epoch, a fixed composite or two progression clocks](davison.md). |
| Which signs and houses receive strength? | [ashtakavarga.rs](../src/indian/ashtakavarga.rs), [bhava.rs](../src/indian/bhava.rs) | Score [D1 sign contributions](ashtakavarga.md) independently of the solar day. Use Shadbala at [house centers](bhava.md). |
| How do the six strengths combine? | [shadbala.rs](../src/indian/shadbala.rs), [kala.rs](../src/indian/kala.rs) | Use [solar crossings](../src/astro/solar_day.rs) and Lahiri placements for the [six contributions](shadbala.md). |
| Which D1 combinations apply? | [yogas.rs](../src/indian/yogas.rs) | Check [angular placements and adjacent signs](yogas.md) independently of strength. |
| How do the divisions combine? | [strength.rs](../src/indian/strength.rs) | Apply [four weighting schemes](strength.md) to the seven classical planets using D1 relationships. |
| Which divisional sign and house? | [varga.rs](../src/indian/varga.rs) | Use [the same division](nakshatra.md#sixteen-parashari-divisions) for a point and the rising longitude. |
| Which lunar mansion, quarter and D1/D9 placements? | [nakshatra.rs](../src/indian/nakshatra.rs) | Classify the unrounded [sidereal longitude](nakshatra.md). |
| Which solar year and month have started? | [lib.rs](../src/lib.rs) | Compare the original timestamp with the stored [solar terms](ephemeris.md). |
| Which day and double hour apply? | [solar.rs](../src/solar.rs) and [lib.rs](../src/lib.rs) | Read the [selected clock](solar-time.md), then apply [DayBoundary](calculation.md). Only apparent time needs the equation of time. |
| What can be derived from a pair? | [ganzhi.rs](../src/ganzhi.rs), [relations.rs](../src/relations.rs), [nayin.rs](../src/nayin.rs) | Checked cycles and xun, polarity, elements, ten gods, hidden stems, growth stages and Na Yin use [finite rules](ganzhi.md). They also work without a chart. |
| When does a ten-year period start? | [luck.rs](../src/luck.rs) | The [selected direction](luck.md) chooses the adjacent jie. Project the scaled duration using the original civil offset. |
| Which patterns occur across pillars? | [interactions.rs](../src/interactions.rs) | [Pairs and triples](interactions.md) test structural membership, with explicit direction and choice of 刑 convention. |
| Which lunar date corresponds to a Gregorian date? | [lunisolar/mod.rs](../src/lunisolar/mod.rs) | Search the month starts or use the year index for reverse conversion. Both directions share [one calendar table](lunisolar.md). |
| How do the six lines change? | [yi.rs](../src/yi.rs) | A [calendar cast](yi.md) shares the counted lunar month with Zi Wei and gives the same six line values accepted by the manual calculation. |
| Where do Zi Wei palaces and stars fall? | [ziwei.rs](../src/ziwei.rs) | A [lunar date, hour branch and explicit leap policy](ziwei.md) determine the chart. It shares Na Yin and the branch cycle, using the lunar year independently of Four Pillars. One caller-selected source assigns the four transformations by lunar year stem. The ten additional placements keep an explicit annual or monthly horse rule. |
| What ages fall in each palace? | [limits.rs](../src/ziwei/limits.rs) | [Nominal age labels](ziwei.md#palace-age-labels) use the natal chart and explicit sex. Only the direction helper is shared with the solar-year period calculation. |

## Keep three time decisions separate

1. **Instant.** Use `DateTime<FixedOffset>` with the original civil offset.
   A named zone can yield a gap or a fold. Guessing an occurrence could
   place the birth on the wrong side of a crossing. Year begins at Lichun,
   month at each *jie*, inclusive at the stored second.
2. **Wall label.** `four_pillars` delegates to `four_pillars_with_clock`
   with `Clock::Civil`. Local mean time removes the full civil offset and
   adds four minutes per degree east. Apparent time adds the equation of
   time. The resulting date and time control only day and hour. Feeding
   this label back as a timestamp would move the instant. Zi spans
   23:00–01:00. The [three policies](../README.md#what-the-clock-means)
   distinguish the day from the hour stem basis during its first hour.
3. **Calendar date.** `LunarDate` takes a date on the fixed +08 calendar.
   Months start on conjunction dates. The month containing the winter
   solstice is month 11. In a 13-month span between these anchors, the
   first month without a principal term repeats its predecessor's number.
   Event order within a day cannot decide ownership. See the [2033 example](lunisolar.md#two-solstice-intervals-around-2033).
   A lunar label alone cannot resolve a birth time or zone.

## Design choices

- Pass disputed conventions per call, so different conventions can coexist
  in one process. For example, `EarthGrowth` affects two stems' growth
  stages and leaves the pillars unchanged. A global school setting would
  hide this dependency.
- Use checked constructors for external labels. Reserve `cyclic` and
  `offset` for intentional wrapping. Preserve `MonthKind` for repeated
  months and the direction in `reference.ten_god(target)`. Display names
  and spelling variants are unsuitable as keys.
- Keep the calculations in one crate while they share types and a
  release cycle. The adapter builds outside the core dependency graph
  and locks its own host tooling. Precomputed tables keep the native
  and WebAssembly engines independent of Python, network access and
  a runtime ephemeris solver.

## Generated data and limits

[Python tools](../tools) use Skyfield's bundled time scales and JPL DE421
from `skyfield-data`. The outputs are checked in. Only table maintenance
needs Python. Use the [full rebuild procedure](../AGENTS.md#regenerate-the-tables).

| Generator | Rust output | Purpose |
| --- | --- | --- |
| [generate_terms.py](../tools/generate_terms.py) | [terms.rs](../src/terms.rs) | 24 apparent solar longitude crossings per year |
| [generate_delta_t.py](../tools/generate_delta_t.py) | [astro/delta_t.rs](../src/astro/delta_t.rs) | TT minus UT1 at 28-day intervals for the optional astronomy module |
| [generate_eot.py](../tools/generate_eot.py) | [eot.rs](../src/eot.rs) | Eight-day samples for six-point interpolation |
| [generate_lunisolar.py](../tools/generate_lunisolar.py) | [lunisolar/data.rs](../src/lunisolar/data.rs) | Conjunctions and principal terms assigned by unrounded +08 dates, cross-checked against stored term dates |

The full Gregorian years inside the kernel are **1900–2052**. Chart bounds
apply to the input civil year, even when a solar label crosses the limit.
Only lunar years **1900–2051** are complete. The modern projection can
differ from historical almanacs. Leap-second inputs are unsupported.

The Greenwich clock uses reconstructed UT1 before 1972 and UTC thereafter.
The solar clocks omit DUT1 (UT1 minus UTC). Historical offsets, Earth
rotation and future time-scale decisions limit accuracy near boundaries.
A finer numerical grid can prevent clock reversals without improving
physical accuracy. See [time scales](ephemeris.md#time-scales-and-accuracy)
and [adjacent ticks](solar-time.md#adjacent-ticks).

## Boundary decisions for the current API

- Keep the same civil input gate for the existing EoT, clock and chart functions.
  A standalone, instant-based [equation of time](spec/time.md#open-option-for-standalone-eot)
  could cover the union of valid instants. Changing the existing gate would
  make EoT succeed for some timestamps that cannot make a chart. Keep the
  distinction explicit if an independent ephemeris API needs that domain.
- Preserve the [observed lunar diagnostics](spec/lunar.md#compatibility-observations)
  for existing callers. The proposed change to 257 rejected calls would
  alter error handling without recovering any dates. A UI can ask for
  a complete lunar year before offering a leap-month selector.
- Keep the fixed [hidden stem slots](spec/relations.md). An application can
  render another order. A seasonal calculation needs its own rule and
  inputs and cannot infer weights from these positions.
- The public signatures already use Chrono dates and offsets. Replacing
  them would change caller types, leap-second validation and representable
  offsets. Retain the clock-free dependency while these operations fit its
  domain. The generators stay separate from runtime calculations.
  Require a table rebuild and an event-level comparison before changing
  their time data or ephemeris.
