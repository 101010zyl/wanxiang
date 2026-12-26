# Zi Wei Dou Shu · natal placements

The [chart](../src/ziwei.rs) is a map from named palaces to stem–branch
pairs and from named stars to branches. These stars occupy positions on
a traditional twelve-place ring. The calculation does not use celestial
coordinates. Several stars can share a position. Body (身宫) overlaps a
natal palace, so there are twelve positions in all.

## Choose the inputs first

Provide a valid [lunar date](lunisolar.md), an hour branch and a choice
for leap months. The date already represents the chosen day. For example,
an hour of Zi alone cannot distinguish 23:30 from 00:30. A caller using
a different rollover must select the date and hour under that rule before
building a chart. The [example](../examples/ziwei.rs) takes a fixed +08
calendar date and a separately chosen hour.

Use the **lunar year** for the year stem. In particular the first day of
the 1984 lunar year falls on February 2, before Lichun. Its palace stems
already follow the Jia-year rule. The [Four Pillars](calculation.md)
year still uses the previous solar year.

For a leap date, `LeapMonth::Following` advances the counted month once as
in the opening example of [volume 2][book]. `LeapMonth::Repeat` leaves the
month number unchanged. Both preserve the input day and lunar year.
The policy applies to both palaces and month-based stars. The module
does not split a leap month at day 15.

## Place the twelve palaces

1. Number the branches Zi = 0 through Hai = 11. From Yin (2), advance
   one step per month after the first, including a leap advance if chosen.
   From that position count the hour index backward for Life and forward
   for Body. An hour of Zi moves neither.
2. From Life go backward through Siblings, Spouse, Children, Wealth,
   Health, Travel, Friends, Career, Property, Fortune and Parents.
3. Label the **branches** with stems, beginning at Yin. For year stems
   Jia/Ji, Yi/Geng, Bing/Xin, Ding/Ren and Wu/Gui begin with Bing, Wu,
   Geng, Ren and Jia respectively. Advance one pair per step through
   Mao, Chen and onward to Chou. Restart at the same Yin. Going backward
   one palace from Bing-Yin therefore gives Ding-Chou, not Yi-Chou.
4. Read the [Na Yin element](ganzhi.md) of Life to find the bureau.

| Element | Number n | First-day Zi Wei |
| --- | ---: | --- |
| Water | 2 | Chou |
| Wood | 3 | Chen |
| Metal | 4 | Hai |
| Earth | 5 | Wu |
| Fire | 6 | You |

## Day and star offsets

For lunar day d, take q = ceil(d / n), r = q × n − d. Advance q − 1
branches from Yin, then advance r more if r is even or retreat r if
odd. This places Zi Wei. Equivalently, the first n days use the final
n entries of **You, Wu, Hai, Chen, Chou, Yin**. Each group of n days
repeats one branch later. The [tests](../tests/ziwei.rs) use this second
derivation for all 150 bureau/day cells.

Reflect Zi Wei across the Yin–Shen axis for Tian Fu. Their branch indices
sum to 4 modulo 12. They coincide at Yin or Shen. Count the following
offsets on the branch ring. A positive sign follows Zi, Chou, Yin, Mao.

| Origin | Stars in order | Signed offsets |
| --- | --- | --- |
| Zi Wei | 紫微 天机 太阳 武曲 天同 廉贞 | 0, −1, −3, −4, −5, −8 |
| Tian Fu | 天府 太阴 贪狼 巨门 天相 天梁 七杀 破军 | 0, +1, +2, +3, +4, +5, +6, +10 |

Wen Chang goes backward from Xu by the hour index. Wen Qu goes forward
from Chen by that index. Zuo Fu goes forward from Chen and You Bi goes
backward from Xu by the counted month minus one.

## Four birth-year transformations

Choose one `TransformationTable` for the whole reading. Call
`chart.transformations(table)` to obtain named stars for Lu (禄),
Quan (权), Ke (科) and Ji (忌). Use `chart.position(star)` to locate
any of them. The lookup uses `chart.lunar_year().stem()`; the same
row can be read directly with `table.for_stem(stem)`. The chart stores
the full lunar cycle pair. Charts five years apart can have identical
palace labels but differ in that pair and their transformations.

The three texts agree on 37 of 40 cells. The following three Ke
entries distinguish the readings. The names refer to particular
sources and do not imply agreement across editions or traditions.

| Table | 戊 Wu | 庚 Geng | 壬 Ren | Source |
| --- | --- | --- | --- | --- |
| `QuanShu` | 右弼 | 太阴 | 天府 | [紫微斗數全書, volume 2][book], 安祿權科忌四星變化訣 |
| `DouShuJuan` | 太阳 | 天府 | 天府 | 葉漢良, [斗數卷五 星象本紀][ye], part 9, ten stem headings |
| `YunZhongQing` | 右弼 | 太阴 | 左辅 | 云中清, [斗数中的四化][yun], 2023-12-14 |

Read 日 and 月 in the verse as Tai Yang and Tai Yin. The [tests](../tests/ziwei.rs)
list all four columns in stem order. For example, Jia selects Lian Zhen,
Po Jun, Wu Qu and Tai Yang in all three readings. On day 1 of leap month
4 of 2012 (Ren-Chen), Zi hour, repeating the month puts Tian Fu and
Zuo Fu together at Wei. Counting the following month puts them at Mao
and Shen respectively. The selected Ke star remains the same under the
two leap policies for a given reading.

[ye]: https://www.wanlibk.com/readers/preread/9789621466778.pdf#page=3
[yun]: https://www.ziweicn.com/yiyuxinshu/baijiazatan/4060.html

## Worked checks and sources

- First month, day 1, Zi hour in a Jia year gives Life and Body at
  Bing-Yin. Its furnace-fire Na Yin selects 6. For d = 1, q = 1 and
  r = 5. Retreat five from Yin to You for Zi Wei. Tian Fu is at Wei.
  This reproduces the opening example of [volume 2][book].
- December 22, 2033 is leap month 11, day 1 in the +08 calendar.
  At Zi hour, repeating 11 places Life at Zi. Counting 12 places
  Life at Chou. Neither policy changes the underlying calendar date.

The rules follow the passages on Life and Body, the twelve palaces,
the year stem at Yin, the two star groups and the paired stars in
[紫微斗數全書, volume 2][book]. For the placement tables compare
[安星訣與排盤方法詳解（二）, sections 4, 6 and 7][table]. The Wikisource
transcription of the Wood diagram omits day 5 and duplicates day 9.
The Metal diagram omits day 30. The grouping rule gives Wood 5 at
Yin, Wood 9 at Chen and Metal 30 at Hai, agreeing with the second
table. These observations concern the transcription. They do not date
the discrepancies to a particular printed edition.

[book]: https://zh.wikisource.org/wiki/Special:PermanentLink/1963110
[table]: https://www.ziweicn.com/ziweirumen/ziweijichu/3083.html
