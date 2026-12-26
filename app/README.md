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
- **双黄道** compares the geocentric Sun and Moon in the tropical and
  Lahiri zodiacs. Use a local date and time, zone or fixed offset as
  for Four Pillars. Leave both coordinates blank for the Sun, Moon and
  [lunar nakshatra](../docs/nakshatra.md). To include the [four angles](../docs/astronomy.md),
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

## Sun and Moon models

The built-in EPV00 / Moon98 approximation runs without a data file.
Some local times at the start of 1900 fall outside its range. For JPL
positions, download the original [de440s.bsp](https://ssd.jpl.nasa.gov/ftp/eph/planets/bsp/de440s.bsp)
once, select 本地文件 · JPL DE440s under 日月星历 and choose that file.
The viewer checks the size (32,726,016 bytes) and the module verifies
the contents locally. An invalid file stops the calculation. The selected
model affects only the Sun, Moon and lunar nakshatra.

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
tests need no JPL data.
