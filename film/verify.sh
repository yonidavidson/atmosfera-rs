#!/usr/bin/env bash
# Check the distributed media on a clean clone, without downloading any assets.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
file=${1:-../web/film.mp4}
probe() {
  ffprobe -v error -select_streams "$1" -show_entries "stream=$2" -of csv=p=0 "$file"
}
[[ $(probe v:0 codec_name,width,height,nb_frames) == h264,1920,1080,3600 ]]
[[ $(probe a:0 codec_name,sample_rate,channels) == aac,48000,2 ]]
[[ $(probe s:0 codec_name) == mov_text ]]
[[ $(probe v:0 duration) == 150.000000 ]]
[[ $(probe a:0 duration) == 150.000000 ]]
diff -u chapters.txt <(ffprobe -v error -show_entries chapter=start_time:chapter_tags=title \
    -of csv=p=0 "$file" | awk -F, '{print int($1)"|"$2}')
# FFmpeg omits zero hours when converting an embedded mov_text track to WebVTT.
diff -u <(sed -E 's/(^| )00:([0-9]{2}:[0-9]{2}\.)/\1\2/g' ../web/captions.vtt | sed '/^$/d') \
        <(ffmpeg -loglevel error -i "$file" -map 0:s:0 -f webvtt - | sed '/^$/d')
ffmpeg -v error -xerror -i "$file" -map 0:v:0 -map 0:a:0 -f null /dev/null
echo "Video, audio, English captions and chapter markers verified."
