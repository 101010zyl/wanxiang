# Wanxiang offline viewer

For one shared birth record and a four-chart overview, see the
[static reader](reader/README.md). The instructions below build the
standalone file with separate forms and timeline searches.

Build the [web bindings](../bindings/README.md#browser-and-node) with the
locked dependencies. From the repository root, use Python 3.10+ to run

```sh
python app/build.py
```

Open `bindings/target/Wanxiang.html` directly in a modern browser.
Four Pillars, Zi Wei and the built-in Sun and Moon comparison work
with that file alone. Full natal calculations and searches require your local
[DE440s file](#ephemeris-and-motion). The [builder](build.py)
inlines the loader, WebAssembly bytes, styles and license notices from
the local build. Keep the Cargo cache available until the build finishes.
Rebuild the bindings first whenever the Rust code changes. The HTML
under `app/` is a template.

For byte comparisons across checkout paths use the
[reference build](#reference-build) below.

The viewer runs in Chinese. Calculation uses no network or persistent
application storage. An optional link opens JPL's download in a new tab.
Printouts and JSON exports can contain the birth time or window and
coordinates. Keep them private even when the filename contains no
personal details. Use synthetic inputs for examples you share.

## Try the examples

The three tabs have independent inputs and synthetic examples. 载入示例
resets the current tab only. The opening dates are 2016-12-12 for Four
Pillars, 2012-05-21 for Zi Wei and 2000-01-01 for astronomy. Editing
a field clears the result. Use the green button to calculate again.

To compare all four traditions for one **synthetic** record, use
2000-01-01 at 20:00:00 in `Asia/Shanghai` (+08:00), 121.5° E, 31.2° N.
Enter the first two tabs separately. The third already uses this example.

1. In 四柱八字, keep the civil clock and midnight rollover. Read the four
   columns as year, month, day and hour. You should see 己卯 丙子 戊午 壬戌.
2. In 紫微斗数, enter 2000-01-01 and select 戌时. The center shows
   命宫 丙寅 and 身宫 甲戌. Find the 身 marker in the wealth palace (财帛).
3. In 占星排盘, start with 双黄道对照. The built-in model shows the Moon
   in Swati, quarter 4. Load [DE440s](#ephemeris-and-motion) for
   [both natal charts](#natal-charts). The Moon falls in Scorpio in the
   Western wheel and Libra in Indian D1 because the two zodiacs use
   different starting points.

The [design proposal](design.md) describes a shared input form.
For the controls available today, see the [feature guide](../docs/README.md).

## Input conventions

- **四柱八字** accepts a local Gregorian date and time to the second.
  Enter an IANA name or a signed UTC offset such as +08:00 or −04:56:02.
  Use a known offset to disambiguate a repeated time. Enter +00:00 for
  UTC. The viewer rejects −00:00 because the offset is unknown. The default
  uses civil time, midnight rollover, Earth following Fire, closed
  punishment cycles and 仅四柱 (no periods). Select 男命 or 女命 for
  automatic direction by solar year stem. To choose the direction
  directly, select 手动 and then 顺排 or 逆排. The chart identifies the
  choice above the periods. The decade start labels retain
  the birth offset. The age display omits subminute remainders. See
  [the calculation rules](../docs/calculation.md) and [periods](../docs/luck.md).
  A warning appears within one minute of a month boundary including
  Lichun. The minute is a display choice. Actual uncertainty depends on
  the birth record and [time model](../docs/ephemeris.md).
- **紫微斗数** uses the Gregorian date label from the +08 calendar
  and the hour branch you select. Choose the intended date after any
  rollover decision. Conversion to a lunar label precedes the
  [natal calculation](../docs/ziwei.md). Compare the two whole-month
  policies and three sources for the four transformations. The opening
  example uses the repeated leap month and the Quan Shu table.
  On this date changing to Yun Zhong Qing moves the Ke mark from Tian Fu
  to Zuo Fu inside the same palace. The viewer starts with 28 stars and
  the annual horse. Select 月马 for the counted month, or 十八星 for just
  the base set. At a fixed leap policy, switching horse rules can move
  only Tian Ma and leaves the four transformations intact.
  The default 仅本命 skips age labels. Choose 男命 or 女命 to add 大限
  and 小限 to all twelve palaces. The center gives both directions.
  Each interval uses nominal ages. 小限 shows the first age in each
  palace and repeats every twelve years. The page assigns no switch
  dates.
- **占星排盘** uses one time, zone and site for the comparison and
  [both natal charts](#natal-charts). Choose 双黄道对照 to compare
  geocentric positions in the tropical and Lahiri
  zodiacs. The default shows the Sun, Moon and [lunar nakshatra](../docs/nakshatra.md).
  A local DE440s file adds Mercury through Pluto and the motion of all
  ten bodies. Use a local date and time, zone or fixed offset as for
  Four Pillars. Leave both coordinates blank for geocentric results alone.
  To include the [four angles](../docs/astronomy.md),
  supply degrees east and north (negative west and south). The arrows mark
  one Ascendant on both scales, or the Moon when no site was given.

  At 20:00 in Shanghai on 2000-01-01 (121.5° E, 31.2° N), the Moon's
  Lahiri longitude places it in Swati, nakshatra 15, pada 4. The page
  uses full angles for sign, nakshatra and quarter selection and truncates
  displayed longitudes to 0.001°. Time and model errors near a boundary
  can change a label. A notice gives the angular distance when the Sun
  is within 1″ of a sign boundary on either scale, or the Moon within
  20″ of a tropical sign or a Lahiri quarter boundary. Nine quarters
  make one sign. These margins are display choices. They do not bound
  the error.

  The viewer prints the estimated time corrections. Before 1972 the Greenwich
  clock label serves as UT1. Projected dates assume no additional leap
  seconds. The viewer flags latitudes from 66° north or south because
  small input changes can swap the horizon intersections near grazing.
  The poles and degenerate intersections give an error.

The viewer uses the existing Rust operations through the web adapter.
It displays structural results without interpretations.

## Natal charts

On 占星排盘 change 查看内容 to 西洋本命盘 or 印度本命盘. Supply both
coordinates and choose the [local kernel](#ephemeris-and-motion).
Click 排本命盘. To see how the same ray falls in two zodiacs, select
an object with 查看黄经换算 or click its label on the diagram or in
the table. The selected item starts at the Moon. Longitudes are
truncated to 0.001°. All placements use the full precision of the
[natal request](../bindings/README.md#natal-placements).

### Western wheel

Choose [whole sign, equal or Placidus](../docs/houses.md). The opening
selection is whole sign with a 6° orb. Enter a common maximum orb
from 0° to 10° for the [five major aspects](../docs/aspects.md).
If Placidus has no solution, choose another system explicitly.

The ascendant is at the left. Longitudes increase counterclockwise.
Read the exact directions at the dots. Leader lines separate crowded
labels. House sectors narrower than 14° omit the number on the wheel.
The cusp list below always includes all twelve. Each hit appears once
in the lower half of the aspect matrix and once in the accompanying
list, which gives the angle, actual deviation and phase.

For the opening Shanghai example (2000-01-01 20:00, 121.5° E,
31.2° N), the viewer truncates the Sun to 280.368° and the Moon to
223.323°. Their unrounded positions are about 2.955°
from an exact sextile, separating. Whole sign starts the first house
at 120° and gives houses 6 and 4. Equal houses start at the ascendant
near 138.962° and give 5 and 3. The aspect stays the same.

### Indian divisions

Use the [Lahiri origin](../docs/astronomy.md) and select
[mean or true lunar nodes](../docs/nodes.md). The initial choice is
mean nodes with the [south Indian layout](../docs/varga.md).
Switch to the north Indian layout to fix the houses instead of the
signs. Both use the same D1 and D9 positions. Each counts its own
rising sign as house 1. For the Shanghai example the rising signs are
Cancer and Aquarius respectively. The Moon in Swati pada 4 occupies
Libra in D1 and Pisces in D9, houses 4 and 2.

The [D1 aspects](../docs/aspects.md#indian-full-graha-drishti)
list the seven classical bodies as sources, the inclusive count
from each, the target sign and house and any planets or nodes there.
The two nodes have no outgoing aspects under this convention.

### Replay an export

For a synthetic export, use the [Shanghai example](#try-the-examples)
and click 导出 JSON after a successful Western natal calculation.
The browser suggests `Wanxiang-western.json`. The file has
`schema` equal to `wanxiang.natal.v1`, the compiled module's
`wasm_sha256`, the `request` sent to the verified kernel handle and
the unrounded `result` from its `ok` field. To replay in Python or
JavaScript, serialize `request` and pass it to `kernel.calculate`
with the original DE440s. Compare the parsed response's `ok` value
with `result`. Keep the matching program build for exact reproduction.
The layout, selected object, local file path and kernel bytes stay out
of the export.

## Timelines

In 占星排盘 choose 行运与大运时间轴. Enter the birth time, search
endpoints and their common zone. Use the original [DE440s file](#ephemeris-and-motion)
and a browser supporting module workers. No coordinates are needed.
The search accepts up to 366 × 86,400 seconds of terrestrial time (TT).
The start is included and the end excluded. Each endpoint is resolved
independently, so a clock change or leap second can affect the duration.
A gap or ambiguous time needs correction. For a repeated hour, choose
unambiguous endpoints or convert **all** input times to one known offset.
Changing the zone alone can change the birth instant too.

The default moving body is **水星 (Mercury)**. Choose **全部 · 西洋十星与印度七曜**
to search all ten Western bodies and all seven classical Indian bodies.
Selecting Uranus, Neptune or Pluto gives Western transits only. Solar
returns and Vimshottari periods run for every selection.

- 西洋 shows the moving body's exact [aspects to ten natal bodies](../docs/events.md#western-transits-and-solar-returns),
  tropical sign entries and stations. The natal chart orb has no effect.
- 印度 shows Lahiri stations and sign entries for selected classical bodies.
  The sign containing the natal Moon counts as one. The default Mercury
  search in March–May 2024 crosses the Lahiri origin three times, entering
  Aries, Pisces and Aries. A possible tangency carries no sign of entry.
- 返照 always searches for the Sun returning to its birth longitude.
  Show each contact once, even if the Western search finds it too.
  The birth instant itself counts if it falls in the interval.
- 大运 lists [Vimshottari](../docs/vimshottari.md) subperiod starts,
  including the first of each major period. Select 365.2425 or 360 days
  per year. Expand the nine major periods below the table for all 81
  subperiods. The cycle begins at or before birth and covers 120 chosen years.
  The markers identify birth and the search start independently.

### Birth-time sensitivity

Choose 出生时间敏感性, enter a site within 66° of the equator and
choose a Western house system. Adjust the suggested local times to
the possible birth window. The [scan](../docs/events.md#birth-time-windows)
accepts up to 86,400 TT seconds. Split longer civil days, such as a
25-hour day after a clock rollback, into adjacent windows. It compares
moving positions to moving
boundaries, including the ascendant, tropical signs, house changes
and Lahiri quarters with D1 and D9 signs. It excludes nodes and aspects.
Four Pillars and Zi Wei boundaries require separate checks.
For example, from 03:06 to 03:07 UTC on March 20, 2024 at 45.23744609° E,
66° N, the Sun moves from whole-sign house 1 to 2 and back in about four
seconds. All ten houses of the bodies change together when the ascendant
crosses the boundary. Treat separations under 1 ms as unresolved.

### Search results and replay

Sort by the original TT values. The viewer shows the local offset at
each event, truncating to milliseconds. These are numerical labels,
with [model uncertainties](../docs/astronomy.md#event-time). A leap
second, clock gap or unavailable local date leaves a TT label. Astronomy
searches use the intersection with 1900 through 2052 TT. A partial
intersection gives a warning, an empty one an error. The period table
can extend beyond those dates. Filtering affects display and print.
Editing, switching tabs or clicking 取消计算 cancels pending work.

导出 JSON retains the full search. The object contains `schema`
(`wanxiang.timeline.v1` or `wanxiang.sensitivity.v1`), `wasm_sha256` and
`calculations`. Each entry holds a [binding request](../bindings/README.md#timelines)
and its unrounded `result`. Use `to_tt` entries for the two requested
endpoints and, for transits, the birth instant. Replay with the verified
kernel, then use `from_tt` in that zone for display. Both Sun requests
retain the conjunction when selected. The viewer takes it only from
`solar_returns`. Use integer microseconds relative to birth for period
membership. Convert each endpoint relative to birth to the nearest
microsecond before comparing with the half-open periods. Reuse the
original endpoint TT for a matching offset in the table and timeline. Keep tied
events and repeated passages.

For each **selected** classical body, merge the `indian_events`
response's `events` and `stations` by TT. For `birth_changes` the viewer requests
`include_placements` and displays the two returned quarter labels.

### Reference build

The regular build can produce different WASM bytes in different directories.
Cargo includes the location of the parent crate in the compiler's metadata
when that dependency lies outside the bindings workspace. Path remapping
alone leaves those identifiers in the binary.

For stable digests, start at the repository root with a trusted commit
checked out. Use the same OS, toolchain, Cargo cache layout and locked
dependencies. The following Bash commands build `HEAD` offline in a new
directory, leaving uncommitted edits out. Tested on Linux x86-64 with
Rust and Cargo 1.100.1, wasm-bindgen CLI 0.2.131 and Python 3.12.
Install the [web prerequisites](../bindings/README.md#browser-and-node)
and cache the locked dependencies first. Use paths without spaces.

```sh
(
  set -euo pipefail
  work=$(mktemp -d)
  mkdir "$work/source"
  git archive HEAD | tar -xf - -C "$work/source"
  cd "$work"
  cp source/bindings/Cargo.lock .
  printf '%s\n' '[workspace]' 'members = ["source/bindings"]' 'exclude = ["source"]' 'resolver = "3"' > Cargo.toml
  sed -n '/^\[profile.release\]/,$p' source/bindings/Cargo.toml >> Cargo.toml
  cd source/bindings
  export CARGO_TARGET_DIR="$PWD/target"
  export RUSTFLAGS="--remap-path-prefix=$(dirname "$PWD")=wanxiang --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"
  cargo build --locked --offline --release --target wasm32-unknown-unknown
  wasm-bindgen --target web --out-dir target/web target/wasm32-unknown-unknown/release/wanxiang_bindings.wasm
  python3 ../app/build.py
  sha256sum target/web/wanxiang_bindings_bg.wasm target/Wanxiang.html
)
```

Cargo warns that it uses the workspace's release profile. The commands
copy that profile from the bindings and keep both crates under the
workspace directory. Save the printed HTML file before removing the
temporary directory. Compare digests between builds made by this method.

## Ephemeris and motion

The built-in EPV00 / Moon98 approximation runs without a data file.
Some local times at the start of 1900 fall outside its range. For JPL
positions, download the original [de440s.bsp](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp)
once. In the comparison select 日月与行星 · DE440s under 星历.
Both natal charts show the file picker directly. Choose that file.
The viewer checks the size (32,726,016 bytes) and the module verifies
the contents locally. An invalid file stops the calculation. Switching
models leaves the four angles unchanged.

The [ten-body calculation](../docs/luminaries.md#ten-bodies-and-their-motion)
uses the centers of the Sun, Moon, Mercury and Venus (天体中心) and
the system barycenters of Mars through Pluto (系统质心). The first
column gives ecliptic latitude, positive north. Each zodiac column
shows the signed longitude rate in degrees per TT day (°/日). Increasing
longitude gives 顺行 and decreasing longitude gives 逆行. At an absolute
rate of 0.00001°/day or less, the viewer shows 待定 and warns that
the direction is uncertain. A strict inequality marks a resolved rate
that would round to the threshold. A separate warning flags targets within
0.30° of the Sun, where positions and rates can depend on the model
of light deflection.

To see why the columns can differ, try 2024-04-02 at 06:14:00 in
Asia/Shanghai. Mercury moves east more slowly than the Lahiri origin.
It reads 顺行 (+0.000041°/day) in the tropical column and 逆行
(−0.000025°/day) in the Lahiri column.

The viewer reuses a verified file in memory. Switching between single
charts and background searches rechecks it in the destination context.
Selecting a different file, switching to 内置 or restoring the example
discards it. After reloading the page, select the file again.

## Browser tests

With the generated viewer and a local Chromium executable, run

```sh
python -m pip install playwright==1.62.0
node app/test_periods.mjs
CHROMIUM=/absolute/path/to/chromium python app/test_viewer.py
```

Omit `CHROMIUM` to use a previously installed Playwright Chromium.
The [tests](test_viewer.py) load the file in an offline browser context,
watch for network attempts, exercise all three tabs, check recovery from
clock errors, compare two instants one second apart at Lichun and test
sign boundaries, mobile widths, print styles and file selection. The
default tests need no JPL data. Set `DE440S` to the original file's
absolute path to exercise all ten rows, motion near a station, Mercury's
transit, both natal modes, high-latitude recovery, crowded diagrams,
point selection, time searches, cancellation and JSON downloads.
