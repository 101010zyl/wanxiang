# Vimsopaka Bala

Call `chart.vimsopaka(body)` on an [Indian natal chart](nakshatra.md).
Each of the seven classical bodies has four weighted scores out of 20.
Other bodies return `None`. These scores measure the relationship of a
planet to the rulers of its [divisional signs](nakshatra.md#sixteen-parashari-divisions).
They are distinct from the six components of Shadbala.

## Assign a score in each division

Use the same Lahiri longitudes as for the natal chart. In each division
find the occupying planet's sign and that sign's classical ruler. The
rulers from Aries to Pisces are Mars, Venus, Mercury, Moon, Sun, Mercury,
Venus, Mars, Jupiter, Saturn, Saturn and Jupiter. No Ascendant or lunar
node enters the score.

1. An occupant in its own sign scores **20**. Otherwise look up its
   attitude toward the ruler. Read the table from the occupant's row.
   An unlisted ruler is neutral.
2. Count the ruler's **D1** sign forward from the occupant's **D1**
   sign, including the starting sign. Houses 2, 3, 4, 10, 11 and 12
   give temporary friendship. The other six give temporary enmity.
   Keep this relationship for all divisions, even when the ruler
   occupies a different sign there.
3. Combine the two relationships using the points below. Return
   `division`, `sign`, `lord` and `points` for each term, in D-number order.

| Occupant | Friends | Enemies |
| --- | --- | --- |
| Sun | Moon, Mars, Jupiter | Venus, Saturn |
| Moon | Sun, Mercury | — |
| Mercury | Sun, Venus | Moon |
| Venus | Mercury, Saturn | Sun, Moon |
| Mars | Sun, Moon, Jupiter | Mercury |
| Jupiter | Sun, Moon, Mars | Mercury, Venus |
| Saturn | Mercury, Venus | Sun, Moon, Mars |

| Natural relationship | Temporary friend | Temporary enemy |
| --- | ---: | ---: |
| Friend | 18 | 10 |
| Neutral | 15 | 7 |
| Enemy | 10 | 5 |

These are the compound relationships in [Rao §3.4, Tables 7–8][rao].
For this calculation the classical ruler applies in every division,
including D2 and D30. We apply no overrides for exaltation, debilitation
or mulatrikona. A [worked example][example] uses a different D30 rule
for the Sun. Changing one D30 term from 10 to 20 raises the six-division
score by 0.5.

## Combine the divisions

For each column multiply the points by the listed weight, sum and
divide by 20. Each column totals 20. The code doubles the weights to
accumulate in integers and divides once by 40. The groups follow
[Brihat Parashara Hora Shastra 7.17–26][bphs], using this explicit
[weight table][weights] where readings differ.

| Division | Shadvarga | Saptavarga | Dashavarga | Shodashavarga |
| --- | ---: | ---: | ---: | ---: |
| D1 | 6 | 5 | 3 | 3.5 |
| D2 | 2 | 2 | 1.5 | 1 |
| D3 | 4 | 3 | 1.5 | 1 |
| D4 | 0 | 0 | 0 | 0.5 |
| D7 | 0 | 1 | 1.5 | 0.5 |
| D9 | 5 | 2.5 | 1.5 | 3 |
| D10 | 0 | 0 | 1.5 | 0.5 |
| D12 | 2 | 4.5 | 1.5 | 0.5 |
| D16 | 0 | 0 | 1.5 | 2 |
| D20, D24, D27 each | 0 | 0 | 0 | 0.5 |
| D30 | 1 | 2 | 1.5 | 1 |
| D40, D45 each | 0 | 0 | 0 | 0.5 |
| D60 | 0 | 0 | 5 | 4 |

At J2000 TT with both corrections zero, rounded [DE440s](luminaries.md)
Lahiri degrees in Sun, Moon, Mercury, Venus, Mars, Jupiter, Saturn order
are 256.514943, 199.461648, 248.034905, 217.711673, 304.109507,
1.399835 and 16.542456. The Sun in D1 Sagittarius sees its natural
friend Jupiter in Aries, fifth from Sagittarius. Temporary enmity
makes that term worth 10. The six-division score is
`(6×10 + 2×18 + 4×18 + 5×20 + 2×7 + 1×10) / 20 = 14.6`.
The seven-, ten- and sixteen-division scores are 12.575, 11.725 and
12.475. Use the unrounded input near all boundaries.

[bphs]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-7/
[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=49
[example]: https://vedicmystics.com/2020/06/09/vimsopaka-bala-example/
[weights]: https://vedicmystics.com/2020/06/06/vimsopaka-bala/
