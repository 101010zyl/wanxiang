# Wanxiang offline viewer

Build the [web bindings](../bindings/README.md#browser-and-node) with the
locked dependencies. From the repository root, use Python 3.10+ to run

```sh
python app/build.py
```

Open `bindings/target/Wanxiang.html` directly in a modern browser.
Only that file is needed to run the viewer. The [builder](build.py)
inlines the loader, WebAssembly bytes, styles and license notices from
the local build. Keep the Cargo cache available until the build finishes.
Rebuild the bindings first whenever the Rust code changes. The HTML
under `app/` is a template.

The viewer runs in Chinese. Calculation uses no network or persistent
application storage. An optional link opens JPL's download in a new tab.
A saved printout contains the chart, its date and any displayed coordinates.
The tabs have independent inputs. Editing a field clears the last result.
Use the green button to calculate again or 载入示例 to restore the example.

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
- **双黄道** compares geocentric positions in the tropical and Lahiri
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

## Ephemeris and motion

The built-in EPV00 / Moon98 approximation runs without a data file.
Some local times at the start of 1900 fall outside its range. For JPL
positions, download the original [de440s.bsp](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp)
once, select 日月与行星 · DE440s under 星历 and choose that file.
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

The viewer reuses a verified file in memory for subsequent calculations.
Selecting a different file, switching to 内置 or restoring the example
discards it. After reloading the page, select the file again.

## Browser tests

With the generated viewer and a local Chromium executable, run

```sh
python -m pip install playwright==1.62.0
CHROMIUM=/absolute/path/to/chromium python app/test_viewer.py
```

Omit `CHROMIUM` to use a previously installed Playwright Chromium.
The [tests](test_viewer.py) load the file in an offline browser context,
watch for network attempts, exercise all three tabs, check recovery from
clock errors, compare two instants one second apart at Lichun and test
sign boundaries, mobile widths, print styles and file selection. The
default tests need no JPL data. To also check all ten rows, motion
near a station, Mercury's transit and the two directions above, set
`DE440S` to the path of the original file before running the tests.
