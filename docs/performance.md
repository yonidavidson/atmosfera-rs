# Measured performance

December 17, 2026. Shared Linux x86-64 executor reporting an AMD EPYC 9V74. Browser tests ran in cloud Chrome. These environments may use different CPU allocations. This is a workload comparison, not a hardware-controlled language speedup.

Both runs use JFK plus two neighbors, the July 8 cutoff, a fresh 72 h forecast, no climatology lookup data, optimized Rust 1.90.0 and scalar f64. One member-hour is one temperature trajectory evaluated at one positive hourly lead. The fit and diagnostic outputs are included. I/O and visualizations are excluded. The tested unit is an hourly evaluation, not a physical model timestep.

| Members | Native ms per run | Native member-hours/s | Browser ms per run | Browser member-hours/s |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.05853 | 1,230,045 | 0.073 | 983,851 |
| 5 | 0.06033 | 5,967,067 | 0.073 | 4,950,000 |
| 17 | 0.10326 | 11,853,306 | 0.115 | 10,643,478 |

Run `cargo run --release --locked --bin benchmark` for the median of seven batches of 1,000 after 100 warmups. Peak resident memory for the measured native process was 2,496 KiB from Linux VmHWM. The browser button times batches of ten for at least 16 ms or 1,000 runs, yielding between sizes. The last single-preview sample used 220, 220 and 140 runs. In a busier sample including eight viewport tabs the corresponding times were 0.160, 0.780 and 0.447 ms. Short browser samples are noisy. Vary tab load, repeat and retain all measurements.

One local preview navigation reached the first chart update in 1,685 ms. The globe painted at 20.1 frames/s over 71 frames before scrolling offscreen. The WASM linear buffer had allocated 14.1 MiB when measured. This excludes browser textures, DOM and video buffers. Linear capacity, peak resident memory and active heap are different quantities. The measurement is for one development session and includes the preview transport. It does not characterize GitHub Pages or phone hardware.

Chrome checks used 320, 360, 390, 430, 768, 1024, 1440 and 2560 CSS pixel iframe widths. Scrollbars consumed 15 px in that browser. No document-level horizontal overflow occurred. Checked replay scores, saving, city lookup, current airport reports, grid fallback, pressure and temperature maps, Lorenz animation, 180-minute transport, video chapter seeking and film playback. See [phone](atmosfera-mobile.jpg), [desktop](atmosfera-desktop.jpg) and [ensemble](atmosfera-ensemble.jpg). These were viewport simulations. iOS Safari, physical Android, battery use and thermal limits have not been measured.

## Why the CPU

No GPU compute is dispatched. The small branch-heavy forecast completes far below a frame budget in the measured browser. Shipping WebGPU buffer layouts and readback, or a multithreaded WASM runtime needing shared memory headers, would add portability and startup costs. f64 vectorization of trigonometric expressions would need separate agreement tests. No SIMD, worker or GPU speedup is claimed. The heavier globe uses cached projections, batches, adaptive resolution and a particle budget. The browser’s Canvas compositor may itself be accelerated. The scientific inputs and precision stay the same on smaller screens.
