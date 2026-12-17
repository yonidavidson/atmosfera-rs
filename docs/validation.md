# Forecast verification

## Reproduce a historical case

Run from the project root with Rust 1.90.0. The committed CSV files cover July 1–14, 2024 UTC. The common cutoff is July 8 at 13:00 UTC. The interactive controls also support July 5–11. Input columns, conversion constants and missing-value filters are explicit in [data.rs](../src/data.rs).

```sh
sha256sum -c docs/archive.sha256
cargo run --locked --bin replay
cmp target/before.csv film/before.csv
cmp target/reveal.csv film/reveal.csv
cargo test --test laboratory --locked
```

The command rebuilds [replay.json](../web/data/replay.json) and the two CSV extracts. Standard library transcendental functions may vary in their last bits across architectures. The numerical regression test allows small floating-point differences.

| Selected location | Airport ID | Matched hours | Model MAE °C | Persistence MAE °C |
| --- | --- | ---: | ---: | ---: |
| New York | JFK | 24 | 1.30 | 4.30 |
| Tel Aviv | LLBG | 24 | 0.59 | 3.17 |
| Pardes Hanna | LLHA | 12 | 0.83 | 1.33 |
| London | EGLL | 24 | 1.67 | 1.58 |
| Reykjavík | BIRK | 24 | 0.76 | 0.75 |
| Singapore | WSSS | 24 | 0.84 | 1.71 |
| Tokyo | RJTT | 24 | 1.10 | 2.33 |
| Dubai | OMDB | 24 | 1.79 | 3.08 |
| Innsbruck | LOWI | 24 | 2.56 | 4.17 |
| San Juan | TJSJ | 24 | 0.45 | 1.60 |

One date per site cannot establish typical skill. Sample windows share weather systems. This table counts only true matches and is not weighted by population, geography or climate. Haifa has only twelve matches. The model lost to persistence in London and Reykjavík. No GFS comparison was frozen for these historical starts.

## Provenance and scoring

[Methodology](../web/method.html) gives the equations. Units are Celsius, hPa, percent, m/s, degrees from north and millimeters. The archive has no uniform guarantee of sensor quality, accumulated precipitation or completeness. A regular METAR is used as a proxy for the airport’s conditions. The 30-minute tolerance matches report times, with ties resolved toward the first report in sorted order. The verification clock is the time of the initial report plus the lead, so publication delays shorten operational lead time.

In an empty scratch clone, use `bash scripts/archive.sh` with an empty web/data directory to query the source again. Existing nonempty CSV files are skipped. Use `bash scripts/history.sh` and `cargo run --bin normals` for the 2019–23 baseline. This downloads about 420,000 station records. It averages month and UTC hour only with at least 30 reports. Archive corrections can change the result. The station catalog comes from [IEM AZOS](https://mesonet.agron.iastate.edu/geojson/network/AZOS.geojson). Regenerate it separately from the scores.

```sh
curl -fsSL https://mesonet.agron.iastate.edu/geojson/network/AZOS.geojson |
  jq -cr '[.features[]|select(.properties.online==true and .geometry.coordinates[0]!=null) | [.id,.geometry.coordinates[1],.geometry.coordinates[0],.properties.elevation,.properties.sname]]' > web/data/stations.json
```

## Scheduled trials

Under repository Settings → Pages choose GitHub Actions. Allow the workflow to write repository contents and deploy Pages. The workflow runs tests on pull requests with read access. Only main can publish. Run **Test, verify and publish** manually once to capture a first forecast, or wait for the scheduled job. Inspect Actions for interrupted runs. Schedules can be delayed or disabled by GitHub.

1. At 13:17 UTC daily and on manual dispatch, fetch all ten stations together from IEM. Filter by station identifier and by a common UTC cutoff fixed before download. Skip insufficient or stale records. Compute and save the 72-hour experiment with the native Rust library, one file per station and six-hour issue slot. Archive a separate GFS comparison if available. The network trial uses single-station inputs consistently.
2. Commit and push the complete issues. Only after push succeeds, write a publication timestamp per issue. A failure between these two stages moves eligibility later on recovery. Never backdate a seal.
3. After issuance and at 01:17, 07:17 and 19:17 UTC, sample a rolling five-day window, storing the first sighting of each station and timestamp. Skip existing records. Provider outages longer than this window can leave permanent gaps.
4. Compare eligible leads to later reports. Their full ±30 minute windows must follow both issue and publication. Write derived [score summaries](../web/data/live.json) and a [relative file index](../web/data/index.json). Index, raw observations, forecasts and seals are published with the site. Results are cumulative through 1, 6, 12, 24, 48 and 72 hours. For each loss accumulator divide abs or signed by n, or take the square root of square divided by n. Missing pairs have n = 0.
5. Push observations and scores, then deploy Pages in that same workflow. Never force-push. Track repository size and Actions status over time. At this resolution retaining every payload indefinitely will eventually require moving older immutable records to versioned archives.

New ledger files use create-new semantics. The workflow rejects staged edits or deletions to previous ledger files. Git history is inspectable but a repository administrator could rewrite it. There is no independent signing authority. The validator records issue and publication separately. A dry run against all ten live endpoints succeeded during development. The local trial has no public seal and is excluded from public scores.

The [first public cycle](https://github.com/yonidavidson/atmosfera-rs/actions/runs/50170562087) used the separate station requests in v0.1.0. Singapore returned HTTP 429 during issuance. Haifa and Tokyo were unavailable during the first observation pass. The [nine forecasts](https://github.com/yonidavidson/atmosfera-rs/commit/7b6c6f0c9dedae62b68c3c7b25e3d1e5eeb4fafd) remain frozen. The validator on main now batches the IEM requests and waits between retries. A retry within the same slot can fill an empty station with a new issue time. It cannot revise another station's forecast or assign the earlier publication time to the new one.

To exercise retrieval outside CI, work in a disposable copy and run `cargo run --bin validate -- issue` and `cargo run --bin validate -- verify`. Unsealed files have no score. The seal command belongs after a successful publication.

## Releasing

Push an annotated tag matching the crate version to run the release workflow. The release includes the Rust crate archive, static distribution, movie, subtitle file and SHA-256 checksums. Package creation does not submit anything to crates.io.
