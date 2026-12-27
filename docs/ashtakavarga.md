# Ashtakavarga

With the `astro` feature, call `chart.ashtakavarga()` on an
[`indian::Chart`](../src/indian.rs). Each twelve-element array starts
with Aries and ends with Pisces. For a D1 whole-sign house, read the
column at `(rising_sign + house - 2) % 12` using one-based labels.
[Bhava Bala](bhava.md) uses a different house geometry.

## From eight contributors to seven rows

Use the [Parashari tables in Rao, §§12.2–12.5][rao]. For each target
planet, each contributor awards one point to every sign on its
[list of favorable offsets](../src/indian/ashtakavarga.rs). Count
forward from the contributor's D1 sign as 1. For example, a Moon in
Libra gives the Sun points in the 3rd, 6th, 10th and 11th signs from
Libra, namely Sagittarius, Pisces, Cancer and Leo.

- `prastara` holds the eight binary rows in Sun, Moon, Mercury, Venus,
  Mars, Jupiter, Saturn and ascendant order. The ascendant only contributes.
  Neither node participates.
- `bindus` is the Bhinnashtakavarga (BAV) of the target. Each column
  sums the eight contributions, giving 0–8. We use *bindu* for a favorable
  point, which Rao calls a *rekha*.
- `sarva` is the Sarvashtakavarga (SAV). Sum the seven **unreduced**
  BAVs by sign. In the same planet order, the row sums always equal
  48, 49, 54, 52, 39, 56 and 39, totaling 337.

For the disputed entries in [Rao §12.8][choices], the Moon receives a
point in the 9th from itself, none in the 9th from Mars, and one in
the 2nd from Jupiter with none in the 12th. Venus receives a point
in the 4th from Mars and none in the 5th.

## Reductions and pindas

Apply [Rao §12.7][reductions] separately to each BAV. For `trikona`,
subtract the minimum of each trine from all three of its signs.
The four trines start at Aries through Cancer, stepping four signs
at a time. For `ekadhipatya`, take those results and compare signs
with the same ruler in pairs. These are Aries–Scorpio, Taurus–Libra,
Gemini–Virgo, Sagittarius–Pisces and Capricorn–Aquarius. Only the
seven planets count as occupants. Keep Cancer and Leo unchanged.

| First applicable case | Action |
| --- | --- |
| Either count is zero or both signs are occupied | Keep both |
| One occupied, empty sign has a larger count | Lower the empty sign to its partner's count |
| One occupied, empty sign has a smaller or equal count | Clear the empty sign |
| Both empty and counts equal | Clear both |
| Both empty and counts differ | Lower the larger to the smaller |

The tie with one occupant follows [*Phaladipika* 24.20][tie].
Use the final counts with Rao Tables 28–29 for both products.

- For `rashi_pinda`, multiply by 7, 10, 8, 4, 10, 6, 7, 8, 9, 5, 11, 12
  in sign order and sum.
- For `graha_pinda`, take the count in each planet's natal sign and
  multiply by 5, 5, 5, 7, 8, 10, 5 in the planet order above. Add all
  seven products even when several planets share a sign.
- `shodhya_pinda()` returns the sum of the two pindas.

In Rao Examples 40–43 the reduced Mercury row has 3 in Aries, 1 in
Taurus, 3 in Gemini, 2 in Aquarius and zero elsewhere. The sign products
sum to 77. Venus in Aries and the Sun, Mercury and Mars in Gemini give
3 × (7 + 5 + 5 + 8) = 75. Mercury's Shodhya Pinda is 152.

The [kernel test](../tests/ashtakavarga.rs) uses the [Greenwich
example](astronomy.md) at 2000-01-01 12:00 UTC. Aries rises. In planet
order the D1 signs are 9, 7, 9, 8, 11, 1 and 1. The SAV is
`[27, 25, 23, 28, 31, 34, 28, 26, 29, 25, 37, 24]` for either node model.

[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=158
[choices]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=173
[reductions]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=169
[tie]: https://myvedicfiles.s3.ap-south-1.amazonaws.com/mantreswara_s__phaladeeplka.pdf#page=237
