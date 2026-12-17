#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
mkdir -p work
if [[ ${SYNTHESIZE:-0} == 1 ]]; then
    # Opt in to new takes. A third column overrides the spoken pronunciation.
    while IFS='|' read -r start line spoken; do
        words=${spoken:-$line}
        words=${words//\\/\\\\}
        words=${words//\"/\\\"}
        printf '{"text":"%s","output_file":"work/%s.wav"}\n' "$words" "$start"
    done < narration.txt | "${PIPER:-piper}" -m "${VOICE:-work/lj.onnx}" \
        --length_scale 1.08 --sentence_silence 0.12 --noise_scale 0.58 --noise_w 0.65 --json-input
else
    # Extract selected takes at their original sample boundaries.
    sha256sum --check narration.sha256
    while read -r start first end; do
        ffmpeg -nostdin -loglevel error -y -i narration.flac \
            -af "atrim=start_sample=$first:end_sample=$end" "work/$start.wav"
    done < takes.txt
fi
while IFS='|' read -r start _; do
    ffmpeg -nostdin -loglevel error -y -i "work/$start.wav" \
        -af 'highpass=f=85,equalizer=f=230:t=q:w=1.5:g=-1.8,equalizer=f=2600:t=q:w=1.0:g=1.5,lowpass=f=10500,loudnorm=I=-17:TP=-2:LRA=7' \
        -ar 48000 -ac 1 -f f32le "work/$start.raw"
    echo "$start $(stat --format=%s "work/$start.raw")"
done < narration.txt | awk 'NR>1{print "Start:",s,"duration:",d,"pause:",$1-s-d};{s=$1;d=$2/192000}END{print "End:",s+d}'
