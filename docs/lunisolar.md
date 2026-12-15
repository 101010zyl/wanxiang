# Modern Chinese calendar dates

The [calendar module](../src/lunisolar/mod.rs) projects the modern month
rules backward and forward on a fixed +08 clock. Its input is a Gregorian
**date**. A caller starting with an instant must first choose the desired
calendar date. The library never applies a birth zone, solar correction,
late-Zi rule or Lichun year to a date conversion.

The design follows the month rules described in the Purple Mountain
Observatory's [explanation, pp. 3–4](https://pmo.cas.cn/xwdt2019/kpdt2019/202203/P020240201504886119982.pdf)
of [GB/T 33661-2017](https://openstd.samr.gov.cn/bzgk/std/newGbInfo?hcno=E107EA4DE9725EDF819F33C60A44B296).
That explanation discusses a one-second accuracy requirement for date
assignment. We make no claim of complete standards compliance or certification.
This projection can differ from a historical published almanac, especially
where [Beijing mean time](https://ytliu0.github.io/ChineseCalendar/computation_simp.html)
was used.

## What fits in the table

The first public day, 1900-01-01, is day 1 of month 12 of lunar year 1899.
The last, 2052-12-31, is day 11 of month 11 of 2052. The latter month
actually has 30 days. The reverse constructor accepts only dates in this
closed Gregorian interval. Annual leap queries require full lunar years
1900–2051. Individual month queries cover every intersecting month, including
the leap eighth month in 2052.

The [generator](../tools/generate_lunisolar.py) computes 1,895 conjunctions.
The first (1899-12-03) anchors the month containing the 1899 winter solstice.
The final one (2053-01-20) closes the month containing the 2052 solstice.
The January 2053 principal term belongs to that last month as well. All
these events are inside DE421. No extrapolation of the kernel is needed.

Rust stores 1,893 month starts and an exclusive sentinel as unsigned
16-bit offsets from 1900-01-01. Each of 154 years has a first month index,
its number and the number repeated, if any. Total payload is 4,404 bytes.
Chronological indices make month lookup a binary search. Reverse conversion
uses indexed arithmetic. This keeps the rules and astronomical inputs
auditable offline without shipping an ephemeris, a floating-point solver,
or a second month arrangement implementation to WASM.

## Astronomy

For lunation k = 0 at the January 2000 new moon, seed TT Julian dates
with 2451550.09765 + 29.530588853 k (Meeus, *Astronomical Algorithms*,
ch. 49). Use the [same kernel and time data](ephemeris.md) as the terms.
Skyfield evaluates JPL vectors in TDB, observes the Sun and Moon from
Earth's center with light travel time, applies apparent-position corrections
including aberration and rotates both directions into the true ecliptic
and equinox of date. Take Moon minus Sun longitude in [−180°, 180°).
A zero crossing must be ascending. Both ends of the four-day bracket
must lie within 90° of conjunction. This excludes the wrap at opposition.
Iterate using mean angular speed to below 10⁻⁸ degree, then check the
signs 1 ms either side. Solver tolerances describe numerical convergence.

Keep unrounded roots in TT. Convert each event separately to reconstructed
UT1 using ΔT before 1972, or UTC from the leap history thereafter.
Use actual UTC calendar fields on a leap day. An event within an inserted
second would require explicit review. The [June 1992 pair](https://eclipse.gsfc.nasa.gov/phase/phases1901.html)
has two separate IDs, −94 and −93. Both precede the July 1 increase in
TAI−UTC. A month cannot serve as a conjunction key.

Add eight hours and take the date before rounding. The generator checks
that every one of the 3,672 stored integer solar-term seconds gives the
same date as its continuous crossing. The 1951 winter solstice is only
about 1.52 s after midnight. The 1979 Major Cold is about 5.58 s before
midnight. Minute displays can conceal the date assignment.

## Month assignment

1. Each month spans [conjunction date, next conjunction date). A principal
   term (solar longitude a multiple of 30°) on the first date belongs to
   the new month even if it preceded the conjunction that day.
2. Anchor every month containing the 270° winter solstice as ordinary
   month 11. Between consecutive anchors, including the first and excluding
   the second, count months. Only a 13-month span has a leap month.
   Repeat the preceding number at the first month without a principal term.
3. Increment the number at every ordinary month. Advance the lunar year
   when ordinary month 1 begins. The 1984 leap month 10 and the term-free
   ordinary month beginning 1985-02-20 illustrate why the span matters.

## Two solstice intervals around 2033

The table lists every conjunction from the first anchor through the third.
Times are +08 truncated to seconds for display. Principal terms are labeled
by longitude. Their dates determine ownership. See also [Liu's derivation](https://ytliu0.github.io/ChineseCalendar/examples.html)
and the [Explanatory Supplement, ch. 15](https://aa.usno.navy.mil/downloads/c15_usb_online.pdf#page=32).

| k | Conjunction | Lunar year/month | Principal terms (degrees, date and time) |
| ---: | --- | --- | --- |
| 407 | 2032-12-03 04:52:53 | 2032/11 | 270° 2032-12-21 15:55:56 |
| 408 | 2033-01-01 18:17:03 | 2032/12 | 300° 2033-01-20 02:32:47 |
| 409 | 2033-01-31 05:59:53 | 2033/1 | 330° 2033-02-18 16:33:49 |
| 410 | 2033-03-01 16:23:33 | 2033/2 | 0° 2033-03-20 15:22:43 |
| 411 | 2033-03-31 01:51:40 | 2033/3 | 30° 2033-04-20 02:13:07 |
| 412 | 2033-04-29 10:46:12 | 2033/4 | 60° 2033-05-21 01:10:58 |
| 413 | 2033-05-28 19:36:34 | 2033/5 | 90° 2033-06-21 09:01:08 |
| 414 | 2033-06-27 05:07:04 | 2033/6 | 120° 2033-07-22 19:52:49 |
| 415 | 2033-07-26 16:12:36 | 2033/7 | 150° 2033-08-23 03:01:51 |
| 416 | 2033-08-25 05:39:50 | 2033/8 | None |
| 417 | 2033-09-23 21:39:48 | 2033/9 | 180° 2033-09-23 00:51:40 |
| 418 | 2033-10-23 15:28:26 | 2033/10 | 210° 2033-10-23 10:27:37 |
| 419 | 2033-11-22 09:39:08 | 2033/11 | 240° 2033-11-22 08:16:10, 270° 2033-12-21 21:46:00 |
| 420 | 2033-12-22 02:46:30 | 2033/leap 11 | None |
| 421 | 2034-01-20 18:01:34 | 2033/12 | 300° 2034-01-20 08:27:18, 330° 2034-02-18 22:30:12 |
| 422 | 2034-02-19 07:10:17 | 2034/1 | None |
| 423 | 2034-03-20 18:14:36 | 2034/2 | 0° 2034-03-20 21:17:30 |
| 424 | 2034-04-19 03:25:55 | 2034/3 | 30° 2034-04-20 08:03:44 |
| 425 | 2034-05-18 11:12:36 | 2034/4 | 60° 2034-05-21 06:56:54 |
| 426 | 2034-06-16 18:25:58 | 2034/5 | 90° 2034-06-21 14:44:12 |
| 427 | 2034-07-16 02:15:17 | 2034/6 | 120° 2034-07-23 01:36:21 |
| 428 | 2034-08-14 11:53:05 | 2034/7 | 150° 2034-08-23 08:47:46 |
| 429 | 2034-09-13 00:13:50 | 2034/8 | 180° 2034-09-23 06:39:35 |
| 430 | 2034-10-12 15:32:41 | 2034/9 | 210° 2034-10-23 16:16:27 |
| 431 | 2034-11-11 09:16:16 | 2034/10 | 240° 2034-11-22 14:04:58 |
| 432 | 2034-12-11 04:14:26 | 2034/11 | 270° 2034-12-22 03:34:00 |

The first span [407, 419) has 12 months. Month 8 at k=416 remains ordinary.
The next [419, 432) has 13. Month 11 at k=419 holds Minor Snow and the
solstice. At k=420, 2033-12-22 starts the first empty month, leap 11.
Major Cold at 08:27 on January 20 precedes the 18:01:34 conjunction and
belongs to the same new month 12. Rain Water on February 18 belongs there
too. February 19 starts ordinary month 1 of 2034 despite containing no
principal term. The leap slot was already used.

## Rebuild offline

After installing [the pinned generator requirements](../tools/requirements.txt),
run the following from the repository root. The optional audit directory
contains `moons.jsonl` (1,895 conjunctions) and `months.jsonl` (1,894
months with their assigned principal terms). The first audit month ends
on the first supported date and is omitted from the Rust table.
Both TT and Greenwich clock seconds use the nominal
1970-01-01 epoch in their respective scales. The conjunction ID is stable
across changes of clock projection.

```sh
export OPENBLAS_NUM_THREADS=1
python tools/generate_terms.py
python tools/generate_lunisolar.py --audit target/calendar
python -m unittest discover -s tools
git diff --exit-code -- src/terms.rs src/lunisolar/data.rs
cargo test --locked --test lunisolar
```

The generated `src/lunisolar/data.rs` (LF) has SHA-256
`383d8b76bcd754b4be1858fc94ea7fbd4c7ffde54f85910c16bebb508dbd74a4`.

When revising input data, preserve the old audit. Compare by k, principal
term year and longitude, and every mapped date. Review any changes to
month starts, term ownership or leap placement before replacing the table.
