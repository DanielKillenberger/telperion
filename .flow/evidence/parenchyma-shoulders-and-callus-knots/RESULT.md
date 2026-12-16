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

Use the current gallery test in separate checkouts of 1fb7632a1 (0284b36f0 plus spec and tests) and the reviewed d91e3c9a8. Copy the final gallery test module to the first checkout. Use separate Cargo targets and a shared absolute evidence directory. Set SHOULDERS_DIR to that directory's raw/before, then raw/after, and run in each checkout in order.

```sh
telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-render --test umbellate_crown_release_gallery shoulders::gallery -- --ignored --nocapture
```

The first pass saves each camera for the second pass. The files below are local. The full list of absolute paths is raw/PNG-PATHS.txt.

```
raw/{before,after}/{madagascar,african}_{01,07,13,42}_{whole,bare,shoulder,knot}.png
raw/{before,after}/deposit_{0.0,2.0,5.0,10.0,12.0}_{whole,bare,shoulder,knot}.png
raw/{before,after}/focus_{0.2,0.5,0.9}_{whole,bare,shoulder,knot}.png
```

## Continuous lighting on healed callus folds

Visual QA vetoed da7172c34 for steps on Madagascar 13 and 01. On the same RTX cameras, setting only socket contact to zero reduced the 21-pixel peak within 12 rows of the three reported edges to 1.71, 2.68 and 1.52 levels. A separate diagnostic encoded contact, vertical normal and a flat marker derived from the ring station. At seed 13 x=360, the three rows around y=795 gave red 193/156/136, green 165/165/165 and blue 124/132/135. A ring transition changed the curvature estimate despite smooth normals. No corresponding step persisted with the socket contribution removed.

The fix retains the socket shader. The positive callus uses a fifth power of the axial envelope, with the same peak and a longer support. A broader, shallower recessed crescent now reaches zero smoothly at the lower edge. Shoulder sites retain their original cubic envelope. CPU and Hero increase axial sampling on site-bearing runs as the projected radius grows. Forest inserts stations using the second-derivative bound of the combined profile.

Run the gallery command above with `shoulders::knot_continuity` in place of `shoulders::gallery` and SHOULDERS_DIR set to raw/after. These are the maximum absolute changes in adjacent rows averaged over 21 pixels and three colour channels on a 0–255 scale. The last column measures mean absolute row change against the original matched BEFORE. The test requires a peak below 5 and a difference above 1.

| Seed | Strip centre x | Rows | Vetoed peak | Revised peak | Difference from BEFORE |
| --- | --- | --- | --- | --- | --- |
| 13 | 612 | 452–494 | 8.22 | 1.70 | 5.63 |
| 13 | 360 | 775–815 | 13.71 | 2.17 | 12.37 |
| 13 | 830 | 730–865 | 2.46 | 2.03 | 7.99 |
| 01 | 490 | 886–926 | 13.78 | 1.76 | 16.77 |

The four Madagascar knot views also passed a wider visual cross-check. Over 81-pixel windows within the bole (x=305–699, extended to 200–860 on 13), peak row changes went from 4.98, 7.66, 7.03 and 6.16 on BEFORE to 3.95, 7.54, 6.80 and 5.37 on AFTER. Shorter texture features can still have high contrast. Inspection of both sets of macros and the parameter walks found no comparable broad step across uninterrupted bark. Long sharp edges elsewhere included crossing twigs in African 01, deposit 10 and focus 0.5. The narrower regression test is specific to these four regions and cameras.

## GPU time before Hero specialization at 8efacdc41

Whole view on the RTX 3080, seed 1, 120 measured frames per session. The gallery and two additional alternating comparisons gave the following total GPU times on Madagascar. The median of the session p50 values increased by 0.228 ms. The median p95 fell by 0.042 ms.

| Session | Total p50 before → after, ms | Total p95 before → after, ms |
| --- | --- | --- |
| Gallery | 1.876 → 2.133 | 2.773 → 2.406 |
| Revised first | 1.719 → 1.945 | 1.997 → 2.244 |
| Original first | 1.878 → 2.104 | 2.286 → 2.133 |

African total p50/p95 in the gallery went from 2.395/2.419 to 2.407/2.637 ms. Both African repeats and the dormant AFTER gallery timing were marked contended. On two valid dormant comparisons vegetation stayed near 1.53 ms but Hero surfacing increased from 1.145 to 1.276 and 1.147 to 1.326 ms. The unchanged dormant geometry does not establish equal frame cost.

## Angular sweep

The CPU, Hero and Forest executors now use the periodic angular profile. The fourth pass still showed strong broad crescent shadows and excess Hero work. The final profile narrows the affected azimuth, softens the crescent and weights dormant-bud heading by lineage. The Hero executor narrows site lookup once per ring. Each active site occupies 36 bytes in TMW1 and two packed four-vectors in TPK1, plus the run directory. No additional GPU binding. Existing closed shells still intersect.

All 21 focused parenchyma tests passed, including the African scaffold test. This checks RΔθ < Δs using conservative angular sector bounds on relief at both ends of each station pair exceeding 8 cm in base radius. It checks taper on boughs over 8 cm at the first free station and closed indexed edges and finite output on the seed 1 coarse scaffold. All twelve dormant preset hashes matched. Forest vertex readback and both wire round trips passed.

The cockpit browser offered no WebGPU adapter. The headless Vulkan runs against the served pages passed. Studio exercised 12 presets, three views and two timing and orbit sessions. Valley grew 256 trees with 22 uploads during growth, 12 in motion, 33.3 ms moving p95 and no errors during the concurrent local gate. Both Studio orbits reached 16.8 ms p95. These harnesses exercise shipped trees. A Vite hot reload cleared the probe during one Valley session. The final session used stable assets.

## Local gate

The first listing found that occupancy_audit imports the raw path builder directly. Separating geometry preparation from membership repaired that build. The full gate on e331528b2 passed package budgets with dist/telperion.wasm at 1,263,984 of 1,338,000 bytes. The initial PR module passed at 1,264,056 bytes. Seven local RTX failures reproduced at identical values in a separate target using the original 0284b36f0 generator.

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


Main Claude claude-fable-5-2 returned SHIP on 8efacdc41 in round 3. The continuity section and updated reproduction commit address S8. The regression lives in the shoulders gallery module as knot_continuity. Both guards, the 12-preset hash suite, 21 parenchyma tests, 12 without default features, 25 tessellation checks, 30 renderer checks, socket cavity, eight curve comparisons and the asynchronous Forest upload test passed. The revised core module measured 1,264,318 bytes against a ceiling of 1,338,000. The full gate revisited its failed set and reported seven known local baseline failures. The shader inventory passed.

## Hero shader specialization

The revised shader uses one source with a compile-time constant derived from the presence of sites. The WebGPU renderer starts only the ordinary variant at creation. The first site-bearing view triggers the other variant asynchronously. Initial compilation on the headless NVIDIA Ampere adapter took 35 animation ticks in the switching probe. Subsequent switches took one tick each. All four submissions (0, 11.5, 0, 11.5 on a 30-year Oregon white oak) returned a whole frame, scale 1, valid timing and no browser errors. The native test compares CPU and GPU vertices on all four submissions, including reuse of the same curve buffers.

All 64 specialized gallery PNGs matched the 8efacdc41 AFTER SHA-256 checksums, including all four dormant views. The specialized zero-deposit gallery recorded 1.156 ms surfacing and 2.704 ms total median. Active Madagascar recorded 1.967 ms total median and 2.269 ms p95.

### Alternating RTX 3080 runs after specialization

The same two native builds took turns on the same whole-view cameras. Each timing session measured 120 frames. Reported values are milliseconds, original 0284b36f0 generator → specialized generator. Session 2's original dormant result failed the timing harness contention guard and is excluded from comparisons. These runs were collected separately from the pre-specialization table above.

| Capture order | Dormant surfacing p50 | Dormant total p50 | Active Madagascar total p50 | Active Madagascar total p95 |
| --- | --- | --- | --- | --- |
| Original, specialized (gallery) | 1.159 → 1.156 | 2.707 → 2.704 | 1.876 → 1.967 | 2.773 → 2.269 |
| Original, specialized (1) | 1.244 → 1.164 | 2.910 → 2.904 | 1.730 → 2.131 | 2.073 → 2.577 |
| Specialized, original (2) | contended → 1.265 | contended → 3.011 | 1.881 → 1.953 | 2.226 → 2.225 |
| Specialized, original (3) | 1.156 → 1.156 | 2.694 → 2.693 | 1.878 → 2.130 | 1.885 → 2.138 |

The last isolated pair gave 1.1564 → 1.1556 ms dormant surfacing and 2.6944 → 2.6926 ms total. The 0.13–0.18 ms penalty did not recur. The median across the four active Madagascar sessions changed from 1.877 to 2.049 ms (+0.172) for p50 and 2.149 to 2.247 ms (+0.098) for p95. African seed 1 in the final pair measured 2.230 → 2.434 ms p50 and 2.424 → 2.642 ms p95. These are measurements on this machine, not guarantees across devices.

Round 4 returned SHIP on d91e3c9a8. The second timing table addresses S10. For S9, browser validation and memory scopes close as soon as pipeline requests are issued, before waiting for compilation, so an unrelated upload cannot poison the cached result. Both WGSL variants passed shader validation, compilation size checks and the nine curve tests including the new buffer reuse comparison. The gate's failed-set rerun reported three passes and the seven known failures, which prevent a new complete workspace run.
