# Continuous foliage and shoot expansion in UE 5.9

## Annual transitions

[Japanese maple](mapleFinal-sheet.jpg) · [Oregon white oak](oakFinal-sheet.jpg)

The offscreen Vulkan commandlet grew seed 42 to age 8, fixed the view at that height, and recorded ages 9–14 at 1920×1080 with HWRT and Lumen. Each row starts with one successful `StepGrowthYearOnly(1)` and `FinalizeGrowthMesh(true)`, then samples `SetGrowthProgress(i / 6.f)` for i = 0…5. Each tile is one frame. The contact sheets measure changes in the primary view. The hardware ray tracing proxy stays at the committed pose.

For each maple frame, count pixels with R > 45, R > 1.35 G and R > 1.2 B, as a percentage of the whole frame. Take the absolute difference of consecutive percentages, then divide the mean of the five row boundaries by the mean of the other 30 differences. The same-view base measured 0.46493 / 0.00395 = 117.57×. The first transition shader reached 0.4865× but cover dipped early. A square-root lift still dipped at 0.5321×. The final shader opens leaves earlier and postpones loss.

The maple's final mean absolute changes are 0.051138 percentage points at swaps and 0.087596 within years (**0.5838×**). All 30 within-year differences were positive. The five swap magnitudes were 0.06197, 0.05464, 0.09568, 0.01370 and 0.02971 points. Age 10 progressed through 2.283%, 2.293%, 2.353%, 2.524%, 2.724% and 2.797%.

## Setter and renderer

The game-thread probe wrapped the setter in a scoped allocation counter. Repeated progress cost zero allocations. On changes there were zero Telperion-owned allocations. A separate stack trace identified UE 5.9's internal `GameThread_UpdateMIParameter` render-thread enqueues (2 × 56 bytes, one for `SeasonLeafParams.z` and one for `BarkGrowthFold`). The operator approved this cost. Neither setter touches the mesh, instance buffers or BLAS. Per-year construction and GPU capture are outside the setter timings.

The 48-tree wind corridor ran in real time at **37.82 wall FPS** (1,586.630 ms / 60 frames, 26.444 ms per frame) on RTX 3080, 1920×1080 Vulkan HWRT, Lumen GI and reflections, TSR. The PR #310 grove used `-Hwrt -Brush -Burst -First=240 -Last=336` with each tree finalized at its previous and target ages. All 48 started at fold 1. The game thread advanced all 48 each measured frame through 1/60…60/60 alongside wind. The run warmed 20 frames, saved no frames in the timed interval and drained the pipeline before reading wall time. The material audit reported 27 components, zero fallbacks. The grove logs nine existing project/scalability and Vulkan configuration warnings, separate from material compilation.

## Regression checks

- `cargo fmt --all --check`, core growth transition tests (3), native FFI tests (10), C++17 smoke with warnings as errors (7 sections), `generation_limit_guard` (2) and `compile_size` (2) passed. Adjacent maple summers retain shared keys and equal the existing full-phenology wood and instances. Oak relief and coarse buffers carry finite deltas.
- `npm run build && node scripts/artifact-budgets.mjs` passed. Wasm is 1,330,024 bytes (ceiling 1,338,000). Excluding native key generation at leaf placement saved 3,230 bytes.
- `scripts/ue-visual-qa.sh --skip-cargo --recook-defaults` regenerated all four assets. UE reported zero errors and zero warnings. As on the base, Vulkan separately logs a 512-byte image at shutdown.
- Final `scripts/ue-visual-qa.sh --skip-cargo` passed 14/14 with no material fallback. The clearance sweep passed 22,140 samples. The age-40 oak bark close-up retained deep vertical furrows (normalized gradient 0.143, directional luma change 0.264).

## Inspection

The two 36-tile sheets cover all five swaps. The [maple](mapleFinal-zoom.jpg) and [oak](oakFinal-zoom.jpg) crops compare 5/6, the next 0/6 and 3/6 at four boundaries. The flush spreads toward the tips with the elongating shoots, and interior foliage thins gradually. I saw no leaf group drift free of its shoot or whole-crown flash. Individual fine stems can be subpixel in the sky, so these images do not certify every petiole contact. Retained leaves use the previous pivot and current orientation. Small silhouette and shading changes remain at swaps. Oak green coverage (G > 40, G > 1.05 R and G > 1.15 B) is illustrative, with a ratio of 1.229×. Only the maple red measure sets the timing criterion.

| 36 calls per tree, including six unchanged | Mean ms | Maximum ms |
| --- | ---: | ---: |
| Japanese maple | 0.03444 | 0.09881 |
| Oregon white oak | 0.02275 | 0.03504 |

The separate [brush parity sheet](contact-sheet.jpg) covers frames 490–555 with the PR #310 35 cm collider and growth disabled. I saw no snap-backs in 66 tiles. Both trees' probe rows matched the existing `after.csv` values, with zero penetrations, minimum wood and leaf distances of 51.247 and 36.681 cm and 1.000000× maximum blade stretch. This comparison checks the same deformed vertices and edges as PR #310, before material curl and relief.

## Review check

The first round identified differing axial precision at the last old trunk ring. The new test first measured a spurious −0.1 m shift on an unquantized old relief vertex. It passes after accounting for both distances, including the opposite rounding direction and the growing ring beyond the junction.
Compared all 6,226,768 bytes of primary and coarse wood growth views (counts and offsets) before and after the fix for the two seed-42 trees, ages 8–14. They were identical.
