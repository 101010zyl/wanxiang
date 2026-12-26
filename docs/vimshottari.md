# Vimshottari periods

With the `astro` feature, pass the Moon's unrounded **sidereal longitude**
in degrees and a year convention to `astro::vimshottari`. For Lahiri use
the Moon's [`lahiri_deg`](luminaries.md). The function accepts the same
range as [`Nakshatra::from_sidereal`](nakshatra.md), returning `None`
for non-finite inputs or longitudes outside `[0°, 360°)`.

The result contains the full mahadasha at birth and the next eight.
Each includes all nine antardashas, even those already over at birth.
Both levels use signed microseconds from birth and include the start
but exclude the end. At offset `t`, select the period satisfying
`start_us <= t && t < end_us`. The first major period's `end_us` gives
the balance at birth. The cycle spans 120 years from its first start.

## Lords and durations

Starting at Ashwini, repeat the nine lords three times across the 27
nakshatras. This places the Sun at Krittika as in [BPHS 46.13–14][major].
One [reading of verse 15][variant] gives Mercury 19 years, which
would yield 122 years. Wanxiang follows [Rao §16.2, Table 38][rao]
with 17 years for Mercury and 120 for the cycle.

Each antardasha sequence starts with its major lord and continues in
the same order. Each subperiod lasts the **full** major duration times
the sublord's years divided by 120 ([BPHS 51.1–2][minor], [Rao §16.3][rao]).

| Lord | Nakshatra numbers | Years |
| --- | --- | ---: |
| Ketu | 1, 10, 19 | 7 |
| Venus | 2, 11, 20 | 20 |
| Sun | 3, 12, 21 | 6 |
| Moon | 4, 13, 22 | 10 |
| Mars | 5, 14, 23 | 7 |
| Rahu | 6, 15, 24 | 18 |
| Jupiter | 7, 16, 25 | 16 |
| Saturn | 8, 17, 26 | 19 |
| Mercury | 9, 18, 27 | 17 |

Choose a fixed duration per call. `DashaYear::Gregorian` uses the
Gregorian mean of 146,097 days per 400 years, or 365.2425 days
(31,556,952 seconds) per year. `DashaYear::Days360` uses 360 days
(31,104,000 seconds) per year.
Both count 86,400 seconds per day. Subperiods divide exactly in
integer microseconds. Projecting an offset onto a civil calendar is
separate from calculating the cycle.

## Balance at birth

For the proportional balance of [BPHS 46.16][major], use the fraction
of the nakshatra's **arc** traversed by the Moon as in [Rao's Example
50][rao]. This convention needs only the position at birth. For
zero-based mansion index `k`, compute the two binary64 edges
`a = 40k / 3` and `b = 40(k + 1) / 3` degrees. Compute the fraction
`(moon_deg - a) / (b - a)` in binary64. Multiply it by the full
duration in microseconds and round down, capping the result at
one microsecond less than that duration. Negate this elapsed time
to obtain the first start. The cap keeps birth in the selected
mansion's period even if the product rounds up.

At 302°23′ the Moon has covered 543′ of Dhanishtha's 800′. Mars has
`7 × 257 / 800 = 2.24875` years left. The first five sublords account
for 77/120 of the period. Ketu takes the next 7/120, which contains
543/800. Here the binary64 calculation puts the period boundaries
one microsecond later than exact arcminute arithmetic. Such a shift
can change the active sublord at a boundary. The precision of the
offsets says little about the accuracy of a date. A change of 1′
within this mansion moves the balance by 7/800 of a year.

[major]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-46/
[variant]: https://vedicpupil.in/library/books/brihat-parashara-hora-shastra/chapter-46
[minor]: https://enjoylearningsanskrit.com/scriptures/parashara/chapter-51/
[rao]: https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=222
