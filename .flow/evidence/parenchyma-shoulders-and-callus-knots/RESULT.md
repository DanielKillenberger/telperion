# Parenchyma shoulders and callus knots

## RTX 3080 comparison

The shoulder rises into the limb and narrows the exposed joint. Madagascar seed 1 at 3 m changed from 0.2623, 0.2176, 0.2131 m to 0.3492, 0.2841, 0.2641 m across the first three stations. A junction line remains visible on some separate shells. The paired views establish improvement, not complete removal of every seam. The lower crease is local and varies with direction. On Madagascar 13 the one-sided fold is clear. Other views show subtle relief or intervening twigs, especially Madagascar 42 and African 7. The African tree combines a fused base with short thick arms.

Each row uses left to right pairs of original and changed renders. Choose whole and bare, or shoulder and mid-bole. The baobab fixtures use the gallery's in-memory parameter sets. No preset was added.

| Rows from top | Whole and bare | Shoulder and mid-bole |
| --- | --- | --- |
| Madagascar age 100, seeds 1, 7, 13, 42 | [Pair](madagascar-whole.jpg) | [Pair](madagascar-shoulder.jpg) |
| African age 29, seeds 1, 7, 13, 42 | [Pair](african-whole.jpg) | [Pair](african-shoulder.jpg) |
| African age 17, seed 1, deposit 0, 2, 5, 10, 12 | [Pair](deposit-whole.jpg) | [Pair](deposit-shoulder.jpg) |
| African age 17, seed 1, focus 0.2, 0.5, 0.9 | [Pair](focus-whole.jpg) | [Pair](focus-shoulder.jpg) |

Deposit is 11.5 and focus 0.90 except where varied. African basitony is 0.65 and crownArrest 0.92. All 128 PNGs are 1024 × 1024 with zero overrun and no error scale increase. All four zero-deposit images compare byte for byte. All 15 active cases returned zero scaffold folds and proximal reversals. The unchanged zero-deposit case still has five pre-existing reversals. The walks show different whole-tree growth and branch selection, not an isolated comparison at a fixed wound.

## Reproduce

Use the current gallery test in separate checkouts of 1fb7632a1 (0284b36f0 plus spec and tests) and the reviewed c9b675e71. Copy the final gallery test module to the first checkout. Use separate Cargo targets and a shared absolute evidence directory. Set SHOULDERS_DIR to that directory's raw/before, then raw/after, and run in each checkout in order.

```sh
telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery shoulders::gallery -- --ignored --nocapture
```

The first pass saves each camera for the second pass. The files below are local. The full list of absolute paths is raw/PNG-PATHS.txt.

```
raw/{before,after}/{madagascar,african}_{01,07,13,42}_{whole,bare,shoulder,knot}.png
raw/{before,after}/deposit_{0.0,2.0,5.0,10.0,12.0}_{whole,bare,shoulder,knot}.png
raw/{before,after}/focus_{0.2,0.5,0.9}_{whole,bare,shoulder,knot}.png
```

## Measured GPU time

Whole view, seed 1, 120 measured frames. Total includes selection, shadows and surfacing. The last African baseline timing was marked contended, so the table uses the preceding valid session at the same whole camera. No claim of a speedup from individual sessions.

| Fixture | Total median before → after, ms | Vegetation median before → after, ms |
| --- | --- | --- |
| Dormant deposit 0 | 2.907 → 2.845 | 1.648 → 1.530 |
| Madagascar | 1.878 → 2.084 | 0.700 → 0.701 |
| African | 2.408 → 2.430 | 1.042 → 0.974 |

The active Madagascar cost increased by 0.206 ms. Narrowing the Hero site search to overlapping stations brought it down from an intermediate 5.027 ms. The dormant measurement showed no increase.

## Angular sweep

The CPU, Hero and Forest executors now use the periodic angular profile. The fourth pass still showed strong broad crescent shadows and excess Hero work. The final profile narrows the affected azimuth, softens the crescent and weights dormant-bud heading by lineage. The Hero executor narrows site lookup once per ring. Each active site occupies 36 bytes in TMW1 and two packed four-vectors in TPK1, plus the run directory. No additional GPU binding. Existing closed shells still intersect.

All 21 focused parenchyma tests passed, including the African scaffold test. This checks RΔθ < Δs using conservative angular sector bounds on relief at both ends of each station pair exceeding 8 cm in base radius. It checks taper on boughs over 8 cm at the first free station and closed indexed edges and finite output on the seed 1 coarse scaffold. All twelve dormant preset hashes matched. Forest vertex readback and both wire round trips passed.

The cockpit browser offered no WebGPU adapter. The headless Vulkan runs against the served pages passed. Studio exercised 12 presets, three views and two timing and orbit sessions. Valley grew 256 trees with 31 uploads during growth, 9 in motion, 16.8 ms moving p95 and no errors. These harnesses exercise shipped trees. A Vite hot reload cleared the probe during one Valley session. The final session used stable assets.

## Local gate

The first listing found that occupancy_audit imports the raw path builder directly. Separating geometry preparation from membership repaired that build. The full gate on e331528b2 passed package budgets with dist/telperion.wasm at 1,263,984 of 1,338,000 bytes. The final module also passed at 1,264,056 bytes. Seven local RTX failures reproduced at identical values in a separate target using the original 0284b36f0 generator.

| Test | Branch and base | Requirement |
| --- | --- | --- |
| bark_resolution grazing Oregon white oak | p95 12.5, mean 2.9454 | p95 ≤ 12 |
| the_log_is_drawn_lying_where_the_fall_put_it | 0 left, 351 right | right > 400 |
| fresh_close_view_sizes_output_without_frame_zero_clipping | 62,438 placements | > 65,536 |
| 12 Mid trees | 15 draw calls | ≤ 14 |
| lobe shade | 0.82 lower transmission | < 0.8 |
| prefix 0.25 | 1.435 coverage ratio | ≤ 1.30 |
| thinning | 0.0512 vs 0.0395 | ≤ 20% difference |

The generator change leaves these unrelated dormant tree targets intact. The shader inventory check also observed an edit to forest_curve.wgsl after the gate binary had compiled. It passed after rebuilding, together with the sparse-ring GPU test, wire tests and shader size guard. The workspace run finished with 1,258 passes, 8 failures and 45 skips. The separate no-geometry run passed 178 tests.


## Review

Main Claude claude-fable-5-2 found two actionable issues in the first round. Both Forest packers now insert stations at relief features and preserve them during simplification. A test exercises the GPU with the boss between two sparse stations. The buried and basal radii and alignment ease continuously as storage approaches zero. A second round on c9b675e71 returned SHIP with no outstanding blocking findings. A short secondary bearer can still have a small offset at a lateral socket. Broader socket resampling is outside this change.

The exhaustive hash test passed on separate targets at 1fb7632a1 and c9b675e71. The former changed only the spec and tests relative to 0284b36f0. It freezes the previously omitted flute seed and the two previously skipped fluted trees.
