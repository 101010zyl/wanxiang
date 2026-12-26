# Nakshatra and pada

With the `astro` feature, pass a **sidereal ecliptic longitude** in
degrees to `astro::Nakshatra::from_sidereal`. The caller selects the
zodiac origin. For the Ascendant, use `epoch.lahiri_axes(east, latitude)?.ascendant`
directly. It already includes the [Lahiri shift](astronomy.md#paired-zodiac-origins).
For a birth nakshatra use `epoch.luminaries(None)?.moon.lahiri_deg`
or the [DE440s calculation](luminaries.md).

The Indian Positional Astronomy Centre's [Rashtriya Panchang][pac]
divides the nirayana zodiac into 27 equal arcs of 13°20′ (800′).
Follow its [numbered order][order] from Ashwini at 0° to Revati.
The listed principal stars do not set the boundaries. Use the four
[padas per nakshatra][drik], each spanning 3°20′ (200′). Romanizations
vary, so use `number()` (1–27) and `pada()` (1–4) as identifiers and
`name()` for display.

Each of the 108 quarters includes its start and excludes its end.
For boundary k from 0 through 108, round the exact angle (10k)/3
degrees once to the nearest binary64 value. The preceding representable
value stays in the earlier quarter. Non-finite values and angles outside
`[0°, 360°)` return `None`. Keep full input precision near a boundary.

| Sidereal longitude | Nakshatra | Pada |
| --- | --- | --- |
| 0° | 1 Ashwini | 1 |
| 3°20′ | 1 Ashwini | 2 |
| 13°20′ | 2 Bharani | 1 |
| 255.75923333° ([Greenwich Midheaven](astronomy.md#worked-check)) | 20 Purva Ashadha | 1 |
| 359°59′ | 27 Revati | 4 |

[pac]: https://packolkata.imd.gov.in/panchang/en/explanation
[order]: https://packolkata.imd.gov.in/panchang/en/nakshatra_division
[drik]: https://www.drikpanchang.com/tutorials/nakshatra/nakshatra.html

## D1 and D9 placements

Use the same sidereal origin for every point and for the Ascendant.
For a zero-based quarter index k, `rashi()` gives the D1 sign
`floor(k / 9) + 1`. The [Parashari rule, chapter 6 verse 12][bphs]
starts the nine parts of each movable, fixed or dual sign at the first,
ninth or fifth sign respectively, counting from that sign. This gives
Aries, Capricorn, Libra and Cancer as the first four starting signs.
The sequence continues one sign per quarter around the zodiac, so
`navamsha()` gives the D9 sign `(k % 12) + 1`. Both use Aries = 1
through Pisces = 12. At exactly 10° the fourth part of Aries starts
and D9 is Cancer. Classify each longitude at full precision.
An opposite point can round onto a boundary when its partner is
just below the opposite boundary.

For whole-sign houses use `point.rashi_house(asc)` and
`point.navamsha_house(asc)`, where both arguments come from
`Nakshatra::from_sidereal`. Count forward from the Ascendant's sign
in the **same division** as house 1. For example, use the two
[longitudes in Rao's Example 16][rao] as a synthetic pair.
A rising longitude of 71° gives Gemini in D1 and Capricorn in D9.
A point at 229° gives Scorpio in D1 (house 6) and Sagittarius in D9
(house 12). These methods return signs and houses only. The
nakshatra and pada describe the original longitude.

[bphs]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-6/verse-12/
[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=67
