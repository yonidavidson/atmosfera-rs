#!/usr/bin/env bash
# Animated README preview. Keep the title visible in the first frame for
# readers whose clients display only a still.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
movie=../web/film.mp4
ffmpeg -y -loglevel error \
  -ss 9.75 -t 3.25 -i "$movie" \
  -ss 76.75 -t 3.25 -i "$movie" \
  -ss 111.75 -t 4.50 -i "$movie" \
  -filter_complex \
  '[0:v]scale=640:360:flags=lanczos,fade=t=out:st=3.05:d=0.2[a];[1:v]scale=640:360:flags=lanczos,fade=t=in:st=0:d=0.2,fade=t=out:st=3.05:d=0.2[b];[2:v]scale=640:360:flags=lanczos,fade=t=in:st=0:d=0.2,fade=t=out:st=4.30:d=0.2[c];[a][b][c]concat=n=3:v=1:a=0,fps=12[clip]' \
  -map '[clip]' -an -c:v libwebp_anim -quality 64 -compression_level 4 -loop 0 preview.webp
