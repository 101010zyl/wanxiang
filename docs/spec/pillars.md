# WX-P · Draft · Lichun, jie and late Zi

## Proposed rule

Take an offset timestamp (civil year 1900–2052, no leap seconds), a
[selected clock](../solar-time.md) and one day policy. The chart rejects
a leap second (`LeapSecond`) or an unsupported year (`OutOfRange`).
See [WX-T](time.md) for validation and clock limits. Use the original
instant for year and month. Use the selected **label**, including its
date carry, for day and hour.
All four results are cycle indices modulo 60, with 甲子 at 0. Use
nonnegative remainders, including for dates before an anchor. Read stem
and branch as [indices](relations.md) modulo 10 and 12 respectively.

**Events.** In row Y − 1900 for civil year Y, each column i (0–23)
of the [term table](../ephemeris.md)
represents an apparent geocentric solar longitude of (285 + 15i) mod 360
degrees. The physical model uses DE421 and the true ecliptic of date.
The table rounds to the nearest second on its Greenwich scale. Compare
the input at full precision with that **stored** instant T. The new
interval starts at T. An event at noon therefore leaves the last
nanosecond of the morning in the previous interval. This precision
specifies ownership even when the physical crossing is uncertain.

Count even columns with T ≤ input as n. Odd columns (中气) have no effect.
Column 2 (立春) advances both pillars. Every other even column advances
only the month. Lunar New Year has no role. The January boundary has no
nearby term, so switching civil years there preserves both results.

- Solar year S is Y − 1 if n < 2, otherwise Y. Year index is S − 1984.
- Count months from 寅 as k = (n + 10) mod 12. Month index is
  2 + 12 × (S − 1984) + k. Thus before 小寒, k = 10, then 11 until 立春.

**Wall time.** Count Gregorian days from 2019-01-27 to the label's date,
giving base index d. For integer hour h, branch b = floor((h + 1)/2) mod 12.
Use day d and hour basis d except during [23:00, 24:00).

| Policy | Day in that interval | Basis q for hour stem |
| --- | --- | --- |
| ZiStart | d + 1 | d + 1 |
| SplitZi | d | d + 1 |
| Midnight | d | d |

Hour index is 12q + b. The stem is (2q + b) mod 10. At 00:00 use
the new date once. The branch remains 子 until 01:00, when it becomes 丑.
See the [derivation and witnesses](../calculation.md) for 命理探源,
HKO tables 2–5 and Liu's day anchor. The three policies are explicit
choices. Neither the numerical tie rule nor a unique late-Zi policy
follows from a historical source.

## Reading the [vectors](pillars.tsv)

Each row gives three exact results separated by `|`, for **−1, 0, +1 ns**
relative to the input, in order. Clocks are `c` (civil), `m` (mean)
or `a` (apparent), the latter two followed by signed degrees east.
All event cases use a zero civil offset and SplitZi.

- `given` supplies an invented event as timestamp/column. Apply only the
  rule to these times. The API cannot inject them. `table` uses
  year/column from `solar_terms` as input to `four_pillars_with_clock`
  and `clock_time`. Compare **year,month,side**.
  Side is −1, 0 or 1 as the selected naive label reads before, at or
  after the UTC display of T. It has no bearing on ownership. At +15°
  mean time is one hour ahead, so at T − 1 ns the label is already
  past T. At −30° the two-hour shift dominates the seasonal correction.
- `days` supplies a UTC timestamp. Each result lists **day,q,hour**
  for ZiStart / SplitZi / Midnight in that order. Compare chart day and hour
  directly and check the stem implied by q. The basis itself is inferred
  from the choice between adjacent dates, never returned separately.

The 1984 寅 month starts at index 2 in year 0. Step backward one month
for 丑 in year 59, or forward one for 卯. The 330° event in between
does nothing. For 2000-12-31 the anchor difference is −6,601 days,
giving d = 59. A late 子 hour can therefore wrap to 0 even while the
day remains 59. These are arithmetic predictions. The table supplies
the event inputs, so agreement cannot validate the ephemeris.
For replay outside Rust, the [stored 1984 seconds](../../src/terms.rs)
for columns 0, 2, 3 and 4 are 442208451, 444755924, 446037372 and
447326679 respectively. These are same-source inputs. For instance
P05 uses 1984-02-04 15:18:44 UTC. One ns earlier the mean label at +15°
already reads 16:18:43.999999999, but the pillars still belong to 丑
in year 59.

**Compatibility and open scope.** The stored-second tie and all three
policies follow the existing [chart contract](../architecture.md).
Retaining stored seconds preserves these boundaries. Comparing to
unrounded roots in a future model could reassign births between the two
instants and would require new event data and a compatibility decision.
