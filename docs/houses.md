# Tropical houses

Use `astro::Epoch::houses(east_deg, latitude_deg, system)` to compute
tropical houses from the same site and time as the [angles](astronomy.md).
The horizon must define an Ascendant. No planetary ephemeris is needed.
For an existing rising longitude, use `Houses::whole_sign(ascendant)`
or `Houses::equal(ascendant)` in the zodiac of your choice.

## Whole-sign and equal houses

The [Swiss Ephemeris manual, §§6.2.5.1 and 6.2.5.4][manual] describes
the two origins. In both systems, advance by 30° per house along the
ecliptic. Use only ecliptic longitude for placement.

| System | House 1 begins at | Example with Ascendant 345° | House at 0° |
| --- | --- | --- | --- |
| `HouseSystem::WholeSign` | Start of the rising sign | 330° | 2 |
| `HouseSystem::Equal` | Ascendant | 345° | 1 |

`astro::zodiac_sign` returns Aries (1) through Pisces (12).
`houses.cusps()[0]` is the first of twelve starts in house order.
In equal houses the seventh start is exactly the Descendant.
The Midheaven can lie away from the tenth cusp in either system.

## Placidus

`HouseSystem::Placidus` uses the [semi-arc definition in §6.2.1][manual].
Cusps 1, 4, 7 and 10 are the Ascendant, Imum Coeli, Descendant and
Midheaven. Let θ be local apparent sidereal time, ε true obliquity and
φ geodetic latitude. For an ecliptic point with right ascension
α = θ + t, its declination δ satisfies tan δ = tan ε sin α.
The hour angle at setting is its diurnal semi-arc D, with
cos D = −tan φ tan δ. The nocturnal semi-arc is π − D.

| Cusp | Eastward right ascension t from the meridian |
| --- | --- |
| 11 | D/3 |
| 12 | 2D/3 |
| 2 | π − 2(π − D)/3 |
| 3 | π − (π − D)/3 |

Near the polar circle, multiplying rounded tangents can produce exactly
one even for a latitude just inside the limit. Set y = sin φ sin ε and
compute the angular margin μ = (90° − ε) − |φ| in degrees first. Since
cos φ cos ε = |y| + sin μ, use y / (|y| + sin μ) for tan φ tan ε.

D depends on the sought point. For each row solve on [0, π] by
bisection. The derivative of D with respect to t has magnitude at
most |tan φ tan ε|, below one inside the supported range. The left
side minus the right side therefore increases strictly. Convert the
solution to longitude with atan2(sin α, cos ε cos α) and take the
opposite cusp 180° away. At the equator D = π/2, so right ascensions
are spaced by 30°.

[Axis errors](astronomy.md) take precedence. Otherwise return
`Error::UndefinedHouses` for |φ| ≥ 90° − ε, a degenerate semi-arc
or loss of distinct ordered cusps at machine precision. Choose another
system explicitly if needed. Near the polar circle small changes to
time or latitude can still move the Ascendant sharply.

## Placement

Pass `houses.house_of(longitude)` a longitude in the same zodiac.
The returned house is numbered 1–12. Each interval includes its
starting cusp and excludes the next, wrapping at 360°. Use the
returned binary64 starts as the boundaries, with no tolerance or
display rounding. In the two evenly spaced systems, compute each
start from the first in one step,
subtracting the remainder of a turn when it crosses zero. A start
that rounds to 360° becomes 0°. Constructors, sign and house lookups
return `None` for non-finite input or degrees outside [0°, 360°).

When the rising longitude crosses a sign boundary the entire whole-sign
chart advances. A small change in the birth time can then change every
house assignment. Check the [time and site limits](astronomy.md) first.

[manual]: https://www.astro.com/swisseph/swisseph.htm
