# AI-assisted science log

Yoni Davidson specified the scientific question, public project, mobile experience and implementation constraints. OpenAI Codex, based on GPT-6, explored alternatives, designed the forecast, wrote the code and tests, assembled the datasets and documentation, generated cinematic assets in Rust and ran the local validation. No more specific model snapshot or independent development-time measurement is claimed. Narration was synthesized with Piper using the LJ Speech voice. The experiment has not been independently peer reviewed.

## Design decisions

The [research notes and references](../web/method.html) connect the demonstrations to Lorenz, Magnus vapor pressure, Brier scoring, ERA5 and operational data assimilation. The numerical integrations are original Rust implementations of published methods. No forecast package, WRF routine, scientific Python function or professional forecast trajectory was ported. The surface equation and weights are hypotheses created for this laboratory.

We evaluated a grid model as a primary forecast. A five-by-five neighborhood cannot specify the many vertical levels, terrain physics or changing boundary information it would need. Instead the measured test uses a small hourly model, while a separate field demonstrates advection and diffusion with stable explicit steps. The globe is an illustration. A second, separately initialized Lorenz experiment demonstrates chaos.

## What changed after testing

- The July 6 Haifa case failed the freshness rule. Checking the raw reports showed an empty day. The integration suite now requires a clear rejection for that date.
- The 17-member band contained none of the 24 JFK reports. No extra noise was added. The site labels it a sensitivity range and reports coverage.
- Repeating the previous day beat our model at JFK, although persistence did poorly. London and Reykjavík also exposed limits. All remain in the dashboard.
- The NASA projection uses an incremental refinement pass so a dense globe does not have to be completely repainted during every drag. The raw rendering and the incremental result are tested together.
- The film was checked against frozen CSV values, decoded after compression and checked for subtitle and chapter alignment. Narration is synthetic, with no claim of human voiceover.

## What remains open

The forecast needs multi-season out-of-sample evaluation, calibrated probabilities, independent station quality review and physical phone testing. Data coverage is uneven. A short historical result cannot tell us if the parameters generalize or if model complexity helps. The browser comparison is local. Only the separate GitHub Actions workflow can accumulate public trials when configured and running. Future contributions should preregister changes against a held-out interval before comparing them with the current version.
