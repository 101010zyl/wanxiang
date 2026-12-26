# D1 and D9 chart layouts

The [viewer](../app/README.md) draws both divisions from one
[`indian_natal` result](../bindings/README.md#natal-placements).
Read each point's sign and house directly from the corresponding
[`d1` or `d9` fields](nakshatra.md#d1-and-d9-placements). For an empty
house *h*, advance *h* − 1 signs from **that division's** rising sign,
wrapping from Pisces to Aries.

The layouts follow P. V. R. Narasimha Rao, *Vedic Astrology: An Integrated
Approach*, [§§1.3.4–1.3.5, Figure 1](https://vedicastrologer.org/articles/vedic_astro_textbook.pdf#page=21).

- **South Indian** fixes signs around a four-by-four square. The top row
  reads Pisces, Aries, Taurus, Gemini. Continue clockwise down the right
  edge, across the bottom and up the left edge.
- **North Indian** fixes houses. The top, left, bottom and right diamonds
  contain houses 1, 4, 7 and 10. Count counterclockwise through two
  triangles between consecutive diamonds. House 2 touches the top edge
  and house 3 the left edge.

Both layouts label the sign by name and the house by number followed
by 宫. 升 marks the Ascendant, 日月水金火木土 the Sun through Saturn in
adapter order, and 罗 and 计 Rahu and Ketu. For a check using Figure 1,
Cancer rising with the Moon and Jupiter goes in the second row at far
right in the south layout and in the top diamond in the north layout.
Aries with the Sun is house 10 in both.
