# ATMOSFERA-RS

**A Weather Laboratory in Your Browser**

*Predict the weather. Watch reality disagree.*

[Open the laboratory on GitHub Pages](https://yonidavidson.github.io/atmosfera-rs/) · [Watch the film](https://yonidavidson.github.io/atmosfera-rs/#film) · [Methodology](https://yonidavidson.github.io/atmosfera-rs/method.html) · [Verification](docs/validation.md) · [Performance](docs/performance.md)

[![A forecast in your pocket. Watch the two-minute, thirty-second film](film/preview.webp)](https://yonidavidson.github.io/atmosfera-rs/#film)

[1080p MP4](web/film.mp4) · [Captions](web/captions.vtt) · [Chapters and rebuilding the film](film/README.md)

A thermometer at Kennedy Airport read **29.44°C** on July 8, 2024. How close could a phone get to predicting the next 24 hourly reports?

| Method | Mean absolute temperature error |
| --- | ---: |
| Hold the starting temperature | 4.30°C |
| Same UTC hour in July, 2019–2023 mean | 1.34°C |
| ATMOSFERA local model | 1.30°C |
| Repeat the most recent daily cycle | **1.27°C** |

The simplest daily pattern won this replay. All 24 subsequent reports fell outside our 17-trajectory sensitivity envelope. Those paths measured the effect of small changes to four inputs. They missed uncertainty from later changes in the weather and limitations of the model itself. This is one retrospective case, with no claim of general forecast skill.

![Version 0.1.0 interactive forecast, station verification and persistence at JFK](docs/atmosfera-chart.jpg)

## Try it

On phones, start with **Use my location**, search for a city, or open **Globe**. The bottom bar changes when a forecast opens. **Forecast** shows the latest reading, predicted temperature and score. **Hourly** opens the chart. **Butterfly** lets you vary the inputs. **Details** explains the calculation and includes data sources and exports. [Mobile testing guide](docs/mobile.md)

1. [Choose a location](https://yonidavidson.github.io/atmosfera-rs/#home). Tap **Use my location** to request a one-time browser position. You can also search for a city, enter latitude and longitude, or tap the globe and confirm the point. Check the station name, distance and UTC time. **Local model grid** uses an Open-Meteo estimate near your coordinates.
2. Your browser calculates the forecast automatically. Select a forecast length. Open **Details → See the algorithm & calculation** on a phone to trace the temperature back to the past week’s daily cycle and the current conditions. **Play hours** moves through the existing predictions. **Save & track** pins one live run on this device. A visible, tracked forecast checks for reports every 15 minutes. Reopen the laboratory to resume it. **Locations → Saved runs** holds earlier forecasts.
3. For an immediate comparison, replay [London rain](https://yonidavidson.github.io/atmosfera-rs/#rain), [Reykjavík snow](https://yonidavidson.github.io/atmosfera-rs/#snow) or [Dubai heat](https://yonidavidson.github.io/atmosfera-rs/#heat). The frame reflects the summary temperature and reported weather code. **Atmosphere** in **Details** switches the effect off.
4. [Repeat the film’s JFK experiment](https://yonidavidson.github.io/atmosfera-rs/#jfk). Scrub to hour 11 to see the model run 3.08°C too warm. Open **Butterfly effect** and change a starting error. Choose **Compare 17 paths** to inspect the spread. The separate Lorenz plot shows sensitivity in a chaotic system.
5. Export CSV for the selected horizon or JSON for the full experiment.

[How accurate is the lab?](https://yonidavidson.github.io/atmosfera-rs/#results) The public scorecard pools matched station-hours from prospective runs, with separate comparisons against GFS and holding the initial temperature constant. It measures average absolute error in °C. Results update as reports arrive.

**Location privacy** · The lab rounds device coordinates to 0.01° before selecting an airport locally. Station mode requests data by airport ID and obtains a professional comparison near that airport. Grid mode sends the rounded point to Open-Meteo. Saved runs and exports include the selected point. The lab never watches your movement.

The laboratory runs entirely in Rust compiled to WebAssembly, with HTML, CSS and the generated wasm-bindgen loader. It works without WebGPU, threads, an application backend or API keys. The network supplies weather data. The forecast runs locally. Saved records are scoped to the current browser and website origin.

Original v0.1.0 interface

<img src="docs/atmosfera-mobile.jpg" width="300" alt="Mobile laboratory home"> <img src="docs/atmosfera-ensemble.jpg" width="300" alt="The 17-member sensitivity envelope on a phone viewport">

## What this predicts

The station model estimates a daily cycle from recent history, keeps a decaying local temperature anomaly and adds bounded trend, moisture, pressure and wind-transport terms. It also estimates pressure, relative humidity, wind and an exploratory wet-event probability. A separate regional demonstration integrates advection and diffusion on a frozen 5 × 5 wind field. Neither the demonstration nor the Lorenz solver changes the verified forecast.

A local fit cannot see an approaching front from one instrument. It lacks a vertical atmosphere, boundary forcing and explicit convection. Professional forecasts are captured as separate comparisons in live experiments. Retrospective rows are never supplemented with newly downloaded professional predictions. **Do not use this research software for operational or safety decisions.**

## Architecture

```mermaid
flowchart TD
  A["IEM station reports"] --> C["Cutoff and quality checks"]
  B["Optional modeled grid"] --> C
  C --> D["Rust surface model"]
  D --> E["WASM browser experiment"]
  D --> F["Native scheduled forecast"]
  E --> G["Local snapshots and exports"]
  F --> H["Published prediction ledger"]
  H --> J["Paired verification"]
  G --> J
  K["Later reports"] --> J
  L["Frozen GFS comparison"] --> J
  J --> M["Charts and static scores"]
```

| Component | Where to start |
| --- | --- |
| Station and grid parsing, units, UTC | [data.rs](src/data.rs) |
| Local physics-inspired statistical model | [model.rs](src/model.rs) |
| Upwind transport and Lorenz RK4 | [transport.rs](src/transport.rs) |
| Paired scores, angular error, Brier score | [score.rs](src/score.rs) |
| WASM UI and responsive charts | [ui](src/ui/) |
| Canvas globe, animation and picking | [earth.rs](src/earth.rs) and [texture recipe](docs/earth.md) |
| Forecast history and GitHub Pages | [validator](src/bin/validate.rs) and [workflow](.github/workflows/laboratory.yml) |
| Film renderer and original sound | [film](film/) |

## Build and reproduce

Use Rust 1.90.0 with Cargo, Bash and wasm-bindgen-cli 0.2.105. CI uses Linux. A newer compatible Rust toolchain may work.

```sh
rustup toolchain install 1.90.0 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
rustup override set 1.90.0
cargo install --locked wasm-bindgen-cli --version 0.2.105
cargo test --locked
cargo test --manifest-path film/Cargo.toml --locked
cargo run --locked --bin replay
cmp target/reveal.csv film/reveal.csv
cargo run --release --locked --bin benchmark
bash scripts/build.sh
cargo install --locked simple-http-server
simple-http-server web --ip 127.0.0.1 --port 8000
```

Visit [localhost](http://127.0.0.1:8000/). Any static server serving WASM as `application/wasm` works. GitHub Pages publishes the contents of `web/` after building. No Node toolchain is needed. The movie is already rendered. Rebuilding it is optional.

## Reuse the engine

Use a local path dependency `atmosfera-rs = { path = "../atmosfera-rs" }`. The library crate is named `atmosfera`. From the repository root this example runs an intentionally single-station control.

```rust
use atmosfera::{data::{metar, Normals, DEMO}, model::{forecast, Params}};

fn main() {
    let csv = std::fs::read_to_string("web/data/JFK.csv").unwrap();
    let history = metar("JFK", &csv);
    let run = forecast(&history, &[], DEMO, 24, Params::default(),
                       &Normals::new(), "JFK").unwrap();
    println!("24 h temperature {:.2} °C", run.points[24].t);
}
```

The film’s replay also supplies LaGuardia and Newark. See [replay.rs](src/bin/replay.rs) for exact inputs. Crates.io publication is separate from GitHub releases. No registry credentials are embedded.

## Publishing and collaboration

For a new repository only, [publish.sh](scripts/publish.sh) checks the signed-in GitHub CLI account, refuses an existing destination, creates the public repository, pushes main, enables Pages with GitHub Actions and pushes the v0.1.0 release tag. Review [validation setup](docs/validation.md) for a repository already created.

Read [contribution guidance](CONTRIBUTING.md), [changes](CHANGELOG.md), [AI development notes](docs/ai.md), [data credits and license details](NOTICE.md) and the [BSD 3-Clause license](LICENSE).

![Desktop laboratory and touch-enabled globe](docs/atmosfera-desktop.jpg)
