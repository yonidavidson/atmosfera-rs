#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
# Embed a toggleable caption track for downloads. The site uses the same
# captions and chapter starts as external WebVTT for browser compatibility.
ffmpeg -y -loglevel warning -i work/mobile.mp4 \
  -f f32le -ar 48000 -ac 2 -i work/mix.raw \
  -i ../web/captions.vtt -f ffmetadata -i work/chapters.ffmeta \
  -map 0:v:0 -map 1:a:0 -map 2:s:0 -map_chapters 3 \
  -metadata title="A forecast in your pocket" -metadata artist="ATMOSFERA-RS" \
  -metadata comment="Kennedy Airport, 8 July 2024. Station reports via Iowa Environmental Mesonet. Earth imagery by NASA Earth Observatory. Synthetic English voice by Piper, LJSpeech." \
  -metadata:s:s:0 language=eng -metadata:s:a:0 language=eng -disposition:s:0 0 \
  -c:v copy -af volume=0.7dB -c:a aac -b:a 144k -c:s mov_text -movflags +faststart work/delivery.mp4
./verify.sh work/delivery.mp4
mv work/delivery.mp4 ../web/film.mp4
ffprobe -v error -show_entries stream=codec_name,width,height,nb_frames,duration:format=size:chapter=start_time,end_time -of compact ../web/film.mp4
