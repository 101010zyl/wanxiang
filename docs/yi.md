# Six-line figures and calendar casts

The [Rust module](../src/yi.rs) takes six known line values or a
[lunar date](lunisolar.md), hour branch and leap-month convention.
Arrays run from the bottom line (1) to the top (6). The first three
form the lower trigram. `Hexagram::number` uses the received
[Zhouyi order][zhouyi] from 1 through 64. In the lookup grid the
lower trigram selects a row and the upper a column. Short names use
simplified characters, including 遁 for 遯.

## Enter six values

Read each value as two strokes according to [周易啟蒙翼傳, 下篇][lines].
Apply all changes simultaneously.

| Value | Original | Changed |
| --- | --- | --- |
| 6 老阴 | broken | solid |
| 7 少阳 | solid | solid |
| 8 少阴 | broken | broken |
| 9 老阳 | solid | broken |

The mutual figure takes lines 2–4 below and 3–5 above.
`MutualRule::InnerLines` uses the original throughout.
`MutualRule::ChangePure` uses the changed figure once for an original
乾 or 坤, following the alternative in [互卦起例][mei]. Returning the
combined figure and extending this alternative to multiple changes
are library conventions.

## Mei Hua Yi Shu

Use [年月日時起例][mei] with the selected lunar day and year. Count
the year and hour branches from 子 = 1 to 亥 = 12. Add year branch,
month and day for the upper sum. Add the hour branch to get the total.
On leap dates `LeapMonth::Repeat` keeps the month number and
`Following` counts the next month. These explicit choices keep the
day and year fixed. The passage does not decide between them.

| One-based number | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Trigram | 乾 | 兑 | 离 | 震 | 巽 | 坎 | 艮 | 坤 |
| Element | 金 | 金 | 火 | 木 | 木 | 水 | 土 | 土 |

Reduce the upper sum and total modulo eight for the upper and lower
trigrams respectively, using eight for zero. The total modulo six
gives the moving line. This implementation takes zero as line six.
Within the original figure the moving half is 用 and the stationary half
is 体, as in the [passage attributed to 季本][body]. Only the calendar
method assigns these roles.

For [觀梅占][mei], 辰 year, month 12, day 17, 申 hour, the sums are
5 + 12 + 17 = 34 and 34 + 9 = 43. The figure has 兑 above 离.
Line 1 moves, giving 革 → 咸. Its inner trigrams are 乾 above 巽.
These are the same results as entering 9, 8, 7, 7, 7, 8 in order.
The [tests](../tests/yi.rs) also exercise all 4,096 original and
changed pairs and a leap date with a total of 24.

[zhouyi]: https://zh.wikisource.org/wiki/Special:PermanentLink/7907208
[lines]: https://zh.wikisource.org/wiki/Special:PermanentLink/12817045
[mei]: https://zh.wikisource.org/wiki/Special:PermanentLink/13881655
[body]: https://zh.wikisource.org/wiki/Special:PermanentLink/2188971
