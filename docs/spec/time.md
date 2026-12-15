# WX-T · Which input and which clock? (Draft)

## Domains and dependencies

Let L = 1900-01-01 00:00 and U = 2053-01-01 00:00 on a nominal
86,400-second Gregorian day. Write C for the supplied local label, o for
the **known** offset in whole seconds east, and G = C − o for the instant
on the Greenwich timeline. [Fixed offsets][offset] span −86,399 through
+86,399 s. An unknown offset (including the textual sentinel `-00:00`)
must be resolved before construction. A numeric zero means Greenwich.

The following separates the observed compatibility gates from the
proposed **value** rules. Each input gate applies on its own. Reject leap
seconds, including an extended fractional second in a time library.

| Operation | Compatibility gate | Value for an accepted input |
| --- | --- | --- |
| `equation_of_time` | L ≤ C < U | E(G), apparent minus mean, independent of o at fixed G |
| `clock_time` | L ≤ C < U for every clock | Civil = C, mean = G + 240λ s, apparent = mean + E(G) |
| Both pillar calls | L ≤ C < U | [WX-P](pillars.md) at G for year/month and on the selected label for day/hour. The short call selects Civil. |
| `resolve_local` | Local label in [L, U), named zone, feature enabled | Resolve first. One match returns C with that offset, zero is a gap, multiple are a fold. Reject both exceptional cases. |

Check longitude λ separately in [−180°, +180°] east, including both
endpoints. Reject nonfinite or out-of-range input with `InvalidLongitude`.
The degree constructor rounds its scaled value to whole microdegrees,
ties away from zero. One microdegree contributes 240,000 ns. Do not round
offsets to minutes or remove DST twice. Solar results are **labels**.
They can reach 1899 and 2053, even Dec 30 and Jan 2 (T09 and T11).
There is no second year gate on a label. Conversely a supported Greenwich
year cannot rescue an unsupported C (T34–35). T04 and T05 denote the
same instant, so a civil-year gate can also split two representations.
Rejection here records compatibility, without requiring it of future
standalone EoT calculations.

Use [the documented scales](../ephemeris.md#time-scales-and-accuracy).
Before 1972 treat Greenwich as reconstructed UT1, even during early UTC.
This does not recover old clock-rate adjustments. Later use UTC as the
UT1 proxy, omit DUT1 and retain the table's future projection.
E is tabulated every eight days in units of 1/32 s. Interpolate the
degree-at-most-five polynomial through the six neighboring samples and
round the correction to ns as in [solar time](../solar-time.md). This
numerical precision says nothing about physical accuracy. Mean and civil
labels require no E samples.

**Observed validation.** In the [fixed path](../../src/solar.rs) a leap
second (`LeapSecond`) takes precedence over an unsupported year
(`OutOfRange`). The [resolver](../../src/zone.rs) checks the year first.
A zone name that cannot be parsed gives `UnknownZone` before resolution.
This ordering for combined faults is a compatibility observation.

## Named zones

These cases use tzdb **2026f** (`tzdb` 0.7.4, `tzdb_data` 0.2.7,
`tz-rs` 0.7.3). Record the resolved seconds and database version when
replaying a result. In [North America][america] the US rules at 02:00
skip an hour on the second Sunday in March and repeat one on the first
Sunday in November. New York in 2025 therefore jumps from −05 to −04
on March 9 and back on November 2. T20–21 specify each occurrence
directly. [Paris][europe] in 1905 uses 9 min 21 s = 561 s.

A unique lookup is no proof of historical local practice. The
[IANA scope][scope] groups clocks by agreement since 1970. In the locked
build, [Chongqing and Harbin][links] share Shanghai's rules, including
+08:05:43 in 1900. See [the omitted regional histories][asia].
Packaging matters too. The same link file maps Amsterdam to Brussels,
but this build distinguishes them (+1,172 s vs 0 in 1900), consistent
with [backzone][backzone]. Prefer a documented fixed offset where known.

### Can a lookup failure be mistaken for a year error?

`find_n` errors map to `OutOfRange`. A skipped transition is a returned
record without a unique instant (`NonexistentTime`), and more than one
record gives `AmbiguousTime`. The count includes records beyond the
two-slot buffer. Neither ordinary gaps nor folds take the error mapping.

For the locked versions, no path to that mapping was found after the
public guards. To check this, inspect `find_date_time` in tz-rs 0.7.3
(`src/datetime/find.rs`) and the conversions in `src/timezone/mod.rs`.

- The input is already a valid Gregorian label with ordinary fields.
  The years satisfy even the alternate-rule guard (two years of headroom
  inside signed 32-bit years).
- [The zone audit](../../tests/spec/time.rs) checks every embedded name.
  All 598 have a tail rule, no leap records and no minimum-i64 transition.
  Thus leap conversion is identity with the inverse sentinel excluded.
  All ordinary and tail offsets fit the fixed-offset type.
- Candidate times are within a day of the input. A skipped transition
  must lie between two such candidates, so projecting it back also fits.
  This excludes range overflow in the UTC and local conversions. A valid
  fixed offset resolves uniquely in this date range.

These arguments depend on the locked data and guards. Revisit them if
either changes. They provide no example requiring a new public error.

## Open option for standalone EoT

Keep the civil gate for compatibility, or accept any representation whose
G is in the union of today's legal instants. For each o the interval is
[L − o, U − o). Adjacent intervals overlap. Their union is exactly

    [1899-12-31 00:00:01, 2053-01-01 23:59:59)

Both extremes follow from the largest offset of 86,399 s. This includes
every current success and newly accepts some outside civil labels
(e.g. T05 and T07). Code relying on those rejections would change.
Using just [L,U) on G would lose T04 and T06. Neither alternative
automatically changes the clocks, charts or resolver.

For first sample F and step H = 691,200 s, let j = floor((G − F)/H).
Check j − 2 through j + 3 against 0 through 6,990 at the first and
last included ns. In [this table](../../src/eot.rs) F = 1899-12-15
00:00:00 (epoch second −2,210,457,600). T29 gives j = 2 with 1 s
remainder, using samples 0–5. T30 gives j = 6,987 with 431,998.999999999 s
remainder, using 6,985–6,990. Since j is nondecreasing this covers the
entire union. Extra interpolation nodes are internal padding.

**Numerical cross-check after fixing the cases.** With x = 2 + remainder/H
and local samples y₀ through y₅, evaluate the sum over i of
`y[i] × product((x − k)/(i − k), k ≠ i)` for k in 0–5. Multiply by
31,250,000 to get ns and round once. Exact rational evaluation agreed with
the public evaluator for all 13 `shift` rows. For T01 and T02, j = 5,937
and the correction is −191,314,225,573 ns. This is a separate calculation
on the same samples. The Rust suite checks the frozen relations below.
For bit-level replay near a rounding tie, the current evaluator uses
binary64 Neville interpolation, rounding halfway away from zero. The
draft does not require a particular floating-point evaluation order.

## Reading [the vectors](time.tsv)

- Fixed rows give `C,o` (local label, offset seconds) and longitude in
  microdegrees. Select Midnight for chart checks. For
  `shift`, compare the exact mean label, civil identity, apparent minus
  mean = E and success of every chart clock. For `gate`, compare each
  rejection separately (`year` or `leap`). T04–07 are specified edge
  inputs, with answers derived by subtraction and the gate.
- T03 (`cycle`) compares T01 and T02. Require identical G, E, mean
  and apparent labels and both solar charts across representations.
  The three exact year/month/day/hour tuples are civil A, civil B and
  the shared solar result under Midnight. Both are in solar year 2029,
  December's 子 month. The two dates are 31 and 32 modulo 60 from
  the [day anchor](pillars.md). Branches 8, 1 and 0 give hours 20,
  25 and 24. The mean label is 00:20:00.123456789. The [NOAA estimate][noaa]
  at fractional-year angle 6.26908 gives about −2.54 min. Require
  −10 min < E < 0 here, a deliberately loose sign and hour check.
- Named rows take C and zone, with exact signed offset seconds (preserve
  C including ns) or rejection. `us` and `paris` use the zone rules above.
  `proof` rows test G against the proposed union by hand, independent
  of public API acceptance.

[offset]: https://docs.rs/chrono/latest/chrono/struct.FixedOffset.html
[america]: https://data.iana.org/time-zones/tzdb-2026f/northamerica
[europe]: https://data.iana.org/time-zones/tzdb-2026f/europe
[scope]: https://data.iana.org/time-zones/theory.html
[links]: https://data.iana.org/time-zones/tzdb-2026f/backward
[noaa]: https://gml.noaa.gov/grad/solcalc/solareqns.PDF
[asia]: https://data.iana.org/time-zones/tzdb-2026f/asia
[backzone]: https://data.iana.org/time-zones/tzdb-2026f/backzone
