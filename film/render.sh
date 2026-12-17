#!/usr/bin/env bash
# Run from film/. The reference voice and local fonts are listed in README.md.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
mkdir -p work ../web
cargo test --locked
./inputs.sh
./speak.sh
cargo run --release --locked -- audio
./picture.sh
./encode.sh
./mux.sh
