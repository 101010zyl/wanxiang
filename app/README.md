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

The viewer runs in Chinese. It keeps inputs in the page, uses no remote
services or persistent application storage, and can print the result.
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
- **双黄道** compares the [four angles](../docs/astronomy.md) in the
  tropical and Lahiri zodiacs. Use a local date and time, zone or fixed
  offset as for Four Pillars, and coordinates in degrees east and north
  (negative west and south). The example shows 20:00 in Shanghai on
  2000-01-01 at 121.5° E, 31.2° N. The arrows mark one Ascendant on
  both scales. Each column gives its own sign, degrees into the sign
  and full longitude. Sign selection uses the unrounded angle. The table
  truncates readings to 0.001° to keep boundary labels consistent.
  This display precision does not measure physical accuracy.

  The viewer calls [`estimated_axes`](../bindings/README.md#chart-angles)
  and prints the estimated time corrections. Before 1972 the Greenwich
  clock label serves as UT1. Projected dates assume no additional leap
  seconds. The viewer flags latitudes from 66° north or south because
  small input changes can swap the horizon intersections near grazing.
  The poles and degenerate intersections give an error.

The viewer uses the existing Rust operations through the web adapter.
It displays structural results without interpretations.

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
sign boundaries, mobile widths and print styles.
