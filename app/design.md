# One birth record, four ways to read it

**Proposal for a Chinese-language site.** The [offline viewer](README.md)
today has three independent forms, each with its own example. It already
renders the charts and compares two zodiacs. The shared record, summaries
and reading flow below are proposed changes. Keep the single-file build
available.

## From birth details to a reading

1. **出生资料** offers 看上海示例 and 填写我的资料. Start the personal form
   blank. Ask for the local Gregorian date (1900–2052), time accuracy,
   birthplace time zone and optional coordinates. Accept longitude east
   and latitude north in degrees, both or neither. Explain the choice
   beside the fields. “填写经纬度可以看上升星座和宫位。” No name or account.
2. **总览** shows the active record, time accuracy, resolved offset when
   known, 修改资料 and four short readings. Each says what can be calculated
   and offers 查看命盘 or the next useful action, such as 补充出生地点.
   Keep 示例 visible throughout the example, including in print.
3. **命盘** opens one diagram and its table. Selecting a term, palace or
   body opens 依据 next to the selected value. Explain the term in one
   sentence, then show the source values and rule. Keep 换一种排法 here.
   Preserve the selection when switching views. 返回总览 restores focus.

Changing the record clears all results, disables export and cancels
pending work immediately. Never fill missing fields with example data. For a rule
change, refresh only affected results and name the differences in text.
Keep the other readings visible if one calculation fails.

## A reproducible first reading

Use the synthetic Shanghai example from the [natal charts](README.md#natal-charts).
Pass `birth = {local: "2000-01-01T20:00:00", zone: {iana: "Asia/Shanghai"}}`,
longitude 121.5° and latitude 31.2° to the [bindings](../bindings/README.md#json-calls).
Use automatic time corrections. `to_tt` gives offset +08:00, Unix second
946728000 and 64.184 seconds of terrestrial time (TT) from J2000.
The full example uses DE440s.

| Reading | First line | What 依据 reveals |
| --- | --- | --- |
| 八字 | 日主是戊土，生于子月。 | 己卯、丙子、戊午、壬戌。日柱上面的字是戊，五行属土。月柱下面的字是子。 |
| 紫微斗数 | 命宫在寅，身宫与财帛宫同在戌。 | 农历己卯年十一月廿五，戌时。命宫丙寅，身宫和财帛宫都是甲戌。火六局。 |
| 西洋占星 | 上升狮子座，月亮在天蝎座第 4 宫。 | 整宫制从狮子座数第一宫。改用等宫制，月亮到第 3 宫，仍在天蝎座。 |
| 印度占星 | 上升巨蟹座，月亮在天秤座，位于 Swati 第 4 足。 | 月亮在本命盘（D1）第 4 宫，在九分盘（D9）双鱼座第 2 宫。每张盘从自己的上升星座数第一宫。 |

Link both Moon rows to **为什么月亮的星座不同？** Reuse the
[two scales](app.js) with a single marker and this text alternative.

> 两张盘看的是同一时刻的月亮，量角度的起点不同。西洋盘从春分点量起，
> 月亮约在 223.324°，属于天蝎座。印度盘减去当时的 Lahiri 岁差值约
> 23.853°，得到约 199.471°，属于天秤座。

These illustrative numbers are rounded. The viewer truncates positions
to 0.001°. Classify using the original values. Compare the Moon
(`naif: 301`) in the same model, with the top-level `lahiri_deg` as the
offset and the body's `lahiri_deg` as the result.

## What the calculation uses

For **准确时间**, collect local time to seconds and an IANA zone or known
signed offset. Use `to_tt` to check the input. On a skipped hour ask for a
corrected time. On a repeated hour request the actual offset. Reject
`-00:00`. Keep the original civil input for both natal requests and BaZi.
The device zone plays no part.

| Panel | Calls and proposed defaults |
| --- | --- |
| 八字 | `chart` with `clock: "civil"`, `boundary: "midnight"` and `details: {earth_growth: "fire", punishment: "closed_cycles"}`. Offer mean or apparent solar time with longitude. Only day and hour use the corrected clock. Year and month use the original instant against `terms`. |
| 紫微斗数 | Confirm the fixed +08 date and hour branch below. Pass the result of `to_lunar` as `ziwei.date`, with `hour: 10` for 戌, `leap_month: "repeat"`, `transformations: "quan_shu"` and `auxiliary: {horse: "birth_year"}`. |
| 西洋占星 | `western_natal` with `house_system: "whole_sign"` and `aspect_orb_deg: 6`. If Placidus fails, offer explicit alternatives. |
| 印度占星 | `indian_natal` with `node_model: "mean"` and `graha_drishti: true`. Start with the southern layout. Switching layout preserves D1 and D9 placements. |

Skip periods and age labels initially. Ask for 男命 or 女命 only for
automatic BaZi direction or Zi Wei age labels. Keep manual BaZi direction
available. Zi Wei ages are nominal.

**紫微用哪一天？** Project the resolved Unix second onto fixed +08 using
UTC calendar fields after adding 28,800 seconds. Show both dates, for
example 纽约 2000-01-01 11:30 −05:00 → 东八区 2000-01-02 00:30 子时.
子 spans 23:00–00:59. Default to midnight rollover. Choosing 子初换日
advances only the 23:00 hour's date before conversion. Confirm the date,
branch and rollover independently of BaZi. If the date falls outside the
[calendar range](../docs/lunisolar.md), pause only this panel.

## When information is missing

- **时间不详** gives no assumed instant. Offer date conversion for a
  confirmed +08 calendar day. Leave hour pillars, palaces, angles and
  all unverified placements blank. Explain how to enter a time range.
- **大致时间** takes two local endpoints. Resolve each separately. Show
  changes across the interval and allow a selected time as a labeled
  hypothetical chart. Never infer stability from matching endpoints.
  For Shanghai 19:30–20:30 on the example date, the D9 ascendant changes
  signs four times. The D1 ascendant moves from Cancer to Leo around
  20:23. Show both possibilities.
- **查找分界** uses [`birth_changes`](../docs/events.md#birth-time-windows)
  with `include_placements: true`, a site within ±66° latitude and DE440s.
  Mark grazing results uncertain. Scan tropical signs and houses of ten
  bodies, Lahiri quarters of seven classical bodies and the ascendant's
  tropical sign and Lahiri quarter. Nodes, aspects, solar terms, day
  rollovers and hour branches need separate checks. Keep
  unscanned fields marked 未核对. Limit each search to 86,400 TT seconds.
  Ask for a narrower window until adjacent half-open searches can be
  merged. In Chicago, 2024-11-03 lasts 90,000 TT seconds.
- **日月简表** uses `luminaries` (EPV00 / Moon98) and, with a site,
  `estimated_axes`. Retain boundary warnings and early-1900 coverage
  errors. Full Western and Indian charts require both coordinates and a verified
  [local DE440s file](README.md#ephemeris-and-motion). On failure offer
  重新选择文件 or 使用内置简表. Label the model. Keep BaZi and Zi Wei
  available. Shorten preview copy to match the data, for example
  “月亮在天蝎座。查看落宫需要出生地和星历文件。”

## Before opening the site to readers

- Keep birth data and file bytes in memory only. Inspect network requests,
  URLs and browser storage for personal data. Warn before print or JSON
  export, and replay a natal export against its original module and file.
- Reuse the viewer's ink, paper and green controls. At 320 and 390 px
  stack summaries above the open chart. Provide keyboard buttons and
  text rows for every selectable mark, visible focus and announced
  errors. Check desktop, zoom, screen reader order and print.
- Verify WASM, module workers, asset loading, local file selection,
  cancellation and downloads on the actual host. Test a clock gap and
  fold, +08 rollover, Lichun, a leap month, polar failures, a damaged
  file and switching records mid-search.
- Invite five first-time readers to find the day stem, Life palace and
  both Moon signs and explain the difference unaided. Aim for four
  successes. This is a proposed test.

Later, add local place lookup and easier ephemeris access. For deeper
reading, trace a selected body's divisions or a [house strength](../docs/bhava.md)
back to its components. In the example, `bhava_bala` house 1 uses the
Moon's 562.673 plus 30 directional and 41.034 aspect strength, about
633.707 virupas. Label the Sripati method separately from D1 whole signs.
Keep calculation and traditional interpretation separate. These numbers
do not predict personal outcomes.
