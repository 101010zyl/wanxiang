# WX-R · Hidden stems and growth stages (Draft)

**Proposed rule.** Use the [cycle indices](../ganzhi.md#cycles-and-polarity)
in order from zero. Stems are 甲乙丙丁戊己庚辛壬癸 and branches are
子丑寅卯辰巳午未申酉戌亥. These two lookups are total on
their typed inputs. They require no birth, date, zone or astronomical data.
A raw index outside 0–9 for a stem or 0–11 for a branch is outside this
rule. Do not wrap it. A growth query accepts *any* stem and branch,
including opposite parities. Only constructing a cycle pair needs matching
parity.

## Fixed slots

For one branch, take its row in the [hidden stems table](../ganzhi.md#hidden-stems).
Return its first stem and each populated subsequent slot in order, with
empty slots absent. Compare the set for membership and the sequence for
rank. Also check each accessor against its own slot.

- **辰 (4)** gives 戊, 乙, 癸. The second stem 乙 can represent the preceding
  season's lingering influence (餘氣). Sorting it into the third slot on
  that basis changes the result.
- **巳 (5)** gives 丙, 庚, 戊. Interchanging the last two as in the
  [alternate teaching table](https://academy.gengxutang.cn/learn-bazi-2-3)
  preserves membership but changes both lookups and the order of any
  derived relations.

**Compatibility.** The names `middle()` and `residual()` mean positions
two and three. They imply no weights, dates of command, or choice of
display terminology. The scan of 評註淵海子平, pp. 54–55, cited with the
table supports membership. Its verse lists 庚 first for 巳. The fixed
order is a modern convention. In [三命通會, vol. 2, 論人元司事](https://zh.wikisource.org/zh-hant/三命通會/卷二#論人元司事),
even 子 has two seasonal rulers (壬 and 癸), while its fixed list has
only 癸. A seasonal schedule cannot be inferred from those slots.

## Twelve stages

Supply a reference stem, a branch and an explicit Earth convention. Use
the [stage order and sources](../ganzhi.md#twelve-growth-stages), with
长生 at 0, 死 at 7 and 养 at 11. For the yang stems 甲, 丙, 庚, 壬 the
starting branches are 11, 2, 5, 8. Set 戊's start to 2 for `FollowsFire`
or 8 for `FollowsWater`. Each adjacent yin stem starts seven branches
after its yang partner, modulo 12. Thus 己 begins at 9 or 3 respectively.
For branch index b and start a, return the Euclidean remainder modulo 12
of **b − a** for even stems, **a − b** for odd stems.

For example, 己 at 寅 (b = 2) gives 7 under Fire and 1 under Water.
Following the forward direction for both would give 5 and 11. Switching
conventions moves each Earth start by six modulo 12. In either direction
that changes all 24 Earth results by six and leaves the other 96 unchanged.
It has no effect on fixed slots or pillars.

**Evidence limits.** 子平真詮, pp. 16–17, supports the opposite directions.
三命通會, vol. 2, p. 86, argues for the Fire starts and discusses the
two Water starts as a disputed alternative. Its editions and transcriptions
count as one work. An element-level start at 申 alone says nothing about
己. The Water checks establish internal consistency with this explicit
two-stem choice. No independent software confirmation is claimed.

**Open choice.** Keep positional order fixed or support another explicit
ordering later. Reordering the existing slots would silently change
positional consumers. Presentation labels can change independently.

## Reading [the vectors](relations.tsv)

- `slots` takes one branch index. The comma-separated stem indices are
  same-source transcriptions (`table`) of the published rows. Compare
  both accessors and iteration, including absent trailing slots.
- `fire` and `water` take one stem index each. Each row lists the exact
  stage indices at branches 0 through 11. To reproduce `walk`, place
  stages 0 through 11 in successive branch slots from the start, increasing
  for yang and decreasing for yin with wraparound. Starts are known from
  the published table, including the README example 戊 at 寅 under Fire.
  The remaining cells are derived by this walk.
