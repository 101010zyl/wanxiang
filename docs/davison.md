# Davison charts and relationship timing

Use two `western::Birth` records, each with its own resolved `epoch`,
east `longitude` and geodetic `latitude`. All instants below use
[continuous TT seconds from J2000](astronomy.md#event-time). Supply the
original DE440s. See the [JSON requests](../bindings/README.md#relationship-timing)
for Python and WebAssembly.

## Davison chart

Call `a.davison(b, kernel, method, system)`. Compute the arithmetic mean
of the two TT instants. Evaluate the automatic ΔT model at that instant,
including when a UTC leap second has no representable clock label.
The mean must be within 1900–2052 TT. Each input follows the usual
local-year and site limits. Do not average the input UTC offsets, ΔT
values, planetary longitudes or house cusps.

Choose one of two [Davison site conventions][types]. Both use the
unadjusted TT midpoint. There is no time correction to match the MC
of a [zodiac midpoint composite](relationships.md).

- `DavisonMethod::Uncorrected` takes the arithmetic means of the signed
  longitudes and latitudes. At 179° E and 179° W the mean longitude is 0°.
  Even at 180° the supplied sign matters.
- `DavisonMethod::Spherical` uses the shorter great-circle arc on a
  unit sphere. For the same two longitudes on the equator the result
  is −180°. Express longitude in [−180°, 180°).

For the spherical method, convert each site to a unit vector
`(cos φ cos λ, cos φ sin λ, sin φ)`. Normalize the sum. Its dot products
with the two sites are equal and nonnegative, giving the nearer midpoint.
The implementation evaluates half the sum in a frame rotated to the
mean longitude. It keeps the small distance from opposition in degrees
to avoid cancellation. The midpoint is sensitive to input error near
antipodes. Reject a sum of length at most 10⁻¹² with `UndefinedMidpoint`.
A horizontal projection at most 10⁻¹⁴ of the sum's length gives
`UndefinedAxes`. Neither birth site may be a geographic pole.

Calculate the ordinary ten-body tropical chart at the resulting time
and site. The [house system](houses.md) can be whole-sign, equal or
Placidus. Placidus can be unavailable even for two ordinary birth sites
because the great-circle midpoint can be inside a polar circle.

## Transits to a fixed midpoint composite

First create `c` with `a_chart.midpoint_composite(&b_chart, houses, orb)`.
Its ten midpoints and four axes stay fixed. The orb used when constructing
`c` only filters aspects within the original composite.

- `c.transit_chart(kernel, target, orb)` places each moving body in
  the fixed composite houses and tests it against the ten bodies,
  Ascendant, Descendant, MC and IC in that order. Use an inclusive
  orb of 0–10°. Only the transiting body has a speed. The [phase](aspects.md)
  describes the instantaneous change in the gap.
- `c.transits(kernel, moving, start, end)` searches one moving body
  over [start, end) using the [tropical event solver](events.md).
  It retains direct and retrograde passages and possible tangencies,
  with no orb. The interval may span at most 366 TT days within
  1900–2052. A snapshot target must be inside the same TT date range.

For each fixed longitude search offsets 0°, ±60°, ±90°, ±120° and 180°.
Search identical degrees once, then restore every associated label.
For example, a conjunction to the Ascendant also gives an opposition
to the Descendant. A grazing record flags an uncertain crossing count.

## Progressed synastry

For a [progressed comparison][westran], use the same target instant for
two independent [progressions](progressions.md). Each person's own birth
determines the age and hence the ephemeris instant. The target must be
at or after both births. Select secondary motion or the true solar arc
and choose a [progressed meridian](progressions.md#angles-and-houses).

```rust
use wanxiang::{astro::De440s, western::{AngleMethod, Birth, HouseSystem, ProgressionMethod}};

fn pairs(a: Birth, b: Birth, kernel: &De440s<'_>, target: f64) -> Result<(), wanxiang::Error> {
    let advance = |p: Birth| p.progressed_chart(kernel, target,
        ProgressionMethod::Secondary, HouseSystem::Equal, AngleMethod::NaibodRa);
    let (pa, pb) = (advance(a)?, advance(b)?);
    let ab = pa.to_natal(&pb, 3.)?;
    let ba = pb.to_natal(&pa, 3.)?;
    let both = pa.to_progressed(&pb, 3.)?;
    println!("{:?}", [ab.aspects.len(), ba.aspects.len(), both.aspects.len()]);
    Ok(())
}
```

Each result compares 100 body pairs. The two-way overlays use the
house grid of the receiving chart, progressed or natal as appropriate.
Natal speeds are zero. For two moving charts subtract both signed rates
in ephemeris days before applying the usual phase threshold. Both rates
use the same conversion factor of 365.24219 target days per ephemeris
day. The reported motion fields stay in degrees per target day.

## Reproduce the examples

The [tests](../tests/relationship_time.rs) use TT = UT1, zero offset
and both input corrections set to zero. A is 2000-01-01 12:00 at
121.5° E, 31.2° N. B is 2000-03-18 00:00 at 74° W, 40.7° N.
Use [Skyfield apparent longitudes](luminaries.md#ten-bodies-and-their-motion)
at the mean TT of 3304800 s. Use ΔT ≈ 63.86212431 s for the [axes](astronomy.md).

| Method | Longitude | Latitude | Ascendant | MC |
| --- | ---: | ---: | ---: | ---: |
| Uncorrected | 23.75° | 35.95° | 164.799958° | 73.065989° |
| Spherical | 179.866986° | 78.505060° | 27.769826° | 230.200830° |

Both have Sun 319.279552° and Moon 356.576448°. The fixed composite
Sun is 319.032948°. Solving for the transiting Sun at this longitude
in 2024 gives 760650954.022 s. At target TT 322178852.16 s, the two
day-for-year instants are 882096.485513 s and 7473600 s. With a 3° orb,
secondary motion gives 11 A-to-B, 15 B-to-A and 17 mutual progressed hits.

```sh
DE440S=/path/to/de440s.bsp cargo test --release --locked --features astro --test relationship_time -- --include-ignored
```

[types]: https://www.astro.com/faq/fq_fh_owtype_e.htm
[westran]: https://www.skyscript.co.uk/rev_collide.html
