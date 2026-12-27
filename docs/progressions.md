# Secondary progressions and true solar arc

With the `astro` feature, use a birth `Epoch`, the same verified
[DE440s kernel](luminaries.md) as for natal charts, and an explicit
`western::ProgressionMethod`. The ten points are geocentric apparent
tropical longitudes of date, in `Epoch::planets` order. This calculation
covers forward time. [Angles and houses](#angles-and-houses) have a
separate choice of method.

## Target and ephemeris instants

Both times use **TT seconds from J2000 TT**. Let B be the birth instant,
T the target instant and P the ephemeris instant used for the progression.

```text
P = B + (T − B) / 365.24219
T = B + (P − B) × 365.24219
```

One elapsed year of 365.24219 TT days advances the ephemeris by one TT day.
Fractions scale continuously. Use [time conversion](astronomy.md#event-time)
for a civil target. The key follows [Astrolog's `-pd` option][astrolog].
[Solar Fire 9, §11.2.2.1][sf] describes the day-for-year rule and the
solar arc derived from the secondary Sun. The TT convention and bounds
are choices of this library.

Call `birth.western_progressions(&kernel, target, method)`. The result
gives P as `progressed_tt_seconds` and ten bodies with their natal and
moving longitudes.

- `Secondary` uses the position of each body at P. Retrograde motion
  remains possible.
- `SolarArc` adds the same arc to every natal longitude and wraps at 360°.
  The arc is the Sun's actual advance from B to P, as in [Astrolog's
  `-pO` with the Sun][astrolog]. The directed Sun therefore coincides
  with the secondary Sun. The longest supported interval spans fewer
  than 154 ephemeris days, so the Sun advances less than 180° and the
  short signed difference handles the Aries crossing. If rounding places
  the Sun just behind its birth longitude at a tiny positive age, both
  methods retain the birth longitude for the Sun.

The longitude rate in degrees per **target day** is the ephemeris rate
at P divided by 365.24219. The ephemeris rate uses the same ±60 TT second
samples as the natal calculation. All directed bodies use the Sun's rate.

## Angles and houses

Use `birth.progressed_houses(&kernel, target, east, latitude, system, key)`
with the birth site's east longitude and geodetic latitude in degrees.
Choose the angle method independently of the ten bodies' method. Let
θ be natal Greenwich apparent sidereal time plus east longitude and
A = (T − B) / (86400 × 365.24219). Use true obliquity ε at P.

- `AngleMethod::NaibodRa` adds **0.98564733° × A** to θ. This is a fixed
  [Naibod key][faq] in right ascension, separate from the length of the year.
- `AngleMethod::SolarArcMc` starts with the natal Midheaven (MC) in
  tropical longitude, using natal obliquity. Add the secondary Sun's arc
  to the MC. Convert that longitude λ back to the meridian's right
  ascension with `atan2(sin(λ) × cos(ε), cos(λ))`.

The result contains the new meridian angle `armc_deg`, `obliquity_deg`,
four tropical `axes` and `houses`. Recompute the [cusps](houses.md) at
this meridian, birth latitude and ε. Use the [progressed obliquity
convention][cexf] for both keys. At birth the axes and cusps match
the natal calculation exactly. Near the polar circles, the availability
of Placidus can change with obliquity. An undefined house system returns
`UndefinedHouses` without substitution.

For the March example below, at 180° east and 51.5° north, keep the
secondary body positions and change only the key. With Placidus the
same Saturn falls on opposite sides of cusp 11.

| Key | ARMC | Ascendant | MC | Saturn house |
| --- | ---: | ---: | ---: | ---: |
| Naibod in RA | 5.715441° | 120.726238° | 6.225558° | 10 |
| Solar arc in MC longitude | 4.960999° | 120.181060° | 5.404606° | 11 |

To check the example, use ERFA `gst06a` at birth, `obl06` plus the second
component of `nut06a` for each obliquity, and the Sun arc below. Pass the
resulting ARMC, latitude and progressed obliquity to [Swiss Ephemeris
houses_armc][swiss]. Use `houses.house_of(body.tropical_deg)` on the
chosen snapshot. This operation leaves the moving-to-natal aspect
search unchanged.

## Contacts with the natal chart

`result.aspects(orb_deg)` compares each moving body to each fixed natal
body, including itself. In each pair `a` moves and `b` stays fixed. Use
the [five major aspects](aspects.md) and an inclusive orb of 0° through
10°. The phase test uses the rate per **ephemeris day** to preserve the
existing stationary threshold. The distinction between moving-to-natal
and moving-to-moving contacts is illustrated in the [event options][events].

`birth.progression_events(&kernel, body, start, end, method)` finds
contacts of one moving body with all ten natal longitudes. Supply target
times, with B ≤ start < end. Birth and target must fall in 1900–2052 TT.
Only an exclusive end can equal 2053-01-01 00:00 TT. Out-of-range times
return `InvalidEventSearch`.

The [longitude solver](events.md) searches at ephemeris times. Each
`ProgressionEvent` preserves P and the natal body and angle in `contact`.
Its `contact.event.tt_seconds` is T. The final filter uses **[start, end)**
on T, so a split at a returned time assigns the event to the right interval.
Keep repeated passes. A `Grazing` row marks uncertain crossing count near
a turn. A graze belongs to the time of the turn, which can fall outside
the window even when the interval starts at birth. A 1 ms search bracket in P spans about 0.365 s in T. Differences
in longitude can lead to larger timing differences, especially for slow
bodies. The bracket alone gives no absolute accuracy guarantee.

## Reproduce the checks

Set both time corrections to zero for the following synthetic labels.
For 2000-03-18 00:00 TT, B = 6,609,600. At T = 322,178,852.16,
P = 7,473,600, ten ephemeris days later. The Sun advances from
357.697729865° to 7.614296288°, an arc of 9.916566423°. The secondary
Moon reaches 277.451085688°. The directed Moon reaches 159.435441366°.

For 2000-02-12 00:00 TT, B = 3,585,600. Secondary Mercury crosses the
sextile to natal Saturn three times. The target times are approximately
26,792,344.3, 597,075,137.9 and 1,466,004,213.3 TT seconds, in direct,
retrograde and direct motion. To reproduce the reference values, use
the [Skyfield method](luminaries.md) with the same DE440s file and
`ecliptic_frame`. Evaluate the Sun and Moon at B and P for the first
example. For the second, hold Saturn at B, then bracket each passage of
Mercury at Saturn's longitude minus 60° modulo 360° in ephemeris time.
Map each root to T using the inverse formula above.

```sh
DE440S=/path/to/de440s.bsp cargo test --release --locked --features astro --test progressions -- --include-ignored
```

[astrolog]: https://www.astrolog.org/ftp/astrolog.htm
[sf]: https://alabe.com/ProgramDocs/SolarFire_v9.pdf#page=471
[events]: https://alabe.com/ProgramDocs/SolarFire_v9.pdf#page=177
[faq]: https://www.astro.com/faq/fq_fh_owtype_e.htm
[cexf]: https://celestium.nl/cexf/v1/specification/
[swiss]: https://www.astro.com/swisseph/swephprg.htm
