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

Do not edit src/terms.rs by hand. Follow docs/ephemeris.md for offline regeneration and record the impact of time-scale updates. Use only public, redistributable test sources. Never commit credentials or personal birth data. Do not publish packages or create releases without explicit approval.

M1 covers four pillars and 24 solar terms. Next, evaluate lunisolar conversion, including leap months and the 2033 winter-solstice case, before adding alternate year rules. Avoid adding a workspace or bindings until a second consumer needs them.
