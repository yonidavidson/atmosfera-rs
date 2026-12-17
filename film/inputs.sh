#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
mkdir -p work
cd work
base=https://assets.science.nasa.gov/content/dam/science/esd/eo
for texture in land_ocean_ice cloud_combined; do
    test -s "$texture.jpg" || curl -fSL "$base/content-feature/bluemarble/images/${texture}_2048.jpg" -o "$texture.jpg"
done
test -s lights.jpg || curl -fSL "$base/images/imagerecords/144000/144897/BlackMarble_2016_01deg_gray.jpg" -o lights.jpg
sha256sum -c ../assets.sha256
ffmpeg -loglevel error -y -i land_ocean_ice.jpg -vf 'scale=4096:2048:flags=lanczos,unsharp=5:5:0.8' -f rawvideo -pix_fmt rgb24 day.bin
ffmpeg -loglevel error -y -i cloud_combined.jpg -vf 'scale=4096:2048:flags=lanczos,unsharp=5:5:1.1' -f rawvideo -pix_fmt gray cloud.bin
ffmpeg -loglevel error -y -i lights.jpg -vf 'scale=4096:2048:flags=lanczos' -f rawvideo -pix_fmt gray lights.bin
