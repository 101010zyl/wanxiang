# WX-A · TT, clock labels and event windows (Draft)

The [vectors](astronomy.tsv) use seconds since 2000-01-01 12:00:00 TT
(J2000). The [native checks](../../tests/spec/astronomy.rs) compare
these synthetic examples exactly. They check clock arithmetic and
window ownership without estimating the accuracy of predicted crossings.

## From a label to TT

A01–02 use an RFC 3339 input and two [explicit corrections](../astronomy.md#supply-one-instant-and-two-corrections)
in the policy column, UT1 minus the Greenwich label and TT minus UT1,
both in seconds. For the expected TT value (`sum`), remove the civil
offset, count nominal seconds from noon on January 1, 2000 and add
both corrections. A01 gives zero by construction. In A02 the label
is half a second before noon at Greenwich, so −0.5 + 0.25 + 64 = 63.75.

## From TT to a label

A03–09 use `clock` for [automatic inversion](../astronomy.md#event-time).
Input is TT. Expect a zero-offset label or the named error. The
automatic model is independent of the explicit corrections in A01–02.

- **A03, A05–08** (`offset`). Read TAI−UTC from the
  [leap schedule](../astronomy.md#estimate-both-offline). Subtract
  (TAI−UTC) + 32.184 s from TT. At J2000 this removes 64.184 s.
  Midnight starting 2017 is 536500800 nominal seconds from the
  origin. The correction steps from 68.184 to 69.184 s, leaving
  [536500868.184, 536500869.184) without ordinary labels. The model
  holds 69.184 s through 2052, so 23:58:50 UTC on the last day falls
  0.816 s before the TT limit.
- **A04** (`switch`). At the 1972 switch, nominal midnight is
  −883656000 seconds. The [historical ΔT limit](../astronomy.md#clock-boundaries)
  is 42.128 + 0.093 × 5/28 s. The chosen 42.16 s lies above it and
  below the new UTC correction of 42.184 s.
- **A09** (`limit`). The [TT range](../events.md#time-and-target-conventions)
  ends just before 2053-01-01 00:00 TT, even though the projected UTC
  label would still fall in 2052.

## Which window owns the return?

A10–12 (`window`) use `solar@A01` for [solar returns](../events.md#western-transits-and-solar-returns)
with the A01 epoch and [verified DE440s](../luminaries.md#state-sources).
Input is the pair of TT bounds `start,end`. The tropical Sun is at
its own natal longitude at TT zero and moving forward. The search
includes this known conjunction at its exact time. Hence [−1, 0)
has no contacts (`none`) and [0, 1) has one (`Direct@0`). Equal
bounds fail the positive-duration rule. These examples test ownership
without using a rounded longitude as the target.
