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
