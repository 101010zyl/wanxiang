# Calculation rules · Draft

Start with the [architecture](../architecture.md) for the current single
crate. These five drafts distinguish proposed rules, compatibility
observations for one revision and open choices. An observed rejection
order or an internal padding range does not settle a design question.

| Rule | Scope and cases | Native test |
| --- | --- | --- |
| [WX-T](time.md) | [T](time.tsv) · input gates, EoT, clocks, offset and zone resolution | [Clock and zone tests](../../tests/spec/time.rs) · 22 fixed + 9 named |
| [WX-P](pillars.md) | [P](pillars.tsv) · Lichun, jie and Zi | [Boundary tests](../../tests/spec/pillars.rs) · 12 rows × 3 ticks |
| [WX-L](lunar.md) | [L](lunar.tsv) · calendar, partial years and errors | [Calendar tests](../../tests/spec/lunar.rs) · 53 rows + 1,024 edge calls |
| [WX-R](relations.md) | [R](relations.tsv) · hidden stems and growth | [Relation tests](../../tests/spec/relations.rs) · 12 lists + two 10 × 12 grids |
| [WX-A](astronomy.md) | [A](astronomy.tsv) · TT, clock labels and solar returns | [Astronomy tests](../../tests/spec/astronomy.rs) · 9 clock + 3 kernel |

From the repository root, run the [comparison](../../tests/spec.rs)
with the locked dependencies.

```sh
cargo test --locked --test spec
cargo test --locked --test spec --all-features
```

Of 150 rows, 119 run by default. The `iana` and `astro` features each
add nine rows. Three more require the [original DE440s file](../luminaries.md#state-sources).

```sh
DE440S=/path/to/de440s.bsp cargo test --locked --all-features --test spec -- --include-ignored
```

T28–33, P01–02 and L17–18 are rule-only. The tests also check the database
assumptions behind the resolver and every possible day value for the
two selected months outside coverage. See [all checks](../../AGENTS.md#match-ci).

## Evidence and format

For WX-T, WX-P, WX-L and WX-R the data revision is [d836798](https://github.com/101010zyl/wanxiang/tree/d836798420065f5cd1924be35286d6b90d8c35e4).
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
and month numbers. These fixtures define no public serialization format.

`api` denotes native public calls. `iana` and `astro` require the named
feature. `de440s` requires `astro` and the local kernel. `rule` denotes
paper examples or proposals only. Known answers in existing
documents, direct table transcriptions and arithmetic deductions are
identified separately. Deductions using a supplied event test ownership
only. The [first draft and expectations](https://github.com/101010zyl/wanxiang/commit/a4069553e64974f709ae716f012edc4954cbf19e)
precede source comparison. The original four TSV files retain
their values. WX-L records where the proposed diagnostics differ. For changes,
retain the original case and document the evidence for any revision.

## Limits

The existing [cycle APIs](../ganzhi.md) also cover checked pairs, offsets,
polarity, elements, ten gods, xun, void branches and Na Yin. This draft
uses some as inputs and does not specify their full behavior. It samples
the 24 terms, clock interpolation and bidirectional calendar without
revalidating every astronomical event, historical zone or calendar date.
For exhaustive calendar round trips and annual queries, including years
without a leap month, see the [existing tests](../../tests/lunisolar.rs).
For the earlier terms file **before** adjacent *jie* were added, use the
[original hashes](https://github.com/101010zyl/wanxiang/blob/d836798/docs/ephemeris.md#reproduce).
All 3,672 in-range seconds are unchanged.

The draft leaves parsing, presentation, seasonal weights, interpretation,
luck periods, other chart traditions and bindings outside its scope.
