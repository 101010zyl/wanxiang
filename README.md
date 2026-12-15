# Wanxiang 万象

Compute the Four Pillars (BaZi) of a Gregorian birth in Rust. The caller supplies a civil clock and a late-Zi rule. The library returns four typed stem-branch pairs. It reads no system clock, local time zone, files or network.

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

Use local civil time with its known offset. `Z` chooses a UTC clock. Converting to UTC before calculation can change the day and hour. The CLI rejects unknown offsets (`-00:00`) and leap seconds. Enable feature `iana` for historical rules, for example `resolve_local("1990-07-01T12:00:00".parse()?, "Asia/Shanghai".parse()?)?`. The resolver rejects gaps and folds. Supply a resolved offset if you know which occurrence was intended.

| CLI rule | Day at 23:00 | Hour stem basis at 23:00 |
| --- | --- | --- |
| `zi` | Next day | Next day |
| `split` | Civil day | Next day |
| `midnight` | Civil day | Civil day |

There is no implicit profile. Year changes at Lichun and months at the twelve *jie*. All 24 solar terms are available via `solar_terms(year)`. The [rules and derivation](docs/calculation.md) include source references.

## Scope and limits

M1 supports **1900–2052** by local Gregorian year. The [ephemeris](docs/ephemeris.md) uses JPL DE421, estimated UT1 before 1972 and UTC thereafter. Future leap seconds are unknown. Whole-second storage does not imply whole-second accuracy. Treat results close to a crossing with care. The optional zone database is **2025b** in this lockfile. It misses later changes, including Vancouver in late 2026. Supply an independently verified fixed offset where newer rules apply. Historical offsets can also be uncertain.

Lunisolar input, local mean or apparent solar time, luck periods and interpretation are outside this version. No predictive claims are made. See [development notes](AGENTS.md) for tests, API docs and next steps.

Licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
