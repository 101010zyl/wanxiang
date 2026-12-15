# From civil time to four cycle indices

All indices are zero-based with Jia-Zi at zero. Reduce modulo 60 using Euclidean remainders. A cycle index fixes the stem modulo 10 and branch modulo 12, so invalid pairs cannot occur. See the [Hong Kong Observatory tables 2–5](https://www.hko.gov.hk/en/gts/time/stemsandbranches.htm) for the pairs, hours and starting stems.

## Year and month

We follow the solar year and month described by Yuan Shushan in [Ming Li Tan Yuan, 推年法 and 推月法](https://libokang.com/zh-hans/classics/bazi/tracing-the-sources-of-destiny-theory/). Use the [instant of crossing](ephemeris.md), inclusive. Lunar New Year and the intervening 12 *zhongqi* do not move either pillar.

Count the *jie* since January 1 by halving the number of elapsed solar terms and rounding up. The first two are Xiaohan (285°, Chou) and Lichun (315°, Yin). No event is close enough to January 1 to cross that year boundary under any supported offset. For local year Y and count n, the solar year S is Y − 1 when n < 2 and Y otherwise. Its index is S − 4, giving Jia-Zi in 1984. The Yin month in a Jia year starts at Bing-Yin, index 2. Each year advances that starting pair by twelve places.

```text
month = 12 × (S − 4) + 2 + ((n + 10) mod 12)
```

This counts December's Zi as month 10 from Yin and the following Chou as month 11. At Lichun, a new year and its first month start together.

## Day and hour

Let D denote the local Gregorian date, with Jan 1 of year 1 numbered 1. Its [Julian day number at noon](https://aa.usno.navy.mil/data/JulianDate) is D + 1721425. [Liu, equation 1](https://ytliu0.github.io/ChineseCalendar/sexagenary.html) gives 2019-01-27 as Jia-Zi at JDN 2458511. Subtract 11 from the local noon JDN to get the civil day index modulo 60. Truncating a fractional astronomical Julian date would introduce a noon transition.

The hour branch is ceil(hour / 2) modulo 12. Zi runs from 23:00 inclusive to 01:00 exclusive. A Jia day starts with Jia-Zi. The hour index is 12 times the chosen day basis plus the branch. Only 23:00–23:59:59… distinguishes the policies.

- `SplitZi` retains the civil date for the day and advances the hour basis. [Chen Wen, San Cai Fa Mi](https://www.shidianguji.com/book/SDZJ0165/chapter/1k4pzvrdogco6) gives the late Zi of a Jia day as Bing-Zi.
- `ZiStart` treats all of Zi as belonging to the following day from 23:00. This convention uses the start of the [Zi interval described by Liu](https://ytliu0.github.io/ChineseCalendar/sexagenary.html) as the day boundary. See also [Tyme’s default policy](https://github.com/6tail/tyme4rs/blob/84fec158fb7b054b67c5862c58166a4d5f9050ff/src/tyme/eightchar/provider.rs).
- `Midnight` applies the same civil date to both lookups in the HKO tables. This explicit convention changes the hour stem at midnight within one Zi interval.

For example, at 2019-01-27 23:30 UTC+08 the day/hour results in that order are 甲子/丙子, 乙丑/丙子 and 甲子/甲子. The year/month stay 戊戌/乙丑. The [2019 calendar](https://www.hko.gov.hk/en/gts/time/calendar/pdf/files/2019e.pdf) places the date well between Xiaohan and Lichun.

## Implementation choices

One crate keeps the hot path a table search and integer arithmetic. Chrono supplies Gregorian validation, ordinal dates and offsets with the system clock feature disabled. The optional tzdb dependency embeds IANA rules (2026f in this lockfile). The tz-rs resolver uses a stack buffer and reports gaps and folds. This separates zone data updates from date arithmetic. Inspect `IANA_TZDB_VERSION` before relying on recent zone changes. No dependency defines the BaZi rules. The only Chinese labels in runtime code are in display formatting. Bindings can consume cycle indices independently.

A future solar-clock option must preserve the physical instant for year and month. Clock correction, DST removal, longitude, equation of time and day carry need separate tests. A lunar year boundary needs a specified calendar and month-stem policy. These options are not silently approximated.
