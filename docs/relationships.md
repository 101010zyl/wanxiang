# Synastry and midpoint composites

Build two `western::Chart` values with the `astro` feature. Resolve
each birth independently, including the local offset, site and natal
[houses](houses.md). Both calculations use the ten unrounded tropical
[longitudes of date](luminaries.md#ten-bodies-and-their-motion).

```rust
use wanxiang::{Error, western::{Chart, CompositeHouses}};

fn compare(a: &Chart, b: &Chart) -> Result<(), Error> {
    let pair = a.synastry(b, 2.)?;
    let moon = pair.overlays[1];
    println!("A's Moon in B's house {}", moon.a_in_b);
    let c = a.midpoint_composite(b, CompositeHouses::Equal, 2.)?;
    println!("Composite Moon at {}°", c.bodies[1].tropical_deg);
    Ok(())
}
```

Both methods return only hits within the requested maximum orb, from
0° to 10° inclusive. For each hit, `StaticAspect` gives the two bodies,
the [major angle](aspects.md) and the actual absolute orb in degrees.
Neither comparison has a common time axis, so there is no applying
or separating phase. Angles and cusps are excluded from the aspect pairs.

## Synastry

[Compare the charts][synastry] by testing every body in A against
every body in B in chart order. The 100 pairs include A's Sun with
B's Sun. A's Moon with B's Sun and A's Sun with B's Moon are distinct.
Each `Overlay` reports two house numbers for the same body. `a_in_b`
looks up A's longitude among B's cusps and `b_in_a` does the reverse.
Each host keeps its natal system, including Placidus when selected.
A point on a cusp belongs to the house starting there.

## Midpoint composite

Take the [shorter arc][midpoints] separately for each corresponding
body, for the Ascendant and for the Midheaven. In Astrodienst's Moon
example, 13° Taurus (43°) and 27° Aquarius (327°) give 5° Aries,
38° from each endpoint. The 45 unordered pairs among the resulting
bodies are checked once each. We keep the [unadjusted midpoints][methods]
of Mercury and Venus even when either falls opposite the Sun.

Let `lo` and `hi` be the smaller and larger longitudes in [0°, 360°).

- If `hi − 180° > lo`, average `lo` and `hi − 360°`, then wrap into [0°, 360°).
- Otherwise average `lo` and `hi`. At exactly 180° both arcs are equally
  short. Wanxiang chooses the non-wrapping one, so 10° and 190° give
  100° in either input order.

Subtracting 180° from the larger longitude is exact near opposition.
Directly comparing a rounded separation to 180° can select the wrong
arc. No tolerance is applied. Even a small change in the input can
move the midpoint by nearly 180° near this boundary.

Set the Descendant and Imum Coeli opposite the composite Ascendant
and Midheaven respectively. Choose `CompositeHouses::Equal` to begin
house one at the composite Ascendant or `CompositeHouses::WholeSign`
to begin at the start of its sign. Rebuild all twelve cusps from that
origin by the [ordinary 30° rules](houses.md#whole-sign-and-equal-houses).
The Midheaven can fall away from the tenth cusp. This convention needs
no reference site and uses no averaged birth instant. It supplies
neither Placidus composite houses nor a Davison chart.

See [relationship timing](davison.md) for the chart at a geographic
and time midpoint, transits to these fixed composite positions, and
comparisons of two people's progressions.

## Reproduction

Run `cargo test --locked --features astro --lib western::relationships`
for the antipodal and wrap cases. With an original DE440s file, run

```sh
DE440S=/path/to/de440s.bsp cargo test --locked --features astro --test relationships -- --include-ignored
```

The [integration test](../tests/relationships.rs) uses the [Skyfield
procedure](luminaries.md#ten-bodies-and-their-motion) at 12:00 UTC
on 2000-01-01 and 2024-04-01. For each body, convert the two reference
longitudes to radians `a` and `b`. Take the argument of their unit vector
sum, `atan2(sin(a) + sin(b), cos(a) + cos(b))`, in degrees modulo 360°.
None of these pairs is antipodal. The two Suns at 280.36892259° and
12.24579611° form a square with an orb of 1.87687352° and give a
composite Sun at 326.30735935°.

[synastry]: https://www.astro.com/astrowiki/en/Synastry
[midpoints]: https://www.astro.com/astrowiki/en/Composite_Chart
[methods]: https://www.astro.com/cgi/h.cgi?f=gch&h=gch621&lang=e
