#!/usr/bin/env bash
set -eu
cargo build --locked --release --target wasm32-unknown-unknown --lib
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/atmosfera.wasm
