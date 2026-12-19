# Testing the mobile laboratory

Build with `bash scripts/build.sh` and serve `web/` from localhost or HTTPS. Use a fresh browser profile so testing the save and restore flow doesn't affect any personal experiments. Start at `/#home`. No location permission is required for the replays.

## Layout checks

Test 320 × 568, 360 × 640, 390 × 844 and 430 × 900 CSS pixels, then 568 × 320 and 844 × 390. Check portrait and landscape tablets. Cross the 960 px wide-layout breakpoint in both directions. Check that the document fits its viewport, text and units stay together, and the final control can scroll clear of the bottom bar. Inspect long place names, increased font sizes, reduced motion and safe areas. Desktop frame sizes simulate available space. They do not reproduce a phone's virtual keyboard, sensor, cutout, thermal constraints or browser chrome.

## Interaction checks

1. On Start, tap the city field. It moves near the top. Type a partial name, then Cancel. Late results must never start a run. Try a city and check the actual reporting station, its distance and time. Deny the one-time location request and confirm manual search is still available.
2. Open Globe and rotate, zoom, then select a point. Only confirmation should start the forecast. A stale search result must never override a newer choice.
3. Open the London replay at `/#rain`. At 24 hours check the forecast of 16.6°C, measured 17.0°C, endpoint error 0.4°C and mean absolute error 2.14°C. On taller screens the small chart uses the same hourly temperatures. Dots represent available reports. Missing hours have no dots.
4. Choose six hours and open Hourly. The scrubber must end at six hours. Drag left, play, pause and return to Forecast. Confirm the same run and horizon. Check that moving across the graph tracks the touch and that a vertical swipe scrolls the page.
5. Change the perturbations in Butterfly. Compare 17 paths and inspect the resulting ensemble in Hourly. Switch between Hourly, Details and Forecast without losing the selected inputs. Test Back and rotate the device mid-run.
6. Save a replay, go to Locations, open Saved runs and restore it. Confirm the calculation, score, exports and effects toggle under Details. In a live run use Save & track, close and reopen the lab, then verify that its original issue time is preserved.
7. Check the Accuracy comparisons and table, the film, chapter buttons and Method page. Verify that the bottom navigation stays reachable, that sound stops when leaving Film, and that the desktop layout has no mobile bar.
