# Kala Bala

`KalaBala::total()` adds nine terms in virupas (60 per rupa) without
rounding. The terms follow [Brihat Parashara Hora Shastra 27.8–17
and 27.20][bphs]. For the numerical conventions below
see B. V. Raman, [*Graha and Bhava Balas*, §§47–78][raman].

## Day, night and lunar phase

- **Nathonnata.** For local apparent solar hour `h`, the Sun, Jupiter
  and Venus receive `5 × min(h, 24 − h)`. The Moon, Mars and Saturn
  receive 60 minus that value. Mercury receives 60 throughout.
- **Paksha.** Take the shorter Sun–Moon longitude separation in degrees
  and divide by three. Benefics receive this value and malefics receive
  its complement to 60. Then double the Moon's share (§55). Use the
  same classification as for Drik Bala. Jupiter, Venus and the waxing
  Moon through full are benefic. Mercury is benefic unless it shares a
  D1 sign with the Sun, Mars, Saturn or a malefic Moon. This differs
  from the eighth-tithi boundaries for the Moon in Raman §53.
- **Tribhaga.** Split sunrise to sunset into three equal intervals
  and sunset to the next sunrise into three more. Each boundary starts
  the new interval. The daytime lords are Mercury, Sun and Saturn in
  order. The nighttime lords are Moon, Venus and Mars. Award 60 each
  to the current lord and Jupiter.

## Lords of the year, month, weekday and hour

Use the local mean solar date of the most recent sunrise, including
sunrise itself. Sunrise and sunset use the apparent geocentric Sun's
center at the geometric horizon, without atmospheric refraction.
Let `d` count Gregorian dates from Wednesday 1827-05-02, with that date
as **day 1**. Index Sunday through Saturday from 0 to 6 in the order
Sun, Moon, Mars, Mercury, Jupiter, Venus, Saturn. Reduce each index
modulo 7. The four awards can accumulate.

| Term | Index before reduction | Virupas |
| --- | --- | ---: |
| Abda | `3 + 3 × floor(d / 360)` | 15 |
| Masa | `3 + 2 × floor(d / 30)` | 30 |
| Vara | Weekday `w` of the sunrise | 45 |
| Hora | `w + 5 × floor(hours since sunrise)` | 60 |

The 360-day and 30-day blocks advance by three and two weekdays.
Each hora lasts 60 minutes and the sequence restarts at sunrise.
In [Raman's examples 23–26 and 31][example], 1918-10-16 gives
`d = 33,405`. Saturn rules the year and Mercury rules both month
and weekday. At 8 hours 6 minutes after sunrise the Moon rules the
ninth hora.

## Declination and planetary war

**Ayana** uses apparent equatorial declination in degrees, positive
north. In Raman §75's formula `1.25 × (24 + D)`, reverse the sign of
declination for the Moon and Saturn, take its absolute value for
Mercury and keep it unchanged for the other bodies. Double the Sun's
result. The 24° constant sets the scale. Actual declinations can
exceed it, so a term can fall outside 0–60 even before doubling.

**Yuddha** uses the [disc rule in Raman §§76–77][discs]. Check every
pair among Mars, Mercury, Jupiter, Venus and Saturn with a longitude
gap strictly below 1°. The earlier planet on the shorter arc wins,
so 359.75° beats 0.25°. At equal longitude there is no winner.

1. For each body add Sthana Bala, Dig Bala and the first seven Kala
   terms through Hora. Exclude Ayana and all war transfers.
2. Divide the absolute difference between the two sums by the absolute
   difference of the traditional disc values in arcseconds. In the
   order above these constants are 9.4, 6.6, 190.4, 16.6 and 158.0.
3. Add the quotient to the winner and subtract it from the loser.
   Sum transfers from simultaneous pairs using the same initial sums.

[bphs]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-27/
[raman]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=40
[example]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=51
[discs]: https://astrojyotish.info/pdf/graha-bhava-balas.pdf#page=66
