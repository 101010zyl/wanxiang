# Working on Wanxiang

Read README.md and docs/calculation.md first. Keep this repository independently buildable. Use stable Rust. Keep conversion and display separate, choose rules per call, and avoid global settings. Include a primary source or derivation for expected values. Preserve a minimal regression when fixing a defect.

Run from the repository root.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked
cargo test --locked --all-features
cargo build --locked --lib --target wasm32-unknown-unknown --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
```

Do not hand-edit src/terms.rs or src/eot.rs. Follow docs/ephemeris.md and docs/solar-time.md for offline regeneration and record the impact of time-scale updates. Use only public, redistributable test sources. Never commit credentials or personal birth data. Do not publish packages or create releases without explicit approval.

M2 adds mean and apparent clocks. Preserve civil compatibility and the instant/label separation. Proptest uses a fixed seed and shrinks failures. Retain the minimal case as a named regression. Evaluate DUT1 and update sensitivity before claiming subsecond physical accuracy. Avoid adding a workspace or bindings until a second consumer needs them.

M2c covers pure Gregorian and Chinese calendar dates on a fixed +08 clock.
Read docs/lunisolar.md before changing event generation or date bounds.
Regenerate src/lunisolar/data.rs offline. Run the Python generator checks,
compare full date mappings and inspect same-day terms and both padding
months. Keep time-of-birth interpretation separate.

M3a adds finite-domain rules. Read docs/ganzhi.md and run
`cargo test --locked --test fundamentals` and `cargo run --example fundamentals`.
Keep cycle validity, directed relationships and display labels separate.
Distinguish membership, rank and seasonal rules. Cite the source of any
new convention and enumerate the full domain under each convention.
