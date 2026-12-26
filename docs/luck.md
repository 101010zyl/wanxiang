# Start ages and ten-year periods

## Inputs and conventions

Use a resolved civil birth with its original known offset. Compute the
[year and month](calculation.md) at the birth instant. The day boundary
and the clock used for day and hour do not enter this calculation.

- For the year-stem convention, use forward order for a Yang year with
  the traditional male category or a Yin year with the female category.
  Reverse the other two cases. Callers may supply the direction directly.
  We do not infer a person's category.
- Take the two *jie* enclosing the birth, skipping the intervening
  *zhongqi*. The month includes its opening instant. In reverse use that
  opening, including equality. Forward uses the strictly later opening.
  Thus, exactly at a *jie*, reverse has zero delay and forward takes the
  whole new month. These are choices at the resolution of the stored
  [term table](ephemeris.md), not a claim about subsecond accuracy.
- Count the nonnegative gap on the nominal Unix timeline. Scale three
  days to one year of age, twelve months of thirty days. Thus one hour
  gives five days and one two-hour period gives ten. Multiply the full
  duration by 120 before splitting off months, days and the time of day.
  Keep fractional seconds. No rounding to minutes or double hours.
- The first period is the next or previous sexagenary pair from the
  birth month. Period index n starts at zero and moves n + 1 pairs.
  Each following period adds ten years. A period lasts from its start
  inclusive to the next start exclusive. Before index zero no period
  applies. Use `year_month` on the actual query instant for 流年 and 流月.
  Neither changes at a birthday or a change of decade.

See [三命通會, vol. 2, 論大運][san] for the duration ratio and
[淵海子平, 論起大運法][yuan] for the direction, monthly anchor and first
step. The texts give examples in whole days and double hours. Exact
ticks, ties and the Gregorian projection below are software conventions.

## Projecting a start onto a clock

Take the original birth label with its fixed offset. Add the whole
months of age plus 120 × n calendar months in **one** operation,
clamping a missing day to the month end. Then add the remaining days
and time as a duration. Always project from birth. Chaining additions
from an earlier clamped date could lose the original day. The supplied
offset stays fixed, even if a named zone would later change offset.
Present the returned instant in another zone separately. An alternative
offset for the same instant preserves the term gap but can change the
projected instant near month ends.

For example, from February 29, 2024 at 14:35:17 +08:00, the next
jie is March 5 at 10:22:46 +08:00. The gap is 4 days, 19:47:29.
Scaling gives 19 months, 8 days and 22:58:00. Adding 19 months at
once preserves the 29th in September 2025. The first forward period
starts October 8 at 13:33:17 +08:00. Adding one year first would
clamp February 29 to February 28 and give October 7 instead.

These calculations can project periods beyond 2052. They only use the
birth month's boundaries. A request for solar year and month still
needs its own timestamp in range. The periods describe a naming
convention without any predictive interpretation.

## Check by hand

The stored Lichun in 2024 is 08:27:08 UTC on February 4. From January 30
02:27:08 the forward gap is five days and six hours. Sixty-three double
hours give 630 nominal days, or 21 months. The first projected start is
October 30, 2025 at 02:27:08 UTC. The 癸卯 year is still in 乙丑 month.
The following pair is 丙寅. On February 9 at 14:27:08 UTC the reverse gap is
the same, but the birth month is 丙寅 and the first pair is 乙丑.

[san]: https://zh.wikisource.org/zh-hant/三命通會/卷二#論大運
[yuan]: https://zh.wikisource.org/zh-hant/淵海子平#論起大運法
