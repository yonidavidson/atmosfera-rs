#!/usr/bin/env bash
# Keep a high-quality video master for alternate mixes and encodes.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
mkdir -p work ../web
cargo build --release --locked
target/release/atmosfera-film 10
ffmpeg -loglevel error -y -f rawvideo -pix_fmt bgra -video_size 1920x1080 -i work/10.bgra -frames:v 1 -q:v 2 ../web/poster.jpg
target/release/atmosfera-film | ffmpeg -loglevel warning -y -f rawvideo -pix_fmt bgra -s 1920x1080 -r 24 -i - \
  -vf 'scale=out_color_matrix=bt709:out_range=tv,format=yuv420p' \
  -colorspace bt709 -color_primaries bt709 -color_trc bt709 \
  -c:v libx264 -profile:v high -level:v 4.0 -threads 3 -preset fast -crf 19 -g 48 -an work/picture.mp4
