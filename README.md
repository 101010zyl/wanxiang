# Wanxiang 万象

Wanxiang is a Rust library for astronomy, Chinese calendars and four
chart traditions. It calculates placements and timing from explicit
inputs, without reading the system clock, local zone, files or network.
The optional Python and WebAssembly bindings share one JSON interface.

| I want to… | Start here |
| --- | --- |
| Read a chart | [Build the offline Chinese viewer](app/README.md) and [try the examples](app/README.md#try-the-examples). Four Pillars, Zi Wei and the Sun/Moon comparison work without a data file. |
| Use the astronomy engine | Enable `astro` for [time and angles](#chart-angles), [positions](docs/luminaries.md), [observations from Earth](docs/observer.md) and [event searches](docs/events.md). |
| Build a chart application | See the [feature guide](docs/README.md) for Rust, [Python and JavaScript](bindings/README.md#json-calls) and viewer coverage of Four Pillars, Zi Wei Dou Shu, Western and Indian charts. |
| Reproduce a result | Run the [examples and tests](docs/README.md#run-the-examples), inspect the [public vectors](docs/spec/README.md) or [replay a viewer export](app/README.md#replay-an-export). |

Full Western and Indian natal charts and astronomical searches need
[JPL DE440s](docs/luminaries.md#state-sources). Supply the original file
or, in Rust and the bindings, a [fixed civil subset](docs/luminaries.md#civil-subset)
derived from it. The library verifies the bytes before use.
See [scope and limits](#scope-and-limits) for supported dates and clocks.

## Quick start

The examples use synthetic inputs. From a checkout with stable Rust,
give the example a Gregorian birth time with a known offset and a rule
for 23:00–23:59. It prints the year, month, day and hour pillars in that
order.

```sh
cargo run --locked --example pillars -- 2019-01-27T23:30:00+08:00 split
# 戊戌 乙丑 甲子 丙子
```

The API is experimental. For an application next to this checkout, add
the following entry under `[dependencies]` in its `Cargo.toml`.

```toml
wanxiang = { path = "../wanxiang" }
```

Each pillar is a typed `GanZhi` value.

```rust
use wanxiang::{DateTime, DayBoundary, Stem, four_pillars};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = DateTime::parse_from_rfc3339("2019-01-27T23:30:00+08:00")?;
    let chart = four_pillars(birth, DayBoundary::SplitZi)?;
    assert_eq!(chart.day.stem(), Stem::Jia);
    println!("{} {}", chart.day, chart.hour);
    Ok(())
}
```

## What the clock means

`four_pillars` uses the civil clock. To select a [solar clock](docs/solar-time.md),
pass `Clock::LocalMean(longitude)` or `Clock::LocalApparent(longitude)` to
`four_pillars_with_clock`. The longitude is positive east. Only day and hour
use the corrected date and time. For example, this birth is after Lichun
even though its apparent solar clock reads 16:01:47.

```sh
cargo run --locked --example pillars -- 2024-02-04T16:30:00+08:00 split apparent 116.4
# 甲辰 丙寅 戊戌 庚申
```

Use the original civil offset. `Z` chooses a UTC clock, so converting
to UTC first can change the civil day and hour. The example rejects
unknown offsets (`-00:00`). Check for this spelling before parsing in
your own application. Leap-second inputs are unsupported.

For a named zone, enable `features = ["iana"]` on the dependency.
In the example, give a local timestamp **without** an offset after the
zone name. Longitude controls the day/hour clock independently.

```sh
cargo run --locked --features iana --example pillars -- --zone Asia/Shanghai 2024-02-04T16:30:00 split apparent 116.4
# Resolved birth: 2024-02-04 16:30:00 +08:00
# Day/hour clock: 2024-02-04 16:01:47.143634975
# 甲辰 丙寅 戊戌 庚申
```

The displayed fractional seconds are interpolation output. The physical
timing uncertainty near a crossing is much larger.

The resolver rejects skipped and repeated times. If you know which
occurrence was intended, pass its explicit offset to the chart function.

```rust
use wanxiang::resolve_local;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = resolve_local("1990-07-01T12:00:00".parse()?, "Asia/Shanghai".parse()?)?;
    assert_eq!(birth.offset().local_minus_utc(), 9 * 3600);
    Ok(())
}
```

| CLI rule | `DayBoundary` | Day at 23:00 | Hour stem basis at 23:00 |
| --- | --- | --- | --- |
| `zi` | `ZiStart` | Next day | Next day |
| `split` | `SplitZi` | Selected date | Next day |
| `midnight` | `Midnight` | Selected date | Selected date |

The three rules agree outside 23:00–23:59 on the selected clock. Year
changes at Lichun and months at the twelve *jie*. All 24 solar terms
are available via `solar_terms(year)`. The [rules and derivation](docs/calculation.md)
include source references.

## Stems and branches

Use [directed relationships and fixed tables](docs/ganzhi.md) with any
pair, including the pillars of a chart. Every cycle index starts at zero.
A checked constructor returns `None` for a mismatched stem and branch.
The caller chooses how the Earth stems traverse the growth stages.

```rust
use wanxiang::{Branch, EarthGrowth, GanZhi, GrowthStage, Stem, TenGod};

fn main() {
    let p = GanZhi::new(Stem::Jia, Branch::Zi).unwrap();
    assert_eq!(p.offset(-1).index(), 59);
    assert_eq!(p.xun().void_branches(), [Branch::Xu, Branch::Hai]);
    assert_eq!(Stem::Jia.ten_god(Stem::Geng), TenGod::QiSha);
    let h = Branch::Yin.hidden_stems();
    assert_eq!(h.main(), Stem::Jia);
    let stage = Stem::Wu.growth_stage(Branch::Yin, EarthGrowth::FollowsFire);
    assert_eq!(stage, GrowthStage::ChangSheng);
}
```

Run `cargo run --locked --example fundamentals` to see the four pillars, hidden
stems, ten gods, NaYin, xun and both ways to choose a reference stem
for the growth stages. A renderer can choose how to label the day stem.

[Structural matches](docs/interactions.md) include 五合, 六合, 冲, 害, 破,
directed 刑, 三合 and 三会. Use `chart.ordered()` to keep pillar positions
and `chart.interactions(PunishmentRule::ClosedCycles)` to enumerate all
matches. The [example](examples/interactions.rs) retains two Water triples
that share their first two branches.

```sh
cargo run --locked --example interactions
```

## Ten-year periods

For the [start age and ten-year rule](docs/luck.md), use the original
offset birth. Choose a direction yourself or use the solar year stem.
Use `year_month` at a query instant to get its 流年 and 流月 pillars.

```rust
use wanxiang::{DateTime, luck::{Cycle, Direction, Sex}, year_month};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let birth = DateTime::parse_from_rfc3339("2024-01-30T02:27:08Z")?;
    let (year, _) = year_month(birth)?;
    let cycle = Cycle::new(birth, Direction::from_year(year.stem(), Sex::Female))?;
    let first = cycle.period(0);
    assert_eq!(first.pillar.to_string(), "丙寅");
    assert_eq!(first.start.to_rfc3339(), "2025-10-30T02:27:08+00:00");
    Ok(())
}
```

To see eight periods for a named-zone birth, append `--luck forward` or
`--luck reverse` to the pillars example. Period dates retain the birth's
fixed offset. They do not apply later daylight-saving transitions.

## Calendar conversion

Date conversion uses fixed +08 calendar days and the [modern month rules](docs/lunisolar.md).

```rust
use wanxiang::lunisolar::{LunarDate, MonthKind, days_in_month, leap_month};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lunar = LunarDate::from_gregorian("2033-12-22".parse()?)?;
    assert_eq!(lunar, LunarDate::new(2033, 11, MonthKind::Leap, 1)?);
    assert_eq!(lunar.to_gregorian().to_string(), "2033-12-22");
    assert_eq!(days_in_month(2033, 11, MonthKind::Leap)?, 29);
    assert_eq!(leap_month(2033)?, Some(11));
    Ok(())
}
```

Both directions cover Gregorian 1900-01-01 through 2052-12-31. Annual
leap queries cover complete lunar years 1900–2051. Historical publications
can use a different reference meridian.

## Zi Wei Dou Shu

Select a lunar date and an hour branch. In the first hour of lunar
1984 the life and body palaces coincide at 丙寅. The Fire Six bureau
places Zi Wei at 酉. This uses the lunar year even before Lichun.

```rust
use wanxiang::{Branch, lunisolar::LunarDate, ziwei::{Chart, LeapMonth, Palace, Star}};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let lunar = LunarDate::from_gregorian("1984-02-02".parse()?)?;
    let chart = Chart::new(lunar, Branch::Zi, LeapMonth::Following);
    assert_eq!(chart.palace(Palace::Life).to_string(), "丙寅");
    assert_eq!(chart.position(Star::ZiWei), Branch::You);
    Ok(())
}
```

Run `cargo run --locked --example ziwei` to see both leap-month choices
for December 22, 2033. The [rules](docs/ziwei.md) cover the twelve
palaces, Body, the bureau and eighteen base stars. For
[ten more placements](docs/ziwei.md#ten-additional-placements) call
`chart.auxiliary(ziwei::HorseRule::BirthYear)` or choose `CountedMonth`
for a monthly Tian Ma.
Choose a `ziwei::TransformationTable` explicitly for the birth-year 四化.
Use `chart.limits(luck::Sex::Female).ages(ziwei::Palace::Life)` for
the [decade interval and first minor age](docs/ziwei.md#palace-age-labels)
in Life. Changing the direction rule leaves the natal placements fixed.
Use `chart.position(chart.transformations(table).ke)` for the branch of
the star assigned to 化科.

## Six-line figures

Use the Rust [Yi module](docs/yi.md) with six values from bottom to
top, or call `yi::Meihua::calendar` with a lunar date, hour branch and
leap-month choice. Both paths produce the same type of cast.

```rust
use wanxiang::yi::{Cast, Line, MutualRule};
let cast = Cast { lines: [9, 8, 7, 7, 7, 8].map(|n| Line::from_number(n).unwrap()) };
assert_eq!(cast.original().name(), "革");
assert_eq!(cast.changed().name(), "咸");
assert_eq!(cast.mutual(MutualRule::InnerLines).name(), "姤");
```

## Chart angles

Enable `astro` for the [four chart angles](docs/astronomy.md) in
the tropical and Lahiri zodiacs. The [bindings](bindings/README.md#chart-angles)
include this feature. Use `astro::estimate_time` or supply both corrections.
For example,
at longitude 0°, latitude 51.5° N use these illustrative corrections.

```rust
use wanxiang::{DateTime, astro::Epoch};
let birth = DateTime::parse_from_rfc3339("2000-01-01T12:00:00Z").unwrap();
let epoch = Epoch::new(birth, 0.355, 63.829).unwrap();
let east = 0.0;
let tropical = epoch.axes(east, 51.5).unwrap();
let sidereal = epoch.lahiri_axes(east, 51.5).unwrap();
assert!((tropical.ascendant - 24.29054815).abs() < 1e-8);
assert!((sidereal.ascendant - 0.43732579).abs() < 1e-8);
```

Use that same epoch for the [Sun and Moon](docs/luminaries.md).
`epoch.luminaries(None)` selects the built-in approximation. Supply a
verified local DE440s kernel for a higher precision calculation.
With that file, `epoch.planets(&kernel)` gives [ten bodies and their
motion](docs/luminaries.md#ten-bodies-and-their-motion), using system
barycenters for Mars through Pluto.
Choose [mean or true lunar nodes](docs/nodes.md) with
`epoch.mean_nodes()` or `epoch.true_nodes(&kernel)`.
For a [lunar mansion and quarter](docs/nakshatra.md), pass the Moon's
`lahiri_deg` to `astro::Nakshatra::from_sidereal`.

For [a view from a WGS84 site](docs/observer.md), supply the site's
height and polar motion to `epoch.observe(&kernel, body, site, pole)`.
Use [daily IERS samples](docs/eop.md) for Earth rotation or provide
your own corrections. [Python and WASM](bindings/README.md#observations-from-earth)
accept the same three choices of clock source as Rust.
The [Rust example](examples/observer.rs) gives the Moon's apparent
equatorial and airless horizontal coordinates, range and light time.
Search a [day of local events](docs/local-events.md) with
`kernel.local_events` for altitude crossings, twilight and transits.
Natal charts continue to use geocentric planetary positions.

For [tropical houses](docs/houses.md) call `epoch.houses(east, 51.5, system)`
with `astro::HouseSystem::WholeSign`, `Equal` or `Placidus`.
[Major aspects](docs/aspects.md) use signed rates and an explicit orb.
For [D1 and D9](docs/nakshatra.md#d1-and-d9-placements) classify the
Lahiri Ascendant and each sidereal position with `Nakshatra`. Use
`Body::graha_drishti` for [full D1 aspects](docs/aspects.md#indian-full-graha-drishti).
For [all sixteen divisions](docs/nakshatra.md#sixteen-parashari-divisions)
use `indian::Division::new(n)` with the original sidereal degrees.
The Indian chart also exposes [D1 yoga combinations](docs/yogas.md)
and [Vimsopaka Bala](docs/strength.md) with each division's points.
Use the same epoch and verified kernel for both complete charts. The
[natal requests](bindings/README.md#natal-placements) in Python and
WebAssembly use these Rust constructors.

```rust
use wanxiang::{astro::{Body, De440s, Epoch}, indian, western};

fn compare(epoch: Epoch, kernel: &De440s<'_>) -> Result<(), wanxiang::Error> {
    let west = western::Chart::new(epoch, kernel, 0., 51.5, western::HouseSystem::Equal)?;
    let india = indian::Chart::new(epoch, kernel, 0., 51.5, indian::NodeModel::Mean)?;
    let moon = india.placement(Body::Moon).unwrap();
    println!("Moon signs in tropical and Lahiri D1: {} and {}",
        west.placement(Body::Moon).unwrap().sign, moon.placement.d1_sign);
    let d10 = indian::Division::new(10).unwrap();
    let tenth = d10.placement(moon.planet.position.lahiri_deg, india.axes.ascendant).unwrap();
    println!("D10 Moon in house {}", tenth.house);
    let score = india.vimsopaka(Body::Moon).unwrap();
    println!("Moon across 16 divisions {}", score.shodashavarga);
    println!("D1 combinations {:?}", india.yogas());
    println!("Major aspects within six degrees: {}", west.aspects(6.)?.len());
    Ok(())
}
```

For [Shadbala](docs/shadbala.md) call `epoch.shadbala(kernel, east, latitude)`.
Each of the seven rows exposes the six strengths and a threshold ratio.
The solar clock requires a complete sunrise-to-sunrise day.

Use `india.ashtakavarga()` to trace the [eight contributors](docs/ashtakavarga.md)
through both reductions and the sign and planet products. Call
`bhava_bala()` on a Shadbala result for [twelve house strengths](docs/bhava.md).

With two Western charts, `a.synastry(&b, 2.)` tests all 100 body
pairs and gives reciprocal house placements. Use
`a.midpoint_composite(&b, western::CompositeHouses::Equal, 2.)` for
the [midpoint chart](docs/relationships.md). Both examples use a 2° orb.

For a [Davison chart](docs/davison.md), use `western::Birth::davison`
with a signed-coordinate or spherical midpoint. The fixed composite
supports transit snapshots and exact searches. For [progressed synastry](docs/davison.md#progressed-synastry),
advance each person's chart to the same target, then compare either
progressed chart with the other natal chart or compare both progressions.

When the birth time is uncertain, search [a window of up to 24 hours](docs/events.md#birth-time-windows)
with `kernel.birth_changes(start, end, east, latitude, system)`.
This reports repeated sign, house and Lahiri quarter changes even
when the placements at the two ends agree.

For [turns and crossings](docs/events.md) pass the body's
`Body` value, a TT interval and fixed longitude targets to
`kernel.tropical_events` or `kernel.lahiri_events`. With a birth epoch,
use [Western transits and solar returns](docs/events.md#western-transits-and-solar-returns)
or [Lahiri sign entries counted from the natal Moon](docs/events.md#indian-transits).
For [secondary progressions and true solar arc](docs/progressions.md)
use `epoch.western_progressions` at a target instant or
`epoch.progression_events` for contacts with the natal chart over a TT interval.
For [progressed angles and houses](docs/progressions.md#angles-and-houses)
use `epoch.progressed_houses` with an explicit angle method.
For [Vimshottari](docs/vimshottari.md)
pass the Moon's sidereal longitude and the chosen year length to
`astro::vimshottari`. The [timeline requests](bindings/README.md#timelines)
use the same verified DE440s handle as the natal requests.

To [display an event locally](docs/astronomy.md#event-time), pass its
`tt_seconds` to `astro::clock_from_tt`. With the `iana` feature, use
`zone.at(instant)` to apply the offset in force at that instant.
The [clock requests](bindings/README.md#event-time) in Python and
WebAssembly work without an ephemeris file.

Wanxiang uses routines derived from licensed IAU SOFA software via
sofars. SOFA does not provide or endorse Wanxiang. See the
[astronomy notices](bindings/NOTICE-SOFARS.txt).

## Scope and limits

Wanxiang supports **1900–2052** by local Gregorian year. The built-in
Sun/Moon model can run out of coverage at the very start of 1900.
The [calendar ephemeris](docs/ephemeris.md)
uses JPL DE421, estimated UT1 before 1972 and UTC thereafter. The projection
retains TAI−UTC at 37 seconds under the planned move to continuous UTC.
Whole-second storage does not imply whole-second accuracy. Treat results
close to a crossing with care. The optional zone database is **2026f** in
this lockfile. Supply an independently verified fixed offset where newer
rules apply. Historical offsets can also be uncertain.

Solar clocks use UTC as a proxy for UT1 after 1971 and omit DUT1. For Four
Pillars, a lunar label alone cannot identify a birth instant. The library
provides calculations without interpretation or predictive claims.

## Contributing

Use the [draft rules and public test vectors](docs/spec/README.md) to
work through boundary cases and compare results with Rust.
Read the [architecture](docs/architecture.md) for module responsibilities
and design choices. The [contributor guide](AGENTS.md) covers focused
tests, CI and offline table regeneration. To browse the full API, run
`cargo doc --locked --no-deps --all-features --open` from the checkout.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
