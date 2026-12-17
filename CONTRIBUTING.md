# Contributing to ATMOSFERA-RS

Start with the [build guide](README.md) and reproduce the JFK case. A useful report includes the browser, viewport, UTC time, station, chosen horizon and whether it was a grid or station run. Remove private coordinates before sharing exports.

Keep simulation and interaction logic in Rust. Regenerate WebAssembly glue with the pinned tool. Keep the engine independent of the DOM. Use explicit units, missing values and reference timestamps. Keep updates to illustrative graphics separate from model changes.

Before a pull request, run the following checks.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --lib --target wasm32-unknown-unknown -- -D warnings
cargo test --locked --manifest-path film/Cargo.toml
bash scripts/build.sh
```

For model changes, name the hypothesis and held-out interval, and report paired baseline results even if skill is negative. Include a stability or regression test. Do not replace published forecasts, adjust old observations to improve scores or silently refresh a historical archive. Preserve the film’s inputs alongside versioned changes.

Review layout at 320, 360, 390, 430, tablet and desktop widths. Check keyboard controls, reduced motion, empty reports, network errors, saved runs and accessible chart readouts.
