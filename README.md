# Wanxiang 万象

Compute the Four Pillars (BaZi) of a Gregorian birth and convert between Gregorian and modern Chinese lunisolar dates in Rust. The caller supplies a civil clock and a late-Zi rule. The library returns four typed stem-branch pairs. It reads no system clock, local time zone, files or network.

```sh
cargo run --example pillars -- 2019-01-27T23:30:00+08:00 split
# 戊戌 乙丑 甲子 丙子
```

Use a path or Git dependency while the API is experimental. No package publication is required.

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
cargo run --example pillars -- 2024-02-04T16:30:00+08:00 split apparent 116.4
# 甲辰 丙寅 戊戌 庚申
```

Use local civil time with its known offset. `Z` chooses a UTC clock. Converting to UTC before calculation can change the day and hour. The CLI rejects unknown offsets (`-00:00`) and leap seconds. Enable feature `iana` for historical rules, for example `resolve_local("1990-07-01T12:00:00".parse()?, "Asia/Shanghai".parse()?)?`. The resolver rejects gaps and folds. Supply a resolved offset if you know which occurrence was intended.

| CLI rule | Day at 23:00 | Hour stem basis at 23:00 |
| --- | --- | --- |
| `zi` | Next day | Next day |
| `split` | Selected date | Next day |
| `midnight` | Selected date | Selected date |

There is no implicit profile. Year changes at Lichun and months at the twelve *jie*. All 24 solar terms are available via `solar_terms(year)`. The [rules and derivation](docs/calculation.md) include source references.

## Stems and branches

Use [directed relationships and fixed tables](docs/ganzhi.md) with any
pair, including the pillars of a chart. Every cycle index starts at zero.
A checked constructor returns `None` for a mismatched stem and branch.
The caller chooses how the Earth stems traverse the growth stages.

```rust
use wanxiang::{Branch, EarthGrowth, GanZhi, GrowthStage, Stem, TenGod};

let p = GanZhi::new(Stem::Jia, Branch::Zi).unwrap();
assert_eq!(p.offset(-1).index(), 59);
assert_eq!(p.xun().void_branches(), [Branch::Xu, Branch::Hai]);
assert_eq!(Stem::Jia.ten_god(Stem::Geng), TenGod::QiSha);
let h = Branch::Yin.hidden_stems();
assert_eq!(h.main(), Stem::Jia);
let stage = Stem::Wu.growth_stage(Branch::Yin, EarthGrowth::FollowsFire);
assert_eq!(stage, GrowthStage::ChangSheng);
```

Run `cargo run --example fundamentals` to see the four pillars, hidden
stems, ten gods, NaYin, xun and both ways to choose a reference stem
for the growth stages. A renderer can choose how to label the day stem.

## Calendar conversion

Date conversion uses fixed +08 calendar days and the [modern month rules](docs/lunisolar.md).

```rust
use wanxiang::lunisolar::{LunarDate, MonthKind, days_in_month, leap_month};

let lunar = LunarDate::from_gregorian("2033-12-22".parse()?)?;
assert_eq!(lunar, LunarDate::new(2033, 11, MonthKind::Leap, 1)?);
assert_eq!(lunar.to_gregorian().to_string(), "2033-12-22");
assert_eq!(days_in_month(2033, 11, MonthKind::Leap)?, 29);
assert_eq!(leap_month(2033)?, Some(11));
```

Both directions cover Gregorian 1900-01-01 through 2052-12-31. Annual
leap queries cover complete lunar years 1900–2051. Historical publications
can use a different reference meridian.

## Scope and limits

Wanxiang supports **1900–2052** by local Gregorian year. The [ephemeris](docs/ephemeris.md) uses JPL DE421, estimated UT1 before 1972 and UTC thereafter. The projection retains TAI−UTC at 37 seconds under the planned move to continuous UTC. Whole-second storage does not imply whole-second accuracy. Treat results close to a crossing with care. The optional zone database is **2026f** in this lockfile. Supply an independently verified fixed offset where newer rules apply. Historical offsets can also be uncertain.

Solar clocks use UTC as a proxy for UT1 after 1971 and omit DUT1. Direct chart construction from lunar labels, luck periods and interpretation are outside this version. No predictive claims are made. See [development notes](AGENTS.md) for tests, API docs and next steps.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
