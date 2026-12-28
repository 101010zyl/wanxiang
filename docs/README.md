# Wanxiang feature guide

[Read a chart offline](../app/README.md) · [Run examples](#run-the-examples) ·
[Trace a calculation](architecture.md) · [Look up a JSON request](../bindings/README.md#json-calls)

The Rust API and optional Python and WebAssembly bindings are experimental.
The viewer column describes the local Chinese HTML build. The separate
[static reader](../app/reader/README.md) implements a shared birth record
and four summaries from the [design proposal](../app/design.md). For current controls, use the [viewer guide](../app/README.md).

**DE440s** marks a calculation that needs the [JPL ephemeris](luminaries.md#state-sources).
Rust and both bindings can also use a verified [civil subset](luminaries.md#civil-subset).
The [operation table](../bindings/README.md#json-calls) tells you which
calculator to call. All examples use synthetic inputs.

## Four Pillars and Zi Wei Dou Shu

These calculations use embedded tables. Enable Rust's `iana` feature
for named time zones. A fixed offset works without it.

| Rules and limits | Rust | Python / WebAssembly | Offline viewer | Tests |
| --- | --- | --- | --- | --- |
| [Four Pillars](calculation.md) and [solar clocks](solar-time.md). The selected clock affects day and hour only. | [Pillars](../src/lib.rs), [zones](../src/zone.rs) | [Civil and solar input](../bindings/README.md#four-pillars) | [四柱八字](../app/README.md#input-conventions), three rollover choices | [Pillars](../tests/pillars.rs), [clocks](../tests/solar.rs) |
| [Stems and branches](ganzhi.md), [interactions](interactions.md) and [ten-year periods](luck.md) | [Relations](../src/relations.rs), [cycles](../src/luck.rs) | [Annotations](../bindings/README.md#annotated-pillars) and optional periods | Details and eight periods with automatic or manual direction | [Pairs](../tests/interactions.rs), [periods](../tests/luck.rs) |
| [Calendar conversion](lunisolar.md) uses fixed +08 dates. [Solar terms](ephemeris.md) mark instants. | [Calendar](../src/lunisolar/mod.rs), [terms](../src/lib.rs) | [Dates and terms](../bindings/README.md#json-calls) | Used in charts, no standalone converter | [Calendar](../tests/lunisolar.rs) |
| [Zi Wei Dou Shu](ziwei.md) takes a lunar date and hour branch. Ages are nominal, with no exact switch dates. | [Chart](../src/ziwei.rs), [ages](../src/ziwei/limits.rs) | [Palaces, stars and ages](../bindings/README.md#zi-wei-dou-shu) | [紫微斗数](../app/README.md#input-conventions), 18 or 28 stars, three transformation tables | [Zi Wei](../tests/ziwei.rs) |
| [Six-line figures and calendar casts](yi.md) | [Yi](../src/yi.rs) | Unavailable | Unavailable | [Yi](../tests/yi.rs) |

## Astronomy

Enable `astro` for this section and both chart traditions below. Use
[unrounded values](astronomy.md) for decisions near a boundary.

| Rules and limits | Rust | Python / WebAssembly | Offline viewer | Tests |
| --- | --- | --- | --- | --- |
| [Time scales, angles and zodiac origins](astronomy.md) | [Epoch](../src/astro.rs), [clock](../src/astro/clock.rs) | [Explicit or estimated corrections](../bindings/README.md#chart-angles), [TT conversion](../bindings/README.md#event-time) | [双黄道对照](../app/README.md#input-conventions) uses estimates. Provide a site for angles. | [Time and angles](../tests/astro.rs) |
| [Daily Earth orientation](eop.md) | [earth_orientation](../src/astro/eop.rs) | [IERS input](../bindings/README.md#observations-from-earth) | Unavailable | [Leap days and gaps](../tests/eop.rs) |
| [Geometric positions, distances and velocities](luminaries.md#geometric-states) · **DE440s** | [De440s](../src/astro/spk.rs) | [`geometric_state`](../bindings/README.md#geometric-states) | Unavailable | [State vectors](../tests/luminaries.rs) |
| [Rise, set, twilight and local meridian transits](local-events.md) · **DE440s** | [De440s::local_events](../src/astro/local_events.rs) | [`local_events`](../bindings/README.md#local-events) | Unavailable | [Horizon events](../tests/local_events.rs) |
| [Topocentric apparent directions and range](observer.md) · **DE440s** | [Epoch::observe](../src/astro/observer.rs) · [example](../examples/observer.rs) | [`observe`](../bindings/README.md#observations-from-earth) | Unavailable | [Station](../src/astro/observer.rs), [observations](../tests/observer.rs) |
| [Sun and Moon](luminaries.md) have a built-in approximation. Ten bodies and [true nodes](nodes.md) need **DE440s**. | [Positions](../src/astro/luminaries.rs), [nodes](../src/astro/nodes.rs) | [Sun and Moon](../bindings/README.md#sun-and-moon), [ten bodies](../bindings/README.md#ten-bodies), [nodes](../bindings/README.md#lunar-nodes) | [Positions and motion](../app/README.md#ephemeris-and-motion). Node choice in Indian natal charts only. | [Positions](../tests/luminaries.rs), [nodes](../tests/nodes.rs) |
| [Turns and crossings](events.md) · **DE440s** | [Events](../src/astro/events.rs) | [Targets in either zodiac](../bindings/README.md#timelines) | [Timelines](../app/README.md#timelines) with preset targets | [Events](../tests/events.rs) |
| [Birth-time windows](events.md#birth-time-windows) · **DE440s**. Up to 24 TT hours at latitudes within ±66°. | [Sensitivity](../src/sensitivity.rs) | [Window search](../bindings/README.md#birth-time-windows) | [Signs, houses and quarters](../app/README.md#birth-time-sensitivity), excluding nodes and aspects | [Windows](../tests/events.rs) |

## Western charts

Full charts and searches need **DE440s**. Rust can also compute
[houses](houses.md) from an epoch and site or [aspects](aspects.md)
from supplied positions and rates.

| Rules and limits | Rust | Python / WebAssembly | Offline viewer | Tests |
| --- | --- | --- | --- | --- |
| Tropical natal chart with whole-sign, equal or Placidus houses. Placidus can have no solution. | [Chart](../src/western.rs) | [Placements and optional aspects](../bindings/README.md#natal-placements) | [Wheel, cusps and matrix](../app/README.md#western-wheel) | [Natal](../tests/natal.rs), [houses](../tests/houses.rs), [aspects](../tests/aspects.rs) |
| [Transits and solar returns](events.md#western-transits-and-solar-returns) | [Transits](../src/western/transits.rs) | [Exact contacts](../bindings/README.md#timelines) | [Timeline](../app/README.md#timelines) includes return times only | [Events](../tests/events.rs) |
| [Secondary progressions and true solar arc](progressions.md) | [Progressions](../src/western/progressions.rs) | [Positions, houses and contacts](../bindings/README.md#timelines) | Unavailable | [Progressions](../tests/progressions.rs) |
| [Synastry and midpoint charts](relationships.md). Composites use whole-sign or equal houses. | [Relationships](../src/western/relationships.rs) | [Two natal charts](../bindings/README.md#synastry-and-midpoint-composites) | Unavailable | [Pairs](../tests/relationships.rs) |
| [Davison charts, composite transits and progressed synastry](davison.md) | [Davison](../src/western/davison.rs), [transits](../src/western/composite_transits.rs), [progressed pairs](../src/western/progressed_synastry.rs) | [Relationship timing](../bindings/README.md#relationship-timing) | Unavailable | [Timing](../tests/relationship_time.rs) |

## Indian charts

Full charts, strengths and transits need **DE440s**. Given sidereal
longitudes, Rust can also compute divisions and periods directly.
The bindings accept supplied longitudes for divisions. Their period
request derives the Moon's position from the file.

| Rules and limits | Rust | Python / WebAssembly | Offline viewer | Tests |
| --- | --- | --- | --- | --- |
| [Lahiri placements and 16 divisions](nakshatra.md), [D1 aspects](aspects.md#indian-full-graha-drishti) | [Chart](../src/indian.rs), [divisions](../src/indian/varga.rs) | [Natal chart or one division](../bindings/README.md#natal-placements) | [D1 and D9 only](../app/README.md#indian-divisions), [two layouts](varga.md) | [Natal](../tests/natal.rs), [divisions](../tests/varga.rs) |
| [D1 yoga placements](yogas.md) and [four divisional scores](strength.md) | [Yogas](../src/indian/yogas.rs), [Vimsopaka](../src/indian/strength.rs) | [Natal options](../bindings/README.md#natal-placements) | Unavailable | [Yogas](../tests/yogas.rs), [strength](../tests/strength.rs) |
| [Shadbala](shadbala.md) and [Bhava Bala](bhava.md) need a [complete solar day](kala.md). [Ashtakavarga](ashtakavarga.md) works independently. | [Six strengths](../src/indian/shadbala.rs), [houses](../src/indian/bhava.rs), [signs](../src/indian/ashtakavarga.rs) | [Planetary](../bindings/README.md#six-strengths), [sign and house results](../bindings/README.md#ashtakavarga-and-house-strength) | Unavailable | [Planets](../tests/shadbala.rs), [houses](../tests/bhava.rs), [signs](../tests/ashtakavarga.rs) |
| [Vimshottari](vimshottari.md) and [transits](events.md#indian-transits) | [Periods](../src/indian/vimshottari.rs), [transits](../src/indian/transits.rs) | [Two period levels and ten possible moving bodies](../bindings/README.md#timelines) | [Timeline](../app/README.md#timelines) with up to seven moving bodies | [Periods](../tests/vimshottari.rs), [events](../tests/events.rs) |

## Run the examples

From the repository root with stable Rust, try these without an ephemeris file.

```sh
cargo run --locked --example pillars -- 2000-01-01T20:00:00+08:00 midnight
cargo run --locked --example ziwei
cargo test --locked --all-features --test astro --test houses --test varga
```

The first prints 己卯 丙子 戊午 壬戌 for the [Shanghai example](../app/README.md#try-the-examples). The second compares two leap-month
rules. For complete Western and Indian examples, run the [two natal
chart tests](../tests/natal.rs) with a local file. The last command
also runs the rest of the native suite, including ignored kernel cases.

```sh
export DE440S=/absolute/path/to/de440s.bsp
cargo test --release --locked --features astro --test natal -- --include-ignored
cargo test --release --locked --all-features -- --include-ignored
```

Default [CI](../.github/workflows/ci.yml) skips kernel-dependent success
cases. Check the [binding tests](../bindings/README.md#test-coverage)
and [offline browser tests](../app/README.md#browser-tests) separately.
For expected values, see the [draft rules and fixtures](spec/README.md),
[astronomy cases](spec/astronomy.md) and [table rebuild instructions](../AGENTS.md#regenerate-the-tables).
