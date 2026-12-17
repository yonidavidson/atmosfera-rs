#!/usr/bin/env bash
set -euo pipefail
cargo metadata --format-version 1 --locked | jq -r '.packages[]|select(.name!="atmosfera-rs")|.manifest_path' |
while read -r manifest; do
    directory=$(dirname "$manifest")
    echo "=== $(basename "$directory") ==="
    cat "$directory/LICENSE-MIT"
    if [ -f "$directory/LICENSE-UNICODE" ]; then cat "$directory/LICENSE-UNICODE"; fi
    echo
done > web/dependencies.txt
sed -i '${/^$/d;}' web/dependencies.txt
