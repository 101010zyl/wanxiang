# D1 yoga placements

With `astro`, call `indian::Chart::yogas()` on the [Lahiri chart](nakshatra.md#d1-and-d9-placements).
Each `YogaMatch` gives a typed `yoga` and its participating `bodies`.
Look up each body with `chart.placement(body)` to verify its D1 sign
and house. The matches cover placement alone. No strength, combustion,
cancellation or interpretation rules apply.

## Pancha Mahapurusha

Count the rising sign as house 1. A planet must occupy **house 1, 4, 7
or 10** and one of the signs in its row. The test uses the entire sign.
Mercury in Virgo qualifies once. Each qualifying planet gets a separate
match in chart order.

| Planet | Yoga | Own signs | Exaltation sign |
| --- | --- | --- | --- |
| Mercury | Bhadra | Gemini, Virgo | Virgo |
| Venus | Malavya | Taurus, Libra | Pisces |
| Mars | Ruchaka | Aries, Scorpio | Capricorn |
| Jupiter | Hamsa | Sagittarius, Pisces | Cancer |
| Saturn | Shasha | Capricorn, Aquarius | Libra |

[Brihat Parashara Hora Shastra 75.1–2][five] also mentions strength.
We use the sign and house conditions detailed in
[P. V. R. Narasimha Rao, §11.4][rao], counting from the Ascendant.

## Adjacent signs

Next check the Moon and then the Sun. Count the reference body's sign
as 1, so the next sign is 2 and the previous sign is 12. Only the five
planets in the table above count as occupants. Both luminaries, the
nodes and the outer planets are excluded.

| Reference | Only 2 occupied | Only 12 occupied | Both occupied |
| --- | --- | --- | --- |
| [Moon, 37.7][moon] | Sunapha | Anapha | Durudhara |
| [Sun, 38.1][sun] | Vesi | Vosi | Ubhayachari |

Return one match per row when either side is occupied. Its body list
starts with the reference followed by all occupants in chart order.
Two empty sides give no match. Kemadruma has separate conditions
([37.11–12][moon]) and is outside this calculation.

For a check, [Brihat Jataka 13.3–4][jataka] counts the five planets
around the Moon. Each can be in 2, 12 or elsewhere. Of the 243 possible
assignments, each single side accounts for 31 nonempty subsets. One
assignment leaves both sides empty, leaving 180 with both occupied.

At [noon UTC on 2000-01-01](luminaries.md#ten-bodies-and-their-motion),
Venus in Scorpio sits between the Moon in Libra and the Sun in Sagittarius.
The lunar match is Sunapha with the Moon and Venus. The solar match is
Vosi with the Sun and Venus.

[five]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-75/
[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=129
[moon]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-37/
[sun]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-38/
[jataka]: https://wilbourhall.org/pdfs/The_Brihat_Jataka_of_Varaha_Mihira.pdf#page=188
