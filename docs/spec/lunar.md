# WX-L · Lunisolar dates and rejection (Draft)

## Proposed date rule

A Gregorian input is a date in **1900-01-01 through 2052-12-31**, inclusive.
Use fixed +08 midnight boundaries even for dates with a different historical
local clock. Callers starting with instants must first select the +08 date.
The calendar takes no birth offset, solar clock, day policy or Lichun year.

1. Use the [calendar events and time scales](../lunisolar.md#astronomy).
   Assign each unrounded conjunction and each principal term (solar longitude
   divisible by 30°) to its +08 date. For successive conjunction dates A and B,
   the month owns all dates in [A, B), even events earlier on A than the
   conjunction. Day = 1 + elapsed dates since A. Length = B − A (29 or 30).
2. Label the month containing each winter solstice (270°) ordinary 11.
   Count from this anchor up to but excluding the next. For 12 months,
   advance normally even past an empty month. For 13, repeat the previous
   number at the **first** month lacking a principal term. Advance ordinary
   numbers cyclically from 1 through 12. The year takes the Gregorian year
   in which ordinary 1 starts. See [PMO, pp. 3–4][pmo].
3. Reverse by selecting the requested year, number and kind, then adding
   day − 1 to A. Reject invalid days and results outside the Gregorian
   interval. Month lengths are available in full for any intersecting month.
   Annual leap queries return the repeated number or none for complete lunar
   years 1900–2051 only.

To decide a new case from the [published month data](../../src/lunisolar/data.rs),
read `STARTS` as day offsets from 1900-01-01. The final entry only closes
the last interval. In `YEARS[year − 1899]`, the triple gives the first
interval index, first ordinary number and repeated number (zero if absent).
Enumerate ordinary numbers from that first number, inserting the leap
occurrence immediately after its ordinary counterpart. Stop at the next
year or the sentinel. For example, the 12 intervals starting at index
1,659 belong to 2034 with no repeated month. This lookup uses the same
data as the crate.

[The known 2033 sequence](../lunisolar.md#two-solstice-intervals-around-2033)
uses conjunction IDs k, distinct from the array indices above.
The month at k = 416 is empty in a 12-month span. In the next span,
432 − 419 = 13. The month at k = 419 holds the solstice.
At 08:27 on 2034-01-20 Major Cold already belongs to 421 despite its 18:01 conjunction. Thus 420
is empty and repeats 11, and the later empty 422 starts ordinary 1. Assigning
by instant would give 420 a term and move the leap slot. L18 isolates this
distinction without relying on an ephemeris.

## Proposed diagnostic order (open)

Reject on the first failed check. These categories describe an option for
callers that need consistent diagnostics. They do not specify Rust variants.

1. Require an available year (`range`). For individual lunar months or
   dates this allows 1899–2052. Use the narrower limits above for Gregorian
   dates and annual queries.
2. Require a number in 1–12 (`month`).
3. Require coverage of that **number** before testing the kind (`range`).
   In 1899 only 12 is covered. In 2052 only 1–11 are covered, including
   leap 8. This avoids inferring anything about an absent month's leap status.
4. Require that the kind exists for the covered number (`leap`).
   Stop here for month lengths.
5. Require day 1 through the actual length (`day`), then check the resulting
   Gregorian date (`range`). For example, 2052 ordinary 11 day 12 is a
   valid day beyond coverage, day 31 exceeds the month itself.

Keeping the current order preserves callers' error matches. Giving malformed
fields priority instead could diagnose day 0 even when the month is absent.
Changing precedence can alter error handling without changing any valid date.

## Compatibility observations

At [the baseline](../../src/lunisolar/mod.rs), `range` maps to
`CalendarError::OutOfRange`, except that `leap_month` on 1899 or 2052
reports `IncompleteYear`. Preserve this distinction in either option.
For `month`, `leap` and `day`, the variants are `InvalidMonth`,
`NoLeapMonth` and `InvalidDay`, respectively.

For month and date queries the actual order is year, number, **lower**
coverage limit, leap occurrence, **upper** coverage limit, actual day,
then Gregorian cutoff. Thus 1899/11 fails on coverage for both kinds.
2052/12 fails on coverage for ordinary but on leap occurrence for leap,
even for day 0. Month length stops before the day checks.

Moving upper coverage before kind would change exactly
`days_in_month(2052, 12, Leap)` and `LunarDate::new(2052, 12, Leap, d)`
for **all 256** possible `u8` days, from `NoLeapMonth` to `OutOfRange`
(L33, L37, L43, L47, L55). Only this number lies beyond the upper limit
in an available year. The ordinary kind passes the kind check, and
unavailable years and malformed numbers already fail earlier. All 257
calls would still reject. The vectors retain the proposal, and the
[comparison](../../tests/spec/lunar.rs) checks current codes separately.

## Reading [the vectors](lunar.tsv)

`pair` compares Gregorian → lunar and lunar → Gregorian independently.
Lunar fields are year/number/kind/day (`O` ordinary, `L` leap). `length`
omits the day, `annual` takes a lunar year, `gregorian` and `new` test one
direction. `reject/X` predicts rejection and, **separately**, the proposed
category X. `owner` compares the principal term then conjunction on the given
+08 date by hand. `new-month` includes the entire date. No runtime event
injection is assumed.

- L01–L06 are known examples from the [calendar notes](../lunisolar.md)
  or [README](../../README.md#calendar-conversion).
- `derived` uses arithmetic on those same published dates and limits.
  For example, 2034-01-19 is 28 days after 2033-12-22. L17 uses the known
  events, L18 a synthetic date. Neither is an independent astronomical check.
- `nasa` uses separate published new moon times rounded to minutes.
  [January 1900][n1900] 1 at 13:52 and 31 at 01:23 UT stay on those dates
  at +08. With the known starting label, this gives 30 days,
  then ordinary 1. The next conjunction on March 1 at 11:25 UT leaves
  the February principal term inside the month starting January 31,
  excluding leap 12. In [2052][n2052], Sep 22 at 23:32 and Oct 22 at
  15:03 UT give Sep 23 and Oct 22. The repeated 8 label also agrees with
  the [HKO calendar][hko].
  Subtraction gives 29 days. These checks concern dates only.
  On comparison, L19 also appears in the [existing tests](../../tests/lunisolar.rs)
  using the same NASA source. L20–25 and L27–28 likewise overlap existing
  rejection cases. These coincidences add no independent evidence.
- L20–L29 isolate single failures. L30–L37 probe unavailable numbers for
  both kinds with a nominal day 1 or no day. L38–L39 isolate nonexistent
  leap months on covered numbers. L40–L53 combine faults, including
  the same four combinations with day 0 or 31. L54 counts 18 days from
  the leap start. L55 tests a leap request beyond coverage with day 30.

[pmo]: https://pmo.cas.cn/xwdt2019/kpdt2019/202203/P020240201504886119982.pdf
[n1900]: https://eclipse.gsfc.nasa.gov/phase/phases1801.html
[n2052]: https://eclipse.gsfc.nasa.gov/phase/phases2001.html
[hko]: https://www.hko.gov.hk/en/gts/time/calendar/pdf/files/2052e.pdf
