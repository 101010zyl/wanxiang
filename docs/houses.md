# Whole-sign and equal houses

Use `astro::Epoch::houses(east_deg, latitude_deg, system)` to compute
tropical houses from the same site and time as the [angles](astronomy.md).
The horizon must define an Ascendant. No planetary ephemeris is needed.
For an existing rising longitude, use `Houses::whole_sign(ascendant)`
or `Houses::equal(ascendant)` in the zodiac of your choice.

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

Pass `houses.house_of(longitude)` a longitude in the same zodiac.
The returned house is numbered 1–12. Each interval includes its
starting cusp and excludes the next, wrapping at 360°. Use the
returned binary64 starts as the boundaries, with no tolerance or
display rounding. Compute each start from the first in one step,
subtracting the remainder of a turn when it crosses zero. A start
that rounds to 360° becomes 0°. Constructors, sign and house lookups
return `None` for non-finite input or degrees outside [0°, 360°).

When the rising longitude crosses a sign boundary the entire whole-sign
chart advances. A small change in the birth time can then change every
house assignment. Check the [time and site limits](astronomy.md) first.

[manual]: https://www.astro.com/swisseph/swisseph.htm
