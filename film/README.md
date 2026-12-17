# A forecast in your pocket

[![The opening orbit, Lorenz trajectories and JFK forecast](preview.webp)](../web/film.mp4)

[Watch or download the film](../web/film.mp4) · [English captions](../web/captions.vtt) · [Chapter track](../web/chapters.vtt) · [Narration only](narration.flac)

A short documentary about one day at Kennedy Airport. The film runs for 2 minutes and 30 seconds. A standalone Rust renderer produces all 3,600 frames at 1920 × 1080. Watching it requires only the delivered media files.

| Start | Chapter | What the camera shows |
| --- | --- | --- |
| 0:00 | Tomorrow on your phone | A dawn orbit and the experiment |
| 0:14 | A moving atmosphere | Illustrative airflow and a numerical grid |
| 0:32 | Kennedy Airport | A location pin and 48 hours of past temperatures |
| 0:49 | Building a forecast | A recurring daily pattern and a 24-hour prediction |
| 1:05 | The butterfly effect | Two integrations of the Lorenz system |
| 1:24 | An ensemble of predictions | Temperature range across 17 runs |
| 1:42 | What actually happened | Held-out hourly reports and the score |
| 2:08 | Your turn | Rust, WebAssembly and AI-assisted development |

## Follow the numbers

The historical replay uses reports archived by the [Iowa Environmental Mesonet](https://mesonet.agron.iastate.edu/request/download.phtml). The cutoff is 8 July 2024 at 13:00 UTC. The last eligible report from JFK was timestamped 12:51 UTC and recorded 85 °F, about 29.44 °C. LaGuardia and Newark reported at the same time. Those two neighbors inform the local temperature gradient. The [forecast code](../src/model.rs) uses up to seven days of history.

[before.csv](before.csv) holds the 49 hourly values plotted up to and including initialization. [reveal.csv](reveal.csv) contains lead hours, the control temperature, the matched observation, and ensemble minimum and maximum, all temperatures in degrees Celsius. The film displays leads 0 through 24. The initial value is excluded from every score. The animated connectors interpolate screen positions between samples. Only completed reports supply data points and numerical readouts.

The control's mean absolute error was 1.30 °C across 24 subsequent reports. Holding the initial temperature constant gave 4.30 °C. At hour 11 the model ran 3.08 °C warm. At hour 24 the ensemble spanned only 0.040 °C. All 24 observations fell outside that range. The range measures sensitivity to four small input changes. It excludes uncertainty about model structure and future forcing. This single hindcast provides no estimate of typical skill.

Recreate the frozen inputs from the repository root using the version that shipped with the film. The replay command also rebuilds the site's historical results.

```sh
cargo run --locked --bin replay
cmp target/before.csv film/before.csv
cmp target/reveal.csv film/reveal.csv
```

The [butterfly animation](src/science.rs) is a separate numerical experiment. It uses the dimensionless system studied in E. N. Lorenz, [Deterministic Nonperiodic Flow](https://wind.mit.edu/~emanuel/Lorenz/EdLorenz/Deterministic_63.pdf), *Journal of the Atmospheric Sciences* 20 (1963), 130–141.

$$
\dot{x}=10(y-x),\quad \dot{y}=x(28-z)-y,\quad \dot{z}=xy-\tfrac{8}{3}z.
$$

Both trajectories start with $y=z=1$. Their initial $x$ values are 1 and 1.0001. Classical fourth-order Runge–Kutta advances each trajectory at step 0.005. The readout is the Euclidean distance in three dimensions. The camera projection changes with time and can hide some separation. Numerical tests check equilibrium and short-time convergence. Rounding and time step can affect the details of long chaotic trajectories.

## Render the film

The reference build used 64-bit Linux, Rust 1.90, Bash, GNU coreutils, Cairo 2, curl, FFmpeg 7.1.6 with libx264 and AAC, and ffprobe. Install [Space Grotesk](https://fonts.google.com/specimen/Space+Grotesk) Bold, [Inter](https://fonts.google.com/specimen/Inter) Regular and [DM Mono](https://fonts.google.com/specimen/DM+Mono) Regular with Fontconfig. Substituted fonts may change title spacing. Check the selected files with `fc-match`.

Run from this directory. To check the existing release without rendering, run `./verify.sh`. It decodes the complete video and audio, checks track formats and duration, and compares the embedded subtitles and chapter starts with the text versions.

The first render fetches three NASA image files and verifies their SHA-256 digests. The narration, score and weather records are available offline.

```sh
cargo test --locked
cargo clippy --all-targets -- -D warnings
./render.sh
```

The script checks the reference voice, renders the mix and titles, streams frames into FFmpeg, makes a two-pass H.264 encode, and verifies that the result decodes. It writes the MP4, JPEG poster and WebVTT files to `../web/`. Scratch files and the high-quality intermediate stay under `work/`. Set `RENDER_THREADS=1` for a lower-memory render. To examine a few frames without making the movie, run `./inputs.sh` then `./preview.sh 10 36 79 111`. To rebuild the animated README preview, run `./teaser.sh` with FFmpeg's `libwebp_anim` encoder available. Compare decoded frames and scientific values across systems. Codec and font versions can change the file bytes.

### Voice, music and provenance

- The English narration is synthetic. The archived [Piper release](https://github.com/rhasspy/piper/releases/tag/2023.11.14-2) used the [high-quality US English LJSpeech voice](https://huggingface.co/rhasspy/piper-voices/blob/main/en/en_US/ljspeech/high/MODEL_CARD). The [LJ Speech dataset](https://keithito.com/LJ-Speech-Dataset/) contains public-domain recordings by Linda Johnson aligned and annotated by Keith Ito. The voice model and synthesis tools are external to the distribution.
- The lossless mono file holds the selected takes in sync with the film. [takes.txt](takes.txt) lists the cue time in seconds followed by the first and exclusive last PCM sample at 22,050 Hz. [subtitles.txt](subtitles.txt) uses manually timed phrase breaks. Tests verify the captions against the transcript.
- [audio.rs](src/audio.rs) synthesizes the original 72 bpm score and effects. Detuned strings, struck tones, filtered noise and a descending bass pulse move through stereo delays. The music drops under the narration. FFmpeg's EBU R128 filter measured the delivered 48 kHz stereo AAC track at −16.4 LUFS integrated, with a −1.8 dB true peak.
- [orbit.rs](src/orbit.rs) projects NASA Earth Observatory's Blue Marble surface and cloud composites and the Black Marble 2016 light map. The illumination, drift, winds and weather grid are illustrative. See [NASA credits and usage guidelines](../docs/earth.md#imagery-and-use). No imagery feeds the prediction.
- The original Rust source uses the project's BSD-3-Clause license. The three typefaces use the SIL Open Font License. External production tools retain their own licenses, including [Cairo](https://www.cairographics.org/) and [FFmpeg](https://ffmpeg.org/legal.html).

### Optional new narration

To synthesize new takes with the same model, install the Piper binary linked above and set `PIPER` to its path. The following commands download the model into the scratch directory. The default render requires neither Piper nor model weights.

```sh
mkdir -p work
base=https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/ljspeech/high
curl -fSL "$base/en_US-ljspeech-high.onnx" -o work/lj.onnx
curl -fSL "$base/en_US-ljspeech-high.onnx.json" -o work/lj.onnx.json
(cd work && sha256sum -c ../voice.sha256)
SYNTHESIZE=1 ./speak.sh
```

Inspect the pauses, listen to the takes and retime captions if necessary. Piper can vary the duration. `./archive-voice.sh` replaces the archived take sheet, dry track and checksums with the reviewed takes. Run `./render.sh` to use them in the film.
