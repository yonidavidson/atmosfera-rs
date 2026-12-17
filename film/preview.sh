#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
cargo run --release -- "$@"
for n; do
  ffmpeg -loglevel error -y -f rawvideo -pix_fmt bgra -video_size 1920x1080 -i work/$n.bgra -frames:v 1 -vf scale=854:-2 -q:v 2 work/$n.jpg
done
