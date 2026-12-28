# Python and JavaScript

Build one optional adapter from this directory. It uses the same
[offline Rust calculations](../README.md) and bundled IANA zones on both
targets. The adapter has its own lockfile. A Rust consumer of the core
does not need Python, Serde or wasm-bindgen. These source builds are
experimental. No registry package is required for Wanxiang.

The adapter uses computations derived from licensed IAU SOFA software
via sofars. SOFA does not provide or endorse Wanxiang. The Python
wheel and the offline viewer include the [notice](NOTICE-SOFARS.txt).
Keep it and the [digest library notices](NOTICE-SHA2.txt) alongside
standalone web builds.

All birth details and sites in the examples are synthetic test inputs.
Run the build commands from `bindings/`.

## Python

From an activated Python 3.10+ virtual environment with stable Rust, run

```sh
python -m pip install 'maturin>=1.12,<2'
maturin develop --release --locked
```

```python
import json
from wanxiang_bindings import calculate

birth = {
    "local": "2024-02-04T16:30:00",
    "zone": {"iana": "Asia/Shanghai"},
    "clock": {"apparent": 116.4},
    "boundary": "split",
    "luck": "reverse",
}
answer = json.loads(calculate(json.dumps({"chart": birth})))
if "error" in answer:
    raise ValueError(answer["error"])
assert answer["ok"]["pillars"] == ["甲辰", "丙寅", "戊戌", "庚申"]
print(answer["ok"]["luck"]["periods"][0])
```

## Browser and Node

Use the CLI version matching the locked wasm-bindgen crate. Build from
this directory, keeping the generated module and WASM file together.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
RUSTFLAGS="--remap-path-prefix=$(dirname "$PWD")=wanxiang --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo" \
  cargo build --locked --release --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir target/web target/wasm32-unknown-unknown/release/wanxiang_bindings.wasm
cp NOTICE-*.txt target/web/
```

The two path mappings keep local checkout and Cargo cache paths out of
the WASM module. Use paths without spaces for this command. To compare
the digest in a [natal export](../app/README.md#replay-an-export),
keep the compiler, build flags, target and wasm-bindgen versions fixed.
Hash `target/web/wanxiang_bindings_bg.wasm` after running wasm-bindgen.

In a browser module served from the parent of the generated files,
initialize once. The loader fetches the local WASM asset. Calculations
thereafter require no further requests.

```js
import init, { calculate } from "./web/wanxiang_bindings.js";
await init();
const result = JSON.parse(calculate(JSON.stringify({to_lunar: "2033-12-22"})));
if (result.error) throw new Error(result.error);
console.log(result.ok); // {day: 1, leap: true, month: 11, year: 2033}
```

For Node, use an ES module and pass the bytes to the same initializer.
See [test coverage](#test-coverage) for the optional kernel checks.

```sh
printf '{"type":"module"}\n' > target/web/package.json
node tests/node.mjs
```

## Test coverage

Build the [Python extension](#python) and [web module](#browser-and-node)
first. In `bindings/`, run `cargo test --locked` with Python development
libraries available. Then run both smoke tests in the same shell.

| Step | Without a kernel (default CI) | With the [original DE440s file](../docs/luminaries.md#state-sources) |
| --- | --- | --- |
| Set up | `unset DE440S` | `export DE440S=/absolute/path/to/de440s.bsp` |
| [Python](tests/python_smoke.py) | `python tests/python_smoke.py` | `python tests/python_smoke.py` |
| [Node](tests/node.mjs) | `node tests/node.mjs` | `node tests/node.mjs` |

The Python smoke test also [checks](tests/check_docs.py) local documentation
links, the request inventory and dispatch of the JSON examples below.

The default [workflow](../.github/workflows/ci.yml) exercises plain calls,
bad files and missing-kernel errors. It skips successful calls on a verified
handle, including complete natal charts and searches. Setting `DE440S`
enables those smoke cases and [viewer cases](../app/README.md#browser-tests).
The [native kernel tests](../docs/README.md#run-the-examples) also need
`--include-ignored`. With `DE440S` set, optionally set `DE440S_CIVIL`
to the absolute path of the [civil subset](../docs/luminaries.md#civil-subset)
to compare both loaders. The adapter itself reads neither variable.

## JSON calls

Pass one JSON string to `calculate`. Parse the returned string as
`{"ok": value}` or `{"error": code}`. Use the documented encodings.
Do not send positional arrays, duplicate keys or host date objects.

Choose the entry point for each request in Python or JavaScript.

- **Plain** (8) uses module-level `calculate`. A kernel handle returns `invalid_request`.
- **Either** (4) accepts both. Only `luminaries` changes model with the entry point.
- **Kernel** (24) uses `kernel.calculate` after [loading DE440s](#sun-and-moon).
  A valid request through the plain calculator returns `ephemeris_required`.

The table covers all 36 [requests](src/lib.rs). The last column gives
one [possible error](#errors) at a supported entry point. TT means
[Terrestrial Time](#event-time), measured in seconds from J2000 TT.

| Operation | Entry | Input value | Result | Example error |
| --- | --- | --- | --- | --- |
| `chart` | Plain | Birth, clock, boundary and optional rules | Resolved instant, clock label, four pillars, optional details and eight periods | `ambiguous_time` |
| `axes` | Plain | Civil time, site and both corrections | Tropical and Lahiri angles, Earth rotation and dynamical time | `invalid_time_correction` |
| `estimated_axes` | Plain | Civil time and site | Same angles with estimated corrections and model | `undefined_axes` |
| `varga` | Plain | Division, sidereal point and rising longitude | Part, divisional sign and house | `invalid_division` |
| `ziwei` | Plain | Lunar date, hour branch and leap-month rule | Palaces, bureau, stars and optional transformations and ages | `invalid_hour` |
| `to_lunar` | Plain | Gregorian `YYYY-MM-DD` | Integer year, month, day and boolean leap flag | `invalid_date` |
| `to_gregorian` | Plain | Four fields from `to_lunar` | Gregorian `YYYY-MM-DD` | `no_leap_month` |
| `terms` | Plain | Gregorian year as an integer | 24 terms from Xiaohan, each with `longitude` in degrees and `unix_seconds` | `out_of_range` |
| `to_tt` | Either | Civil time and optional corrections | Resolved clock and TT seconds | `nonexistent_time` |
| `from_tt` | Either | TT seconds and zone | Local date and time with the event offset | `clock_gap` |
| `luminaries` | Either | Civil time and optional corrections | Sun, Moon, lunar mansion and quarter using built-in or DE440s positions | `outside_ephemeris` |
| `mean_nodes` | Either | Same as `luminaries` | IERS mean lunar nodes and rates | `invalid_time` |
| `local_events` | Kernel | Greenwich date, site, body, daily clock and horizon | [Altitude contacts and transits](#local-events) | `invalid_event_search` |
| `observe` | Kernel | Civil time, WGS84 site, body ID and orientation | [Airless observation](#observations-from-earth) and station state | `outside_eop` |
| `geometric_state` | Kernel | Target and center IDs, TDB seconds | J2000 position, velocity and distance | `outside_ephemeris` |
| `planets` | Kernel | Same as `luminaries` | Ten directions, rates and motions, lunar mansion and quarter | `unknown_zone` |
| `true_nodes` | Kernel | Same as `luminaries` | Osculating lunar nodes and rates | `invalid_time_correction` |
| `tropical_events` | Kernel | Body ID, TT interval and tropical targets | Stations, crossings and possible tangencies | `invalid_event_search` |
| `lahiri_events` | Kernel | Body ID, TT interval and Lahiri targets | Stations, crossings and possible tangencies | `invalid_event_search` |
| `birth_changes` | Kernel | Site, house system and TT interval | Tropical signs, houses and Lahiri quarter changes | `unsupported_latitude` |
| `indian_natal` | Kernel | Birth, site, node model and optional divisions | Lahiri placements, optional divisions, D1 yogas and divisional strength | `invalid_division` |
| `vimshottari` | Kernel | Birth and year convention | Lahiri Moon and a 120-year cycle of major and minor periods | `invalid_request` |
| `indian_transits` | Kernel | Birth, moving body ID and TT interval | Lahiri D1 sign entries counted from the natal Moon | `invalid_event_search` |
| `indian_events` | Kernel | Same as `indian_transits` | Same entries and a separate list of Lahiri stations | `invalid_event_search` |
| `shadbala` | Kernel | Birth and site | Solar day, six strengths, components and totals for seven planets | `undefined_solar_day` |
| `ashtakavarga` | Kernel | Birth and site | Seven rows, contributor grids, reductions, pindas and raw sign totals | `undefined_axes` |
| `bhava_bala` | Kernel | Birth and site | Twelve house centers, rulers, components and totals | `undefined_solar_day` |
| `western_natal` | Kernel | Birth, site, house system and optional orb | Tropical angles, cusps, ten signs and houses, optional aspects | `undefined_houses` |
| `western_transits` | Kernel | Birth, moving body ID and TT interval | Major aspects to ten tropical natal positions | `invalid_event_search` |
| `solar_returns` | Kernel | Birth and TT interval | Tropical Sun contacts with the natal Sun | `invalid_event_search` |
| `western_progressions` | Kernel | Birth, method, target TT, optional orb and house settings | Ten positions, optional natal aspects and progressed houses | `invalid_aspect` |
| `progression_events` | Kernel | Birth, method, moving body ID and target TT interval | Major contacts with natal positions in target and ephemeris time | `invalid_event_search` |
| `western_synastry` | Kernel | Two births with sites, house system and orb | Cross-chart aspects and reciprocal house placements | `invalid_aspect` |
| `western_composite` | Kernel | Two births with sites, whole-sign or equal houses and orb | Midpoint axes, cusps, bodies and aspects | `invalid_request` |
| `western_davison` | Kernel | Two births with sites, method, house system and orb | Chart at midpoint TT and chosen geographic midpoint | `undefined_midpoint` |
| `composite_transit_chart` | Kernel | Two births with sites, house system, target TT and orb | Moving placements and aspects to a fixed composite | `invalid_aspect` |
| `composite_transits` | Kernel | Two births with sites, house system, moving body ID and TT interval | Exact and grazing contacts with composite bodies and axes | `invalid_event_search` |
| `progressed_synastry` | Kernel | Two births with sites, methods, house system, target TT and orb | Three comparisons with phases and reciprocal overlays | `invalid_event_search` |

For example, `{"terms":2024}` includes Lichun at longitude 315 and
Unix second 1707035228. Calendar conversions use the fixed +08
[calendar dates](../docs/lunisolar.md) irrespective of the birth zone.

### Four Pillars

- Give `local` as `YYYY-MM-DDTHH:MM:SS`, optionally followed by a point
  and one to nine fractional digits. Preserve all digits as text.
- Provide exactly one zone, e.g. `{"iana":"Asia/Shanghai"}` or
  `{"offset_seconds":28800}`. Offsets count integer seconds east of UTC
  between −86399 and 86399. A gap or fold requires a correction or a
  known offset. Zero denotes a known UTC offset.
- Choose `"civil"`, `{"mean":116.4}` or `{"apparent":116.4}` for
  `clock`, using degrees east for the [solar clocks](../docs/solar-time.md).
  Choose `"midnight"`, `"zi_start"` or `"split"` for
  [boundary](../README.md#what-the-clock-means).
- Omit `luck` to skip periods. `"forward"` and `"reverse"` select a
  direction directly. `"male"` and `"female"` apply the
  [year-stem convention](../docs/luck.md). The result gives direction,
  the chosen jie, nominal age and eight pillar/start pairs. Each start
  label retains the original `offset_seconds`. `subday_ns` is the
  remainder within the nominal day, always below 86,400,000,000,000.
- Chart results give floor `unix_seconds` and nonnegative `nanosecond`
  separately. Both fit exactly in JavaScript numbers. The returned
  `clock` is a wall label for day and hour and carries no offset.
  Avoid converting it back into an instant.

### Annotated pillars

For details, provide both the [Earth growth rule](../docs/ganzhi.md)
(`fire` or `water`) and the [punishment rule](../docs/interactions.md)
(`closed_cycles` or `open_chains`). Omit `details` to keep the basic result.

```json
{"chart":{"local":"2016-12-12T08:00:00","zone":{"offset_seconds":28800},"clock":"civil","boundary":"midnight","details":{"earth_growth":"fire","punishment":"closed_cycles"}}}
```

The original `ok.pillars` contains 丙申, 庚子, 戊辰 and 丙辰.
`ok.details.pillars` follows the same order. Each row contains the
position and zero-based pair index, stem, branch, hidden stems, Na Yin
(name and element), xun (first pair index and two void branch indices)
and growth. The `day` stage uses the day stem and the `seated` stage
uses the row's own stem, both against this row's branch. Stem and
branch objects have a zero-based index, element and polarity. All stems,
including hidden ones, carry `ten_god` relative to the day stem.
Here the day row has `growth.day` of `guan_dai` with Fire and `mu` with Water.

`ok.details.interactions` contains `kind` and `positions`, plus `element`
for triples. For this input two Water triples share Year and Month,
then a self-punishment pairs Day with Hour. In directed punishments the
source always comes first. See the [request tests](tests/requests.rs).

### Chart angles

For the viewer's automatic time model use

```json
{"estimated_axes":{"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"},"longitude":121.5,"latitude":31.2}}
```

This returns the same fields as `axes` below plus `ut1_minus_clock_seconds`,
`delta_t_seconds` and [`time_model`](../docs/astronomy.md#estimate-both-offline)
(`historical`, `estimated` or `projected`). The approximate Ascendants
are 138.962484° and 115.109261°. To replay the result use the two
returned corrections in an explicit request for that same instant
and site. The automatic operation rejects supplied corrections.

For explicit corrections use

```json
{"axes":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"longitude":0,"latitude":51.5,"ut1_minus_clock_seconds":0.355,"delta_t_seconds":63.829}}
```

Use the `chart` syntax for `local` and `zone`. Supply geographic longitude
(east positive, preserving binary64 precision) and geodetic latitude in degrees.
The two required corrections are UT1 minus the Greenwich label and TT
minus UT1. The [worked example](../docs/astronomy.md#worked-check)
uses illustrative values. Do not apply a solar clock correction.

The reply gives `unix_seconds`, `nanosecond`, `offset_seconds`,
`gast_deg`, `obliquity_deg`, `tdb_seconds` from J2000.0 and `lahiri_deg`.
Both `tropical` and `lahiri` contain `ascendant`, `midheaven`,
`descendant` and `imum_coeli` in degrees in [0, 360). The Ascendants
here are about 24.29054815° and 0.43732579° respectively.

A latitude outside ±90° gives `invalid_latitude`, a correction with
magnitude at least a day gives `invalid_time_correction`, and a pole
or degenerate horizon gives `undefined_axes`.

### Sun and Moon

```json
{"luminaries":{"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"}}}
```

Use the same time input as `estimated_axes`, without geographic coordinates.
To override both corrections add a `corrections` object containing
`ut1_minus_clock_seconds` and `delta_t_seconds`. The result identifies
the resolved instant, offset, corrections, `time_model` (including
`explicit` for supplied values), `ephemeris` and `lahiri_deg` (offset).
Each of `sun` and `moon` contains `tropical_deg`, `lahiri_deg` (longitude)
and `latitude_deg`. The example gives lunar `nakshatra`
`{"number":15,"name":"Swati","pada":4}`.

The module's `calculate` always uses `builtin` for this request. For
`de440s`, load the [original kernel](../docs/luminaries.md) once and
reuse the handle. It owns a verified copy. Invalid bytes return
`None` in Python or `undefined` in JavaScript. See the [operation
table](#json-calls) for compatible requests. An unavailable time
returns `outside_ephemeris` without switching models.

For the [civil subset](../docs/luminaries.md#civil-subset), use
`load_civil_subset` in either language and check for 16,660,376 bytes
in the browser example. Each loader verifies its own file format and
digest. Both handles identify the model as `de440s`. Only `load_de440s`
provides the full time range.

```python
from pathlib import Path
from wanxiang_bindings import load_de440s
kernel = load_de440s(Path("de440s.bsp").read_bytes())
if kernel is None:
    raise ValueError("Unexpected kernel")
print(kernel.calculate('{"luminaries":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}}}'))
```

In a browser, after initialization, pass a locally selected File.

```js
import { load_de440s } from "./web/wanxiang_bindings.js";
async function readLights(file, input) {
  if (file.size !== 32726016) throw new Error("Unexpected size");
  const kernel = load_de440s(new Uint8Array(await file.arrayBuffer()));
  if (!kernel) throw new Error("Unexpected kernel");
  try {
    return JSON.parse(kernel.calculate(JSON.stringify({luminaries:input})));
  } finally {
    kernel.free();
  }
}
```

### Observations from Earth

This Moon observation uses explicit corrections and zero polar motion.
See the [worked example](../docs/observer.md) for the numerical result.

```json
{"observe":{"local":"2024-01-01T14:00:00","zone":{"offset_seconds":0},"naif":301,"longitude":121.5,"latitude":31.2,"height_m":0,"orientation":{"explicit":{"ut1_minus_clock_seconds":0.008615642,"delta_t_seconds":69.175384358,"xp_arcsec":0,"yp_arcsec":0}}}}
```

Use east-positive longitude and geodetic latitude in degrees, WGS84
ellipsoidal height in meters, and one of the [ten NAIF IDs](#ten-bodies).
IDs 4–9 denote system barycenters. `orientation` requires one choice.

- `explicit` supplies both time corrections in seconds and both pole
  components in arcseconds.
- `{"estimate":{"xp_arcsec":0,"yp_arcsec":0}}` selects the
  [offline clock](../docs/astronomy.md#estimate-both-offline). Replace
  both zeros to supply measured polar motion.
- `iers` supplies [daily records](../docs/eop.md) for the resolved UTC
  date and its successor, even when the local date differs. Only at UTC
  midnight can `tomorrow` be omitted. From the root, `python tools/eop.py
  2016-12-31` produces the `orientation` object in this leap-day example.

```json
{"observe":{"local":"2016-12-31T12:00:00.5","zone":{"offset_seconds":0},"naif":301,"longitude":121.5,"latitude":31.2,"height_m":0,"orientation":{"iers":{
  "source_sha256":"d0d9c214fb11f4d1f9418f4075ec4310005f906674a0c4fa3a28232d4d9dd38d",
  "today":{"mjd":57753,"dut1_seconds":-0.4077601,"xp_arcsec":0.0814,"yp_arcsec":0.263094,"dut1_predicted":false,"polar_motion_predicted":false},
  "tomorrow":{"mjd":57754,"dut1_seconds":0.5912821,"xp_arcsec":0.080504,"yp_arcsec":0.263145,"dut1_predicted":false,"polar_motion_predicted":false}
}}}}
```

The result includes `naif`, `ephemeris`, the resolved clock fields as
in `luminaries`, `tt_seconds`, `xp_arcsec` and `yp_arcsec`. In IERS mode
`time_model` is `iers`. The `iers` object gives the starting `mjd`,
elapsed UTC day `fraction`, `tai_minus_utc_seconds`, both prediction
flags for the contributing samples and the supplied `source_sha256`.
The adapter checks the 64 hexadecimal digits. Only the extraction tool
checks the underlying bytes. A missing day, date mismatch or unsupported
leap schedule gives `outside_eop`. Invalid UT1−UTC, height or pole values
give `invalid_dut1`, `invalid_height` or `invalid_polar_motion`. No fallback.

- `station.position_km` and `station.velocity_km_s` give the geocentric
  station state on GCRS axes, including Earth's rotation.
- `right_ascension_deg` and `declination_deg` refer to the true equator
  and equinox of date. `azimuth_deg` runs east from north and is `null`
  at the poles or a singular direction. `altitude_deg` excludes refraction.
- `range_km` and `light_time_seconds` describe the geometric light path.
  Inspect [`solar_deflection_limited`](../docs/observer.md#solar-alignment)
  before interpreting a direction near solar conjunction.

### Local events

Search one [Greenwich day](../docs/local-events.md) for airless center
crossings, upper-limb contacts or twilight, and local meridian transits.
For civil twilight at longitude 0°, latitude 51.5° N use

```json
{"local_events":{"date":"2024-06-21","naif":10,"longitude":0,"latitude":51.5,"height_m":0,
"orientation":{"estimate":{"xp_arcsec":0,"yp_arcsec":0}},
"altitude_deg":-6,"refraction_deg":0,"radius_km":0}}
```

Supply all three horizon fields. Use a positive `radius_km` for the
upper limb, and `refraction_deg` for a constant upward shift. The
orientation accepts the `estimate` or `iers` shape from [observe](#observations-from-earth).
The latter requires both midnights. Single-instant `explicit` corrections
and local zones are unsupported for this operation.

The result gives `date`, `naif`, `ephemeris`, `time_model`, `duration_seconds`,
`status` and chronological `events`. IERS results include `iers` with the
source digest, opening MJD and each prediction flag combined over the day.
Status is `always_above`, `always_below`, `crossing`, `grazing` or
`unresolved`. Events give `kind` (`rise`, `set`, `grazing`, `upper_transit`
or `lower_transit`), `elapsed_seconds` since midnight, `tt_seconds`,
airless center `altitude_deg` and `solar_deflection_limited`.
The next midnight is excluded. Preserve values ≥86400 during leap insertions.

### Geometric states

```json
{"geometric_state":{"naif":301,"center_naif":399,"tdb_seconds":0}}
```

Use [simultaneous geometric vectors](../docs/luminaries.md#geometric-states)
for inertial coordinates. The instant counts seconds from JD 2451545.0
**TDB**. A `to_tt` result is on a different time scale. The target can
be Earth (399) or a [chart body](#ten-bodies), including system
barycenters 4–9. Choose a center of 0 (solar system barycenter),
10 (Sun) or 399 (Earth). Other IDs give `invalid_request` with a
handle. Times beyond the loaded data give `outside_ephemeris`.

The response echoes the inputs with `ephemeris` set to `de440s`, `frame`
set to `J2000`, two Cartesian arrays `position_km` and `velocity_km_s`
in x, y, z order, and `distance_km`. The example puts the Moon about
402448.64 km from Earth. There is no light-time or apparent-place
correction.

### Ten bodies

```json
{"planets":{"local":"2024-04-01T22:14:00","zone":{"offset_seconds":0}}}
```

Use `kernel.calculate` as above. The module-level function returns
`ephemeris_required` for this request. The response has the same
metadata and `nakshatra` as `luminaries`. In place of `sun` and
`moon` it has a `bodies` array in the [documented order](../docs/luminaries.md#ten-bodies-and-their-motion).
Each entry has the three position fields, `naif`, `tropical_deg_per_day`,
`lahiri_deg_per_day`, `tropical_motion`, `lahiri_motion` and the
`near_sun` caution flag. Each motion is `direct`, `retrograde` or
`unresolved`. In the example Mercury (199) is direct on the first
scale and retrograde on the second.

### Lunar nodes

```json
{"mean_nodes":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}}}
```

With both corrections set to zero, the example uses the clock label
as J2000 TT. Omit `corrections` for automatic time conversion.
Use `mean_nodes` with either entry point. To get `true_nodes` use
`kernel.calculate`. A well-formed `true_nodes` request without
a verified kernel returns `ephemeris_required`.

Both return the [node model](../docs/nodes.md) in `node_model`
(`mean_iers_2003` or `osculating_de440s`), the resolved time fields,
`lahiri_deg` for the offset, and two positions. `ascending` is Rahu
and `descending` is Ketu. Each position has `tropical_deg`,
`lahiri_deg` and zero `latitude_deg`. Both nodes share the same
`tropical_deg_per_day`, `lahiri_deg_per_day`, `tropical_motion` and
`lahiri_motion` at the top level. At J2000 TT, the tropical ascending
node is about 125.040685° for the mean and 123.954063° for the true model.

### Natal placements

Use `kernel.calculate` with the verified DE440s handle. Both requests
take a `birth` object exactly as in `planets`, including optional
`corrections`, plus east longitude and geodetic latitude as in `axes`.
A valid request without a handle returns `ephemeris_required`.
Supply the choice explicitly. No house system or node model is assumed.

```json
{"western_natal":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}},"longitude":0,"latitude":51.5,"house_system":"equal"}}
```

Choose [`whole_sign`, `equal` or `placidus`](../docs/houses.md).
A defined horizon with unavailable Placidus cusps gives
`undefined_houses`. No other system is substituted. The result adds
`tropical` angles, `house_system` and the twelve `cusps_deg` to the
`planets` response. Each body adds `sign` and `house` from its tropical
longitude. The Moon's `nakshatra` retains its Lahiri meaning.

To include [major aspects](../docs/aspects.md), add `"aspect_orb_deg":6`
alongside `house_system`. Supply a number in [0, 10] degrees.
Zero requests exact hits only. Out-of-range numbers give `invalid_aspect`.
The output echoes the limit and adds `aspects`. Among the 45 unordered
pairs of ten bodies, each hit appears once in body array order, with
`a_naif`, `b_naif`, `angle_deg`, actual `orb_deg` and `phase` (`exact`,
`applying`, `separating` or `unresolved`). Omit the option to skip both
fields.

```json
{"indian_natal":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}},"longitude":0,"latitude":51.5,"node_model":"mean"}}
```

Choose `mean` or `true` for both nodes. The output identifies the full
`node_model` as in the node requests. It includes the time, offset and
ephemeris metadata, `lahiri` angles and seven `bodies` from the Sun through
Saturn in `planets` order. Each of `rahu` and `ketu` has its own position
plus the shared rates and motions. Every body, both nodes and
`ascendant` have a `nakshatra` object, `d1_sign`, `d1_house`, `d9_sign`
and `d9_house` from [Lahiri longitudes](../docs/nakshatra.md#d1-and-d9-placements).
Each division counts its own rising sign as house 1. In both requests
signs run from Aries (1) to Pisces (12) and houses from 1 to 12.

Add `"graha_drishti":true` alongside `node_model` to include the
[full D1 targets](../docs/aspects.md#indian-full-graha-drishti) of each
of the seven bodies. The `graha_drishti` array in each body contains
`count`, `sign` and `house` for each target. Match occupants by `d1_sign`.
Omission or `false` skips the arrays. These options belong to their
respective requests and reject explicit nulls.

To request more divisions, add e.g. `"divisions":[10,30,60]` alongside
`node_model`. Every point including both nodes and the Ascendant gains
a `divisions` array in input order. An empty array or omission preserves
the original response. Use distinct [supported D numbers](../docs/nakshatra.md#sixteen-parashari-divisions).
A duplicate or unsupported byte gives `invalid_division`. Null, fractions
and numbers outside 0–255 give `invalid_request`.

For known sidereal longitudes, use **module-level** `calculate` without
a kernel. Both angles must be in [0°, 360°) or the error is
`invalid_longitude`.

```json
{"varga":{"division":30,"longitude_deg":10,"ascendant_deg":35}}
```

The result is `{"ok":{"division":30,"part":3,"sign":9,"house":4}}`.
The same four keys identify each natal division. Part, sign and house
start at 1. D30 has five unequal parts.

Two independent booleans on `indian_natal` request more detail.
Omission or `false` preserves the original response. Explicit nulls
and non-booleans are invalid.

- `"yogas":true` adds a top-level `yogas` array of [D1 placement
  matches](../docs/yogas.md). Each row has a lowercase `yoga` and
  participating `naifs`. An angular match has a single planet. A lunar
  or solar pattern lists the reference body first. No matches gives `[]`.
- `"vimsopaka":true` adds `vimsopaka` to the seven classical bodies only.
  Each has `shadvarga`, `saptavarga`, `dashavarga` and `shodashavarga`
  [scores out of 20](../docs/strength.md). Its nested `divisions`
  always gives all 16 terms in ascending order, independent of the
  placement selection. Each term gives `division`, `sign`, `lord_naif`
  and unweighted `points`.

```json
{"indian_natal":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":0,"latitude":51.5,"node_model":"mean","yogas":true,"vimsopaka":true}}
```

The example gives `sunapha` with IDs 301 and 299 and `vosi` with IDs
10 and 299. The Sun's `shodashavarga` is 12.475.

### Six strengths

Use a verified handle with a birth record and coordinates. No node
model is needed. The [calculation profile](../docs/shadbala.md)
defines the thresholds, geometric solar day and polarity choices.

```json
{"shadbala":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":0,"latitude":0}}
```

Alongside birth timing, `birth_tt_seconds`, `lahiri_deg` and `lahiri`
axes, `clock` supplies the local solar `sunrise_date`, `apparent_hour`,
`sunrise_tt_seconds`, `sunset_tt_seconds` and `next_sunrise_tt_seconds`.
Missing required horizon crossings give `undefined_solar_day`.

Each of the seven `bodies` has `naif`, `lahiri_deg`, `declination_deg`,
`benefic`, the five `sthana` and [nine `kala`](../docs/kala.md) terms
with their respective `total`, then `dig`, `chesta`, `naisargika` and
`drik`. Read `total_virupas`, `rupas`, `required_virupas` and `ratio`
directly. Here the Sun's 529.622721 virupas give a ratio of 1.765409.

### Ashtakavarga and house strength

Reuse the `shadbala` input with either operation name below. Both
require a verified handle. Each returns timing information, Lahiri
offset and axes. Both examples use the same synthetic equatorial site.

```json
{"ashtakavarga":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":0,"latitude":0}}
```

[Ashtakavarga](../docs/ashtakavarga.md) returns seven `bodies` with
`naif`, eight rows of `prastara`, `bindus`, `trikona`, `ekadhipatya`,
`rashi_pinda`, `graha_pinda` and `shodhya_pinda`. Read each sign array
from Aries. Contributor order matches the seven bodies with the Ascendant
last. The top-level `sarva` here is
`[25,27,23,25,35,29,29,26,33,26,31,28]`. No solar day is required.

```json
{"bhava_bala":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":0,"latitude":0}}
```

[Bhava Bala](../docs/bhava.md) shares the Shadbala `clock` and
`undefined_solar_day` error. Its twelve `houses` give `house`,
`madhya_deg`, `sign`, `lord_naif`, `adhipati`, `dig`, `drik`,
`total_virupas` and `rupas`. House 1 here has Jupiter as its ruler
and 588.390013 virupas. Invalid quadrants give `undefined_houses`.

### Synastry and midpoint composites

Both [operations](../docs/relationships.md) require a verified handle,
two independent birth sites, one shared house system and an explicit
`aspect_orb_deg` from 0 to 10 inclusive. The output includes each chart's
time information, coordinates, `tropical` axes, `cusps_deg` and `bodies`
(`naif`, `tropical_deg`, `sign`, `house`) under `a` and `b`. Static
`aspects` contain `a_naif`, `b_naif`, `angle_deg` and `orb_deg`, without
an applying or separating phase.

```json
{"western_synastry":{"a":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0}},"longitude":0,"latitude":51.5},"b":{"birth":{"local":"2024-04-01T12:00:00","zone":{"offset_seconds":0}},"longitude":120,"latitude":30},"house_system":"equal","aspect_orb_deg":2}}
```

Synastry checks 100 pairs, including the two Suns (a square here).
Each of the ten `overlays` gives `naif`, `a_in_b` and `b_in_a`. All
three natal house systems are available.

Change the operation key to `western_composite` for the midpoint chart.
It adds top-level `tropical` axes, `cusps_deg` and `bodies`. Its aspects
compare the 45 distinct pairs within those ten bodies. The example
gives a composite Sun at 326.307359°. Choose `equal` or `whole_sign`.
A Placidus composite gives `invalid_request`.

### Relationship timing

These [four requests](../docs/davison.md) use the same two birth sites
as synastry and a verified handle. Times are TT seconds from J2000.
An orb is required in [0°, 10°] except for the exact transit search.

```json
{"western_davison":{"a":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":121.5,"latitude":31.2},"b":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":-74,"latitude":40.7},"house_system":"equal","method":"uncorrected","aspect_orb_deg":2}}
```

Choose `uncorrected` or `spherical`. The Davison result includes both
input times (`a_tt_seconds`, `b_tt_seconds`), midpoint `tt_seconds`,
`longitude`, `latitude`, `tropical` axes, `cusps_deg`, `bodies` with
`tropical_deg_per_day`, and natal-style `aspects` with phase. It uses
all three natal house systems. The spherical method can return
`undefined_midpoint` near antipodes or `undefined_axes` at a pole.

```json
{"composite_transit_chart":{"a":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":121.5,"latitude":31.2},"b":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":-74,"latitude":40.7},"house_system":"equal","target_tt_seconds":760650954.022,"aspect_orb_deg":1}}
```

The snapshot gives ten moving `bodies` in the composite houses and
`aspects` with moving `naif`, `angle_deg`, `orb_deg` and `phase`.
Each aspect or event names its fixed target by `composite_naif` or
`axis` (`ascendant`, `descendant`, `midheaven`, `imum_coeli`).

```json
{"composite_transits":{"a":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":121.5,"latitude":31.2},"b":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":-74,"latitude":40.7},"house_system":"equal","naif":10,"start_tt_seconds":760650950,"end_tt_seconds":760650960}}
```

This search returns the moving `naif` and `events` with `kind`,
`tt_seconds`, `longitude_deg`, `angle_deg` and the target. The example
contains the Sun conjunct the composite Sun. Both composite operations
accept `whole_sign` and `equal` only. A Placidus request is invalid.

```json
{"progressed_synastry":{"a":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":121.5,"latitude":31.2},"b":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"longitude":-74,"latitude":40.7},"house_system":"equal","method":"secondary","angle_method":"naibod_ra","target_tt_seconds":322178852.16,"aspect_orb_deg":3}}
```

Choose `secondary` or `solar_arc` and `naibod_ra` or `solar_arc_mc`.
The two [progressed charts](../docs/progressions.md) appear under `a`
and `b`, including angles and cusps. Each comparison gives `overlays`
and `aspects` with phase. `a_to_b` compares progressed A to natal B.
In `b_to_a`, the first operand (`a_naif` and the first body in `a_in_b`)
is progressed B and the second is natal A. `both` compares progressed
A with progressed B. The example gives 11, 15 and 17 hits respectively.
A target before either birth returns `invalid_event_search`.

### Event time

The plain calculator and the kernel handle accept these calls.
The examples give the same instant, with offset −18000 seconds.

```json
{"to_tt":{"local":"2024-04-01T17:14:30","zone":{"iana":"America/Chicago"}}}
```

```json
{"from_tt":{"tt_seconds":765281739.184,"zone":{"iana":"America/Chicago"}}}
```

Use the `luminaries` input for `to_tt`, including optional corrections.
Use `from_tt` for an event or a period boundary on the [automatic clock](../docs/astronomy.md#event-time).
Both return `tt_seconds`, `local`, `offset_seconds`, `unix_seconds`,
`nanosecond`, `time_model`, `ut1_minus_clock_seconds` and `delta_t_seconds`.
The inverse preserves the supplied `tt_seconds`. It accepts no explicit
corrections. Use the resolved `offset_seconds` as the zone when
re-entering a repeated local time.

Forward conversion checks the local year. The inverse checks both
the TT search dates and the resulting local year. Near either end a
valid civil input may give a TT value outside the search. The inverse
returns `clock_gap` at the 1972 model gap and `leap_second` in a positive
leap second. Keep the TT value even when the local label is unavailable.

### Birth-time windows

Pass the two resolved TT times and the site to the DE440s handle.
The plain calculator reports `ephemeris_required`.

```json
{"birth_changes":{"start_tt_seconds":0,"end_tt_seconds":800,"longitude":0,"latitude":51.5,"house_system":"whole_sign"}}
```

Choose `whole_sign`, `equal` or `placidus`. Use at most 86,400 TT
seconds. A longer or invalid interval gives `invalid_event_search`.
Valid geographic latitudes outside ±66° give `unsupported_latitude`.

The result contains `ephemeris`, `house_system` and time-ordered
`changes`. Each row gives `tt_seconds`, `naif` (null for the ascendant),
`kind` (`tropical_sign`, `house` or `lahiri_pada`), one-based
`before` and `after`, and `grazing`. If grazing is true, treat the two
labels as candidates. See [D1/D9 decoding and timing limits](../docs/events.md#birth-time-windows).
In this example the rising sign changes near 703.655 TT seconds.
All ten whole-sign house changes share its time.

Set the optional boolean `include_placements` to `true` for decoded
`before_placement` and `after_placement` on each `lahiri_pada` row.
Each contains one-based `number`, `pada`, `d1_sign` and `d9_sign`. Both
original quarter numbers remain present. Omit the option or pass `false`
for the original response.

### Timelines

Use `kernel.calculate` with the verified DE440s handle for the following
operations. A parsed request to the plain module gives `ephemeris_required`.

```json
{"tropical_events":{"naif":199,"start_tt_seconds":765281139,"end_tt_seconds":765282339,"targets_deg":[27.2186187]}}
```

Use one of the ten `planets` IDs and **TT seconds from J2000 TT**.
See [interval limits, search method and grazing cases](../docs/events.md).
Both bounds and the array are required. An empty array requests only
stations. Unknown integer IDs and invalid search ranges or targets
give `invalid_event_search`. The result has `ephemeris`, `naif` and
time-ordered `events` with `tt_seconds`, `longitude_deg` and `kind`.
This example gives `direct`, `station_retrograde` and `retrograde`.
The other kinds are `station_direct` and `grazing`.
Use `lahiri_events` with the same fields for targets fixed in the
Lahiri zodiac. The moving origin affects both crossings and stations.

For either fixed-target search, set `include_signs` to `true` to add
`sign` to each event. It is the one-based sign entered on a direct or
retrograde passage at a multiple of 30°, and `null` for all other events.
Omit the option or pass `false` for the original event rows.

For [transits and returns](../docs/events.md#western-transits-and-solar-returns),
replace `targets_deg` with the `birth` input used by `vimshottari` below.
Omit `naif` on `solar_returns`. The following synthetic examples set
both corrections to zero so the birth label denotes J2000 TT.

```json
{"western_transits":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"naif":199,"start_tt_seconds":762523200,"end_tt_seconds":770472000}}
```

Change the operation to `indian_transits` to find Mercury's Lahiri sign
entries in the same window. For the same result with an additional
`stations` array, use `indian_events`. Each station has `tt_seconds`,
`longitude_deg` and `kind` equal to `station_direct` or `station_retrograde`.
This uses one search for both arrays.

The following return search includes two passages.

```json
{"solar_returns":{"birth":{"local":"2000-01-01T12:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"start_tt_seconds":757339200,"end_tt_seconds":788961600}}
```

These responses add the birth clock fields and birth `lahiri_deg`
to the event response. The top-level `naif` identifies the moving body
(10 for returns). Rows contain only contacts. The extra fields depend
on the operation.

| Operation | Fields on each event |
| --- | --- |
| `western_transits` | `natal_naif` and `angle_deg` (0, 60, 90, 120 or 180) |
| `indian_transits`, `indian_events` | `sign` entered and `from_moon`, both one-based or both `null` for `grazing` |
| `solar_returns` | No extra fields |

For [progressions](../docs/progressions.md), choose `secondary` or
`solar_arc` and use a `birth` as above. Both requests return birth time
metadata, `birth_tt_seconds`, `ephemeris`, `method` and `year_days`
(365.24219). Target times must be on or after birth and in 1900–2052 TT.
Only an exclusive end may reach 2053-01-01. Invalid bounds or body IDs
give `invalid_event_search`.

```json
{"western_progressions":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"target_tt_seconds":322178852.16,"method":"solar_arc","aspect_orb_deg":1}}
```

The snapshot returns `target_tt_seconds`, `progressed_tt_seconds`
(the ephemeris time), `solar_arc_deg` for solar arc only and ten `bodies`.
Rows contain `naif`, `natal_deg`, `tropical_deg`, `sign` and
`tropical_deg_per_day` per target day. Optional `aspect_orb_deg` (0–10,
otherwise `invalid_aspect`) adds the orb setting and `aspects` with moving
`naif`, fixed `natal_naif`, `angle_deg`, `orb_deg` and `phase`.

For [progressed axes and cusps](../docs/progressions.md#angles-and-houses)
add a `houses` object to `western_progressions`. Supply the birth site's
longitude and latitude, a natal `house_system` and an independent
`angle_method` of `naibod_ra` or `solar_arc_mc`.

```json
{"western_progressions":{"birth":{"local":"2000-03-18T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"target_tt_seconds":322178852.16,"method":"secondary","houses":{"longitude":180,"latitude":51.5,"house_system":"placidus","angle_method":"solar_arc_mc"}}}
```

The returned `houses` object echoes those four inputs and includes
`armc_deg`, `obliquity_deg`, `tropical` (four angles) and `cusps_deg`.
Each moving body gains a one-based `house`. Omit the object to skip
these fields. Invalid sites and undefined axes or cusps use the same
errors as `western_natal`.

```json
{"progression_events":{"birth":{"local":"2000-02-12T00:00:00","zone":{"offset_seconds":0},"corrections":{"ut1_minus_clock_seconds":0,"delta_t_seconds":0}},"method":"secondary","naif":199,"start_tt_seconds":3585600,"end_tt_seconds":1672574400}}
```

The search returns `naif` and `events` as for `western_transits`. Each row
adds `progressed_tt_seconds`. Use `tt_seconds` for event dates and for
splitting the interval. For example, Mercury passes the sextile to natal
Saturn three times in this interval.

```json
{"vimshottari":{"birth":{"local":"2000-01-01T20:00:00","zone":{"iana":"Asia/Shanghai"}},"year":"gregorian"}}
```

Use the `luminaries` input as `birth`, including optional corrections.
Choose `gregorian` (365.2425 days) or `days_360` (360 days). The result
includes the same time metadata, `ephemeris`, `moon` and `nakshatra`
as `luminaries`, plus `year_seconds` and nine `mahadashas`. Each major
period has nine `antardashas`. At both levels `lord` is a lowercase
[period name](../docs/vimshottari.md), and `start_us` and `end_us` are
signed integer microseconds **from birth**. Both fit exactly in a
JavaScript safe integer. Keep the original birth instant separate.
Zero selects the birth periods under `start_us <= 0 < end_us`.
The first major starts at or before birth. The cycle ends 120 chosen
years after that start. For display, add the signed offset divided
by 1,000,000 to the birth's `to_tt` result in seconds, then call
`from_tt` for the desired zone. Use the original integer offsets for
period membership. A period can extend beyond the available clock range.

### Zi Wei Dou Shu

Choose the [birth date and hour branch](../docs/ziwei.md) before calling
`ziwei`. Pass the four fields from `to_lunar` as `date`. Use the lunar
year even before Lichun. The integer `hour` counts branches from 0 for
子 through 11 for 亥. No clock adjustment or day change is applied.

```json
{"ziwei":{"date":{"year":1984,"month":1,"leap":false,"day":1},"hour":0,"leap_month":"following"}}
```

The twelve `palaces` map names to stem-branch pairs. Here `palaces.life`
and `body` are both `"丙寅"`, and `bureau` is `{"element":"fire","number":6}`.
The `stars` object maps the fourteen major stars and four auxiliary stars
to branch indices using the same scale as `hour`. For example, `stars.zi_wei`
is 9 (酉). See the [full response example](tests/requests.rs).

Always supply `leap_month`. For a leap date, `"repeat"` counts the same
month again and `"following"` advances the count by one. Both retain the
original lunar day and year. The [Python](tests/python_smoke.py) and
[Node](tests/node.mjs) checks show both choices for 2033-12-22.

Optionally add `"transformations":"quan_shu"` inside `ziwei`. Choose
one of `quan_shu`, `dou_shu_juan` and `yun_zhong_qing` according to the
[source table](../docs/ziwei.md#four-birth-year-transformations).
For the 1984 example, `ok.transformations` then contains

```json
{"table":"quan_shu","lunar_year":"甲子","lu":"lian_zhen","quan":"po_jun","ke":"wu_qu","ji":"tai_yang"}
```

Each role names a key in `ok.stars`. Retain the key even when stars
share a branch. Omitting the field skips the lookup. Explicit null
is invalid for both `transformations` and `details`.

For [ten additional star positions](../docs/ziwei.md#ten-additional-placements)
add `auxiliary` with an explicit `horse` choice. This works with or without
`transformations`. Use `birth_year` for the lunar year branch or
`counted_month` for the month under the selected leap convention.

```json
{"ziwei":{"date":{"year":2012,"month":4,"leap":true,"day":1},"hour":3,"leap_month":"repeat","auxiliary":{"horse":"birth_year"}}}
```

Here the additional `ok.auxiliary` field contains

```json
{"horse":"birth_year","stars":{"lu_cun":11,"qing_yang":0,"tuo_luo":10,"tian_kui":3,"tian_yue":5,"di_kong":8,"di_jie":2,"huo_xing":5,"ling_xing":1,"tian_ma":2}}
```

The original `ok.stars` retains its eighteen fields. On this leap
date, choosing `counted_month` puts `tian_ma` at 11 for `repeat` and
8 for `following`. To skip these placements omit `auxiliary` entirely.
An explicit null, missing horse rule or unknown field is invalid.

For [palace age labels](../docs/ziwei.md#palace-age-labels) include
`"limits":"male"` or `"limits":"female"` in the same request. Omit
the field to leave out the result. Null and manual directions are
invalid. The two directions are computed separately.

```json
{"ziwei":{"date":{"year":1984,"month":1,"leap":false,"day":1},"hour":0,"leap_month":"following","limits":"female"}}
```

Here `ok.limits.sex` is `female`, and both `decade_direction` and
`minor_direction` are `reverse`. The `ages` object has the same keys
as `ok.palaces`. Its `life` entry is
`{"decade_start":6,"decade_end":15,"minor_start":9}`. Endpoints
are inclusive. The first minor age repeats every twelve years.
The response provides no dates for transitions.

### Errors

Malformed requests return `invalid_request`. Time errors include
`invalid_time`, `invalid_offset`, `leap_second`, `clock_gap`, `unknown_zone`,
`nonexistent_time`, `ambiguous_time` and `invalid_longitude`.
A signed 32-bit integer `hour` outside 0–11 returns `invalid_hour`.
Other types and values outside that integer range return `invalid_request`.
Date errors include `invalid_date`, `invalid_month`, `no_leap_month`
and `invalid_day`. All operations can return `out_of_range`.
Callers should handle unknown error codes. No error priority across
multiple invalid fields is guaranteed.
