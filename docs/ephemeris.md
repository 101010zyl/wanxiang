# Solar term ephemeris

Each year in [the table](../src/terms.rs) starts at Xiaohan (285°). Column
`i`, starting at zero, marks the Sun reaching `(285 + 15i) mod 360` degrees of
[apparent geocentric ecliptic longitude](https://eco.mtk.nao.ac.jp/koyomi/faq/24sekki.html.en).
Lichun is column 2. Even columns are the twelve *jie* used for month changes.
The events are global instants. A civil offset affects how an instant is
displayed, never the longitude used to find it.

The 153 full years inside [JPL DE421](https://ssd.jpl.nasa.gov/planets/eph_export.html)
span 1900–2052. Storing the 3,672 calculated instants takes 29,376 bytes of
integer data. Rust and WebAssembly can compare against identical boundaries
without running an ephemeris solver or reading a system clock.

The [luck-period calculation](luck.md) uses two additional i64 values
(16 bytes) for the adjacent *jie*. Daxue 1899 is −2,211,123,328 and
Xiaohan 2053 is 2,619,639,382 on the same timeline. The generator
solves and brackets these crossings and the intervening 1899 winter
solstice together with the full years. It stores only the two extra
*jie*. Annual queries still require a complete year.

## Time scales and accuracy

[The generator](../tools/generate_terms.py) starts near each expected crossing
in Terrestrial Time (TT). Skyfield computes the Sun's apparent direction
from Earth's center with DE421, then rotates into the
[true ecliptic and equinox of date](https://rhodesmill.org/skyfield/coordinates.html).
Each iteration advances by the signed angle remaining divided by the mean
solar motion. The angular stopping tolerance of 10⁻⁹ degrees controls the
numerical solver only.

We round to the nearest whole second on an epoch of 1970-01-01 00:00,
counting 86,400 seconds per civil date. The time scale depends on the year.

- **1900–1971** uses reconstructed UT1 from Skyfield's built-in ΔT model
  (TT minus UT1). This approximates Greenwich time for historical civil
  offsets, including the early UTC era. It does not reconstruct individual
  national clock adjustments or the rate changes in pre-1972 UTC.
- **1972 onward** uses UTC with Skyfield's bundled leap-second history.
  The last change was 2017-01-01, when TAI minus UTC reached 37 seconds.
  [IERS Bulletin C 72](https://datacenter.iers.org/data/html/bulletinc-072.html)
  confirms no leap second at the end of 2026. [CGPM Resolution 5 (2026)](https://www.bipm.org/en/cgpm-2026/resolution-5)
  sets 20 May 2027 as the start of continuous UTC and increases the maximum
  allowed absolute UT1−UTC difference to 3,600 s. Our projection holds
  TAI−UTC at 37 s, so TT−UTC is 69.184 s. Recheck announcements through
  the transition. The new limit does not predict the actual drift of UT1
  or change historical leap seconds.

The table's one-second resolution does not establish one-second physical
accuracy. A chart within seconds of a crossing can change under an updated
ephemeris, a different historical time model, or a new UTC announcement.

## Reproduce

Use Python 3.12 in a clean virtual environment, from the repository root.
See [the complete rebuild](../AGENTS.md#regenerate-the-tables) to check
the equation of time and calendar dates against the same inputs.

```sh
python -m pip install -r tools/requirements.txt
python tools/generate_terms.py
git diff --exit-code -- src/terms.rs
```

After installation the generator runs offline. It reads only `de421.bsp`
from `skyfield-data`. Skyfield 1.55 supplies the built-in time scale and
nutation data. The separate `finals2000A.all` file is unused. All three
generators enforce the kernel hash. The remaining hashes below are
reference values for checking a local installation or regenerated file.

| Input or output | SHA-256 |
| --- | --- |
| de421.bsp | `a20a7139da04cbc462454634918e9a9ca69127044e2cc9d4f9c16e238d2deedc` |
| skyfield/data/delta_t.npz | `2d12bd3e789543b78a1f53c8b76ed7fecffdf7e5149cfb6a0aed21a8b3db5ff6` |
| skyfield/data/iers.npz | `c7d7536d898dfa9f8cd43e8044ff51e108cc8289675a13fee9822010a1c4935c` |
| skyfield/data/nutation.npz | `db231254da3bcbef24faa994eadb80f378d39460aa407026c156e6627c30f11a` |
| src/terms.rs (LF) | `069594a9a153386c8476c6e0f14d1e0dd911b98460259b338de11ec36a79a8d7` |

The generator checks spacing and evaluates the longitude half a second
before and after every stored instant to verify the rounding. These checks
use the same model as generation.

For an external check, we compared every term in the National Astronomical
Observatory of Japan's [2024](https://eco.mtk.nao.ac.jp/koyomi/yoko/2024/rekiyou242.html),
[2025](https://eco.mtk.nao.ac.jp/koyomi/yoko/2025/rekiyou252.html) and
[2026](https://eco.mtk.nao.ac.jp/koyomi/yoko/2026/rekiyou262.html) almanacs.
Subtracting nine hours from the printed Japan Standard Time gives UTC.
The largest absolute differences from the displayed minute were 30, 29 and
30 seconds respectively. Lichun alone differed by 0 seconds in
[1990](https://eco.mtk.nao.ac.jp/koyomi/yoko/pdf/yoko1990.pdf) and 23 seconds in
[2000](https://eco.mtk.nao.ac.jp/koyomi/yoko/pdf/yoko2000.pdf).
These samples test agreement at almanac resolution.
