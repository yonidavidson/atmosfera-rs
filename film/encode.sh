#!/usr/bin/env bash
# Favor smooth gradients and detail during the orbital shots by distributing
# a 150-second bitrate budget across the film in two passes.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
cuts=$(cut -d '|' -f 1 chapters.txt | paste -sd ,)
opts=(-c:v libx264 -b:v 1140k -preset slow -threads 3 -pix_fmt yuv420p
      -profile:v high -level:v 4.0 -g 120 -force_key_frames "$cuts"
      -colorspace bt709 -color_primaries bt709 -color_trc bt709
      -passlogfile work/encode -an)
ffmpeg -y -loglevel warning -i work/picture.mp4 "${opts[@]}" -pass 1 -f null /dev/null
ffmpeg -y -loglevel warning -i work/picture.mp4 "${opts[@]}" -pass 2 work/mobile.mp4
