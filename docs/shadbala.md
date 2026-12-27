# Shadbala

With the `astro` feature, call `epoch.shadbala(kernel, east, latitude)`
using the original DE440s and the site in degrees. The result contains
the Lahiri axes, the local solar day and seven rows. Each row reports
six strengths in virupas. Add them **with their signs** and divide by
60 to obtain rupas. `ratio()` divides the total virupas by the comparison
value in the last column. The ratio is uncapped.

| Body in output order | Deep debilitation | D1 mulatrikona | Weak direction | Natural rank | Required virupas |
| --- | ---: | --- | --- | ---: | ---: |
| Sun | 190° | Leo | IC | 7 | 300 |
| Moon | 213° | Taurus | MC | 6 | 360 |
| Mercury | 345° | Virgo | Descendant | 3 | 420 |
| Venus | 177° | Libra | MC | 5 | 330 |
| Mars | 118° | Aries | IC | 2 | 300 |
| Jupiter | 275° | Sagittarius | Descendant | 4 | 390 |
| Saturn | 20° | Aquarius | Ascendant | 1 | 300 |

This profile follows the worked examples in B. V. Raman's
[*Graha and Bhava Balas*][raman], with the choices below. In particular
the Sun's comparison value is 5 rupas in Example 57. A [Parashara
translation][bphs] gives 6½. The sign and degree constants follow
[*Brihat Jataka* I.13–14][jataka], with debilitation opposite exaltation.
Use unrounded longitudes throughout. The lunar nodes receive no scores.

## Sthana and Dig

The five positional terms use the planet's [Lahiri placements](nakshatra.md).

- **Uchcha** is the shortest angular distance from deep debilitation
  in degrees divided by three.
- **Saptavargaja** sums D1, D2, D3, D7, D9, D12 and D30. A D1 placement
  anywhere in the listed mulatrikona sign earns 45. For the remaining
  placements use the [D1 relationship to each sign ruler](strength.md#assign-a-score-in-each-division).
  Convert the individual points 20, 18, 15, 10, 7 and 5 to 30, 22.5,
  15, 7.5, 3.75 and 1.875 virupas respectively. No division weights apply.
- **Ojayugma** awards 15 each for D1 and D9 in even signs for the Moon
  and Venus, odd signs for the others. Aries is 1.
- **Kendradi** gives 60 in D1 whole-sign houses 1, 4, 7, 10,
  30 in 2, 5, 8, 11 and 15 in the rest.
- **Drekkana** gives 15 in the first 10° of each sign for the Sun,
  Mars and Jupiter, the second 10° for Mercury and Saturn, and the
  last for the Moon and Venus. Each interval includes its start.

**Dig** is the shortest angular distance from the listed weak axis
divided by three, in the range 0–60. Use the actual angle, even if the
tenth whole-sign house starts at another longitude.

## Kala and the solar day

[All nine Kala terms](kala.md) use a day from one sunrise inclusive to
the next exclusive. `epoch.solar_day(kernel, east, latitude)` exposes
the same clock separately. For the apparent geocentric Sun, let
`H = GAST + east − right ascension`, with all angles in degrees.
The apparent hour is `((H + 180) mod 360) / 15`. The zero crossings of

```text
sin(latitude) sin(declination) + cos(latitude) cos(declination) cos(H)
```

give the center's geometric horizon crossings. Use the full apparent
direction, including ecliptic latitude. Omit parallax, semidiameter,
refraction, elevation and terrain. Hold the birth TT−UT1 fixed over
the search. The Gregorian date follows UT1 plus longitude / 15 hours,
independently of the input zone. Seek a rise from local mean midnight
to noon and a set from noon to midnight. Before sunrise go back one
date. Bisect each bracket to 1 ms in TT seconds from J2000. A missing
bracket or incomplete day gives `UndefinedSolarDay`, including polar
day and night. Geographic poles give `UndefinedAxes`.

## Chesta, Naisargika and Drik

**Chesta** uses [Raman's reduced angle][motion]. Take the midpoint
of mean and apparent longitude along the shorter arc. Divide its shorter
distance to the fast point by three. Mercury and Venus use the mean Sun
as mean longitude and the planet's own mean as fast point. The three
outer classical planets exchange those roles. For example Jupiter at
84.01°, mean 66.91°, fast point 181.23° gives 105.77° / 3 (Example 51).
The Sun and Moon have zero additional Chesta in the total, following
Example 56. Their Ayana and Paksha terms are already doubled in Kala.

For the means use the [IERS 2003 fundamental arguments][iers] at TT
centuries from J2000. Add 180° to Earth's mean longitude for the Sun.
Add accumulated precession `fapa03` and nutation in longitude to each
mean, subtract the same Lahiri origin as for the apparent directions
and reduce to [0°, 360°). These modern means replace the book's tables.

**Naisargika** is 60 times the listed rank divided by seven.

**Drik** uses the directed arc from each sender to the receiver,
`(receiver − sender) mod 360°`. Linearly interpolate between these
knots in [Raman §§110–115][drik].

| Arc in degrees | 0 | 30 | 60 | 90 | 120 | 150 | 180 | 300 | 360 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Base | 0 | 0 | 15 | 45 | 30 | 0 | 60 | 0 | 0 |

Add 15 for Mars on [90°, 120°) or [210°, 240°), 30 for Jupiter on
[120°, 150°) or [240°, 270°), and 45 for Saturn on [60°, 90°) or
[270°, 300°). Apply no cap. Add contributions from benefic senders,
subtract the others and divide the signed sum by four. Use the same
[polarity as Paksha](kala.md#day-night-and-lunar-phase), with a benefic
Moon for directed elongation in (0°, 180°]. This degree-based calculation
is separate from [full D1 aspects](aspects.md#indian-full-graha-drishti).

## Reproduce the example

Set both time corrections and both site coordinates to zero at
2000-01-01 12:00:00 +00:00. This makes the birth J2000 TT and UT1.
For the [kernel test](../tests/shadbala.rs), use the [apparent
directions](luminaries.md) and independently solve the horizon equation
using ERFA sidereal time and the DE440s Sun. The sunrise, sunset and next
sunrise are −21410.150871, 21804.101363 and 65018.279319 TT seconds.
The Sun gives 213.421648 + 59.747641 + 193.127513 + 0 + 60 + 3.325919
or 529.622721 virupas (8.827045 rupas). The test compares all seven totals.

```sh
DE440S=/path/to/de440s.bsp cargo test --release --locked --features astro --lib --test shadbala -- --include-ignored
```

[raman]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=25
[bphs]: https://barbarapijan.com/bpa/Graha/bala_BPHS_ch27_StrengthWeights.htm
[jataka]: https://wilbourhall.org/pdfs/The_Brihat_Jataka_of_varaha_mihira.pdf#page=57
[motion]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=83
[iers]: https://juliaastro.org/SOFA/stable/api/coefficients/
[drik]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=90
