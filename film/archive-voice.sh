#!/usr/bin/env bash
# Pack reviewed 22.05 kHz mono PCM takes on a 150-second timeline. This also
# provides a synchronized narration-only track for translators and editors.
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
truncate -s 0 work/voice.pcm
truncate -s "$((150 * 22050 * 2))" work/voice.pcm
end=0
while IFS='|' read -r start _; do
    wav="work/$start.wav"
    sample=$(awk -v time="$start" 'BEGIN {printf "%.0f",time*22050}')
    len=$(ffprobe -v error -select_streams a:0 -show_entries stream=duration_ts -of csv=p=0 "$wav")
    if ((sample < end || sample + len > 150 * 22050)); then
        echo "Take starting at $start seconds exceeds its slot" >&2
        exit 1
    fi
    end=$((sample + len))
    printf '%s %s %s\n' "$start" "$sample" "$end"
    ffmpeg -nostdin -loglevel error -i "$wav" -ac 1 -ar 22050 -f s16le - | \
        dd status=none of=work/voice.pcm seek="$((sample*2))B" conv=notrunc
done < narration.txt > work/takes.txt
ffmpeg -nostdin -y -loglevel error -f s16le -ar 22050 -ac 1 -i work/voice.pcm -c:a flac \
    -metadata title="A forecast in your pocket — narration" -metadata artist="Piper / LJSpeech (synthetic)" work/narration.flac
mv work/takes.txt work/narration.flac .
sha256sum narration.flac narration.txt takes.txt > narration.sha256
