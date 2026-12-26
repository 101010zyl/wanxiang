# Stem and branch patterns across pillars

A match answers a membership question. Each method examines just the
supplied [stems or branches](ganzhi.md). No method changes a pillar,
decides whether an element transforms (合化), or scores a chart.

## Pairs

For each row, either order of a listed pair returns true. Every other
pair returns false. Rows are independent. For example 巳申 matches 六合
and 破, and 巳 also points to 申 under both 刑 rules below.

| Lookup | Members | Derivation with zero-based indices |
| --- | --- | --- |
| `Stem::combines_with` 五合 | 甲己 乙庚 丙辛 丁壬 戊癸 | Five apart |
| `Branch::combines_with` 六合 | 子丑 寅亥 卯戌 辰酉 巳申 午未 | Sum is 1 modulo 12 |
| `Branch::clashes_with` 六冲 | 子午 丑未 寅申 卯酉 辰戌 巳亥 | Six apart |
| `Branch::harms` 六害 | 子未 丑午 寅巳 卯辰 申亥 酉戌 | Clash with the other's 六合 partner, so sum is 7 modulo 12 |
| `Branch::breaks` 六破 | 子酉 寅亥 辰丑 午卯 申巳 戌未 | From an even index go back three, from an odd index go forward three, modulo 12 |

For the first four rows see [三命通會, vol. 2][san], 論十干合,
論支元六合, 論衝擊 and 論六害. The seventh position in an inclusive
count is six steps away. 六合 and 六害 are symmetric here even where
the source interprets one direction differently.

The last row uses [六壬大全, vol. 1][liu], 破. It lists six pairs and
includes their reverses. This is a specific choice from the Liuren
tradition. Calling `breaks` opts into this table. Other uses of 破, such
as disruption of a stem combination in 論衝擊, are outside this lookup.

## Directed 刑

Use `source.punishes(target, rule)`. Each arrow is one positive ordered
pair. No third pillar is needed to ask about an edge. A single edge does
not establish that a whole three-branch group occurs.

| `PunishmentRule` | 朋刑 | Mutual | Self |
| --- | --- | --- | --- |
| `ClosedCycles` | 寅 → 巳 → 申 → 寅 and 丑 → 戌 → 未 → 丑 | 子 ↔ 卯 | 辰 午 酉 亥 |
| `OpenChains` | 寅 → 巳 → 申 and 丑 → 戌 → 未 | 子 ↔ 卯 | 辰 午 酉 亥 |

- [三命通會, 論三刑][san] pairs the members of each 三合 with the
  corresponding entries of a directional group. Read down the two
  columns of the next table, pairing the first member with the first,
  and so on. This gives all 12 arrows of `ClosedCycles`.
- [六壬大全, 刑][liu] names four self cases, the mutual pair and two
  sets of three. Its discussion of 朋刑 specifies four arrows and
  rejects 申 → 寅 and 未 → 丑. `OpenChains` uses that classification,
  giving 10 arrows. We read 未 → 辰, 申 → 亥, 卯 → 午 and 子 → 酉 in
  the preceding construction as steps used to identify self cases.
  Counting those steps as additional arrows would give a different rule.

## Complete triples

Supply any permutation of a row's **three distinct** branches. A method
returns the element of its own column, or `None` for all other inputs.
Each column has 24 positive ordered triples out of 1,728.

| `Branch::three_harmony` 三合 | `Branch::seasonal_meeting` 三会 (方) |
| --- | --- |
| 申子辰 Water | 寅卯辰 Wood |
| 寅午戌 Fire | 巳午未 Fire |
| 巳酉丑 Metal | 申酉戌 Metal |
| 亥卯未 Wood | 亥子丑 Water |

The first column groups indices with equal remainder modulo four.
The second partitions the cycle into successive groups of three
starting at 寅, including the wrap through 子. Each element labels the
group by its middle member in the table, independent of argument order.

[三命通會, 論支元三合][san] requires a complete triple and separately
discusses a four-branch Earth group. [滴天髓闡微, 通神論, 十一、方局][di]
lists the directions and the four 三合 groups. Its commentary also
discusses some two-member combinations. Neither a partial match nor
an Earth group qualifies for these three-input queries. The linked
texts are transcriptions. We normalize 夘 to 卯 and use 巳 for the
branch occasionally transcribed as 已.

## Repeated pillars

Run `cargo run --locked --example interactions`. `FourPillars::ordered`
pairs each label with its `PillarPosition` in year, month, day, hour order.
`FourPillars::interactions(rule)` visits each pair of distinct positions
in that order, even when labels coincide. It reports stem and branch
combinations, clash, harm and break in that sequence. It then checks 刑
forward and backward, with the source first in each `Punishment` result. For equal branches, one matching pair of positions gives one
self case. Three copies of 辰 therefore give three self pairs.

Before advancing to the next pair, extend the current pair by each
later position and test 三合 then 三会. This visits each triple once. In 申 子 辰 辰, both
year–month–day and year–month–hour give Water. The two 辰 also form
a self pair. A triple containing both copies of 辰 cannot qualify.

[Exhaustive tests](../tests/interactions.rs) compare all ordered inputs
against the member lists. Source revisions for the linked transcriptions
are 2292392, 854569 and 2600158 respectively for 三命通會, 六壬大全 and
滴天髓闡微.

[san]: https://zh.wikisource.org/zh-hant/三命通會/卷二
[liu]: https://zh.wikisource.org/zh-hant/六壬大全/1
[di]: https://zh.wikisource.org/zh-hant/滴天髓闡微#十一、方局
