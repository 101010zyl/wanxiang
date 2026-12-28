# Working on Wanxiang

Start with the [examples](README.md) and [architecture](docs/architecture.md).
Keep the crate independently buildable with stable Rust. Choose rules per
call and keep calculation separate from display. Preserve the civil API,
the distinction between instants and clock labels, and the independence
of date conversion from birth times.

## Review a change

| Area | Read | Focused test from the repository root |
| --- | --- | --- |
| Pillars and zone resolution | [Calculation](docs/calculation.md), [term times](docs/ephemeris.md) | `cargo test --locked --features iana --test pillars` |
| Earth rotation, four angles and zodiac origins | [Astronomy](docs/astronomy.md) | `cargo test --locked --features astro --lib --test astro` |
| Event time and local labels | [Time conversion](docs/astronomy.md#event-time) | `cargo test --locked --all-features --test astro` |
| Geocentric positions, motion and lunar mansions | [Positions](docs/luminaries.md), [nakshatra](docs/nakshatra.md) | `cargo test --locked --features astro --test luminaries --test nakshatra` |
| Daily Earth orientation | [IERS samples](docs/eop.md) | `cargo test --locked --features astro --test eop` and `python -m unittest discover -s tools -p test_eop.py` |
| Altitude crossings and meridian transits | [Local events](docs/local-events.md) | `cargo test --locked --features astro --lib local_events` and `cargo test --locked --release --features astro --test local_events --test civil_subset -- --ignored` with DE440S |
| Earth-based observations | [Observer](docs/observer.md) | `cargo test --locked --features astro --lib --test observer` (add `-- --include-ignored` with DE440S) |
| Native natal charts | [Architecture](docs/architecture.md) | `cargo test --locked --features astro --test natal` (add `-- --include-ignored` with DE440S) |
| Houses and divisional placements | [Houses](docs/houses.md), [Sixteen divisions](docs/nakshatra.md#sixteen-parashari-divisions) | `cargo test --locked --features astro --test houses --test nakshatra --test varga` |
| Western major aspects and D1 graha drishti | [Aspects](docs/aspects.md) | `cargo test --locked --features astro --test aspects` |
| Tropical and Lahiri turns, transits and returns | [Events](docs/events.md) | `cargo test --locked --features astro --lib --test events` |
| Secondary progressions and true solar arc | [Progressions](docs/progressions.md) | `cargo test --locked --features astro --lib --test progressions` (add `-- --include-ignored` with DE440S) |
| Birth-time windows | [Changes](docs/events.md#birth-time-windows) | `cargo test --locked --features astro --lib --test events` |
| D1 yoga placements and divisional strength | [Yogas](docs/yogas.md), [Vimsopaka](docs/strength.md) | `cargo test --release --locked --features astro --lib --test yogas --test strength` (add `-- --include-ignored` with DE440S) |
| Six strengths, solar day and relationship charts | [Shadbala](docs/shadbala.md), [Kala](docs/kala.md), [Synastry and composites](docs/relationships.md) | `cargo test --release --locked --features astro --lib --test shadbala --test relationships` (add `-- --include-ignored` with DE440S) |
| D1 sign points and house strengths | [Ashtakavarga](docs/ashtakavarga.md), [Bhava Bala](docs/bhava.md) | `cargo test --release --locked --features astro --lib --test ashtakavarga --test bhava` (add `-- --include-ignored` with DE440S) |
| Davison, composite transits and progressed synastry | [Relationship timing](docs/davison.md) | `cargo test --release --locked --features astro --lib --test relationship_time` (add `-- --include-ignored` with DE440S) |
| Vimshottari periods | [Vimshottari](docs/vimshottari.md) | `cargo test --locked --features astro --test vimshottari` |
| Mean and true lunar nodes | [Lunar nodes](docs/nodes.md) | `cargo test --locked --features astro --test nodes` |
| Mean and apparent clocks | [Solar time](docs/solar-time.md) | `cargo test --locked --all-features --test solar` |
| Calendar dates | [Lunisolar rules](docs/lunisolar.md) | `cargo test --locked --test lunisolar` |
| Start ages, decades and solar periods | [Luck calculation](docs/luck.md) | `cargo test --locked --test luck` |
| Six-line figures and calendar casts | [Yi rules](docs/yi.md) | `cargo test --locked --test yi` |
| Zi Wei natal placements | [Palaces and stars](docs/ziwei.md) | `cargo test --locked --test ziwei` and `cargo run --locked --example ziwei` |
| Structural pairs and triples | [Interactions](docs/interactions.md) | `cargo test --locked --test interactions` and `cargo run --locked --example interactions` |
| Cycles and relationships | [Stems and branches](docs/ganzhi.md) | `cargo test --locked --test fundamentals` and `cargo run --locked --example fundamentals` |

Cite a primary source or derivation for expected values. Proptest uses
fixed seeds and shrinks failures. Preserve a minimal named regression
when fixing a defect. For finite rules, enumerate the domain under each
convention and distinguish membership, rank and seasonal rules.

## Match CI

Run the [workflow](.github/workflows/ci.yml) checks from the repository
root. The core crate tests run natively. Its WebAssembly step checks compilation.

```sh
rustup toolchain install stable --profile minimal --component clippy,rustfmt --target wasm32-unknown-unknown
cargo +stable fmt --all --check
cargo +stable clippy --locked --all-features --all-targets -- -D warnings
cargo +stable test --locked
cargo +stable test --locked --all-features
cargo +stable build --locked --lib --target wasm32-unknown-unknown --all-features
RUSTDOCFLAGS="-D warnings" cargo +stable doc --locked --no-deps --all-features
```

## Check bindings

Use [the separate build instructions](bindings/README.md) inside
`bindings/`. Run `cargo test --locked` there with Python development
libraries available, then `python tests/python_smoke.py` and
`node tests/node.mjs` after building the respective modules. Keep
the root lockfile independent. Do not commit wheels or WASM binaries.

With an original DE440s file, set `DE440S` to its absolute path for
the two smoke tests, viewer tests, [Rust kernel cases](docs/luminaries.md#reproduce-the-example)
and [event regressions](docs/events.md#reproduction).

For the [local viewer](app/README.md), run `node app/test_periods.mjs`, rebuild the web module, run
`python app/build.py` at the root and exercise `python app/test_viewer.py`
with Playwright and Chromium. Keep the generated HTML under the ignored
bindings target directory.

For the [static reader](app/reader/README.md), run `node app/reader/test.mjs`
after the binding build, both with and without the original kernel.

## Regenerate the tables

Never hand-edit the generated Rust files. To check reproducibility,
start with a clean checkout and Python 3.12. After dependency installation
the generators run offline. Generate terms first because the calendar
generator checks their stored dates.

```sh
python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install -r tools/requirements.txt
export OPENBLAS_NUM_THREADS=1
python tools/generate_terms.py
python tools/generate_eot.py
python tools/generate_delta_t.py
python tools/generate_lunisolar.py --audit target/calendar
python -m unittest discover -s tools
git diff --exit-code -- src/terms.rs src/eot.rs src/astro/delta_t.rs src/lunisolar/data.rs
```

For intentional updates, preserve the previous audit before regenerating.
Review changed crossings, same-day terms, both padding months and the full
date mapping. Record the impact of time-scale changes and evaluate DUT1
sensitivity before making subsecond accuracy claims. Run the Rust checks
above after regeneration.

Use only public, redistributable test sources. Keep credentials, personal
birth data and ephemeris binaries out of Git. Do not publish a package or
create a release without explicit approval.

## Coding and review

Follow [Ponytail (full)](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/skills/ponytail/SKILL.md)
for implementation and [Ponytail Review](https://github.com/DietrichGebert/ponytail/blob/c01848810e995f356b91dfcf5d1d24fa8c5dda67/skills/ponytail-review/SKILL.md)
for independent review. Pass these instructions to delegated agents.
Trace affected callers, reuse existing code and make the smallest complete
change. Preserve validation, error handling, security and accessibility.
Test new logic. Reviewers should read the connected code, verify concrete
cases under the expected workload and report the impact, minimal fix
and any gaps in verification. Leave edits to the implementer.
