# Calculation rules · Draft

Start with the [architecture](../architecture.md) for the current single
crate. These four drafts distinguish proposed rules, compatibility
observations for one revision and open choices. An observed rejection
order or an internal padding range does not settle a design question.

| Rule | Scope and cases | Comparison |
| --- | --- | --- |
| [WX-T](time.md) | [T](time.tsv) · input gates, EoT, clocks, offset and zone resolution | Equalities, exact labels, chart indices and errors |
| [WX-P](pillars.md) | [P](pillars.tsv) · Lichun, jie and Zi | Three ticks per boundary, exact cycle indices |
| [WX-L](lunar.md) | [L](lunar.tsv) · calendar, partial years and errors | Dates in both directions, month lengths, annual queries and rejection |
| [WX-R](relations.md) | [R](relations.tsv) · hidden stems and growth | All 12 lists and both 10 × 12 grids |

## Evidence and format

The data revision is [d836798](https://github.com/101010zyl/wanxiang/tree/d836798420065f5cd1924be35286d6b90d8c35e4).
`terms`, `eot` and `calendar` refer to the respective generated files
with LF hashes in the [ephemeris](../ephemeris.md#reproduce),
[solar](../solar-time.md#reproduction-and-resolution) and
[calendar](../lunisolar.md#rebuild-offline) notes. `tz` uses the locked
2026f build. `cycles` refers to [cycle rules](../ganzhi.md) and
[arithmetic](../calculation.md). A plus joins dependencies. A data key
names the inputs needed to predict the checked fields.

Read each UTF-8 TSV by splitting lines on tabs, with one header and no
quoting. The rule page defines input, policy, expected fields and source
tags. IDs identify cases. Numeric indices start at zero except for dates
and month numbers. These are test fixtures, not a serialization contract.

`api` denotes native public calls. `iana` requires that feature. `rule`
denotes paper examples or proposals only. Known answers in existing
documents, direct table transcriptions and arithmetic deductions are
identified separately. Deductions using a supplied event test ownership,
not the astronomical calculation of the event.

## Limits

The existing [cycle APIs](../ganzhi.md) also cover checked pairs, offsets,
polarity, elements, ten gods, xun, void branches and Na Yin. This draft
uses some as inputs and does not specify their full behavior. It samples
the 24 terms, clock interpolation and bidirectional calendar without
revalidating every astronomical event, historical zone or calendar date.
It does not define parsing, presentation, seasonal weights, interpretation,
luck periods, other chart traditions or bindings.
