# Per-leaf verification · 16 December 2026

Base 98fd21bf. RTX 3080, single tree, seed 42. Raw PNGs and logs live in the ignored raw directory. Use the Unreal QA commandlet with --leaf-gallery --age=20 and gallery.mjs with the Vite site on localhost:5284. The browser replays the UE cameras at its fixed 38° field of view with distance adjusted for framing.

## WebGPU

The MergeFoundry browser returned no adapter. Headless Chromium with Vulkan rendered the actual Wasm module. The square front oak used 6,305 instances, 15 draws and 380,625 non-wood triangles both times. The original Wasm, glue and presets were replayed through BASELINE_DIR. All five 120-frame timing sessions per side were valid (raw/{before,after}/webgpu/oregon-white-oak/metrics.json). Shadows were cached. Before vegetation medians were 0.5960, 0.5960, 0.7137, 0.6420 and 0.6513 ms. After medians were 0.6011, 0.7219, 0.6502, 0.6431 and 0.6420 ms. Median vegetation cost rose by 0.0011 ms, from 0.6420 to 0.6431 ms.

## Unreal 5.9

The 1280×720 guard run on the base passed 13/14 at 15.9876 ms per synchronized frame over 120 frames on 40-year oak. The maple macro flagged 2.69% blue pixels against a 1.5% ceiling. Replaying the predicate traced 18,367 of 18,373 flagged pixels to the rightmost 340 columns over the cast ground shadow. The first implementation flagged 2.70% there and its whole maple median was 0.199 against a minimum 0.20. The revised flush term raises young tissue reflectance without changing the authored hue or brightness ranges.

## Checks

The two fast guards, packed wood contact, async streaming in motion, CPU variation and GPU transmission probes passed. The GPU probe checks form, pigment and scaled analytical slopes at 0, 0.5 and 1. Package Wasm weighed 1,232,389 bytes against 1,338,000. TypeScript, 629 node tests, core without default features (206 passed, 7 ignored), the C++ smoke harness and site build passed.

## Gallery

All 60 original PNGs are 1024×1024 under raw/{before,after}/{webgpu,ue}/<preset>/{macro,front,back}.png. Camera text matches byte-for-byte for all five pairs. Each JPEG below shows the baseline above the change, with macro, sunlit and backlit views from left to right.

| Preset | WebGPU | Unreal 5.9 |
|---|---|---|
| Oregon white oak | [Pair](webgpu-oregon-white-oak.jpg) | [Pair](ue-oregon-white-oak.jpg) |
| Japanese maple | [Pair](webgpu-japanese-maple.jpg) | [Pair](ue-japanese-maple.jpg) |
| European beech | [Pair](webgpu-european-beech.jpg) | [Pair](ue-european-beech.jpg) |
| Silver birch | [Pair](webgpu-silver-birch.jpg) | [Pair](ue-silver-birch.jpg) |
| Norway spruce | [Pair](webgpu-norway-spruce.jpg) | [Pair](ue-norway-spruce.jpg) |

The overlapping oak blades show the largest changes in width, sweep and shadow shape. Birch petioles remain visibly connected. Needle changes remain subtle. The whole trees retain their silhouettes and maple stays crimson. No visible floating bases or depth artifacts in these views. This is a sampled inspection. The geometric guarantee is zero additional displacement at the existing anchor. Core still tests packed contacts against its 0.5 mm tolerance.

Total GPU frame p50 and p95 medians including surfacing were unchanged at the reported precision of 1.4193 ms and 1.6312 ms. Compare within each engine. Unreal measures synchronized wall time at a different age, resolution and viewpoint.

The upward maple experiment included blue sky and yielded 15.73% flagged pixels. Narrowing the field from 40° to 24° on the original sunlit pose instead measured 0.33% with the unchanged verifier, 0.232 close-up and 0.201 whole-tree median luma. All 14 checks passed. The first 15.9876 ms base run and 15.3649 ms early implementation ran at different load from subsequent captures. Use the matched camera runs for cost.

## Matched Unreal comparison

The baseline FFI and plugin were rebuilt from 98fd21bf in an isolated target using the same revised QA commandlet for both builds. At 1280×720, 40-year oak, seed 42 over 120 animated frames with GPU synchronization, the baseline measured 5.8578 ms and the final build 5.4961 ms (−0.3617 ms). See raw/before/ue/matched and raw/after/ue/verified. A concurrent compiler run earlier measured 19.2157 ms and missed the speed guard. The isolated replay measured 4.9812 ms. Timing noise exceeds the target, so no shader speedup is claimed.

The browser gallery shows a different per-instance random sequence from Unreal. Both adapters consume the same WGSL law (Unreal via generated HLSL), but browser IDs and Unreal's seeded instance stream do not identify the same blade by the same integer. Dormancy concerns identical inputs to the laws. Unreal now initializes its instance stream from the tree seed, so a former editor-random stream cannot be reconstructed.

## Full gate and isolated baseline

The first completed full run (raw/gate2.log) passed 1,347 of 1,359 tests, with 68 skipped. Four stale catalogue digests and a selection vocabulary check failed on the branch. A separate build from 98fd21bf reproduced all seven other failures (raw/base-{bark,render,render2,render3}.log). No test limits were changed.

| Check | 98fd21bf | d70980b0 |
|---|---:|---:|
| Grazing oak p95 out of 255 | 12.50 | 12.50 |
| Fallen log pixels on right | 357 | 351 |
| Fresh close view demand | 62,438 | 62,438 |
| Batched Mid draws | 15 | 15 |
| Lower lobe light retained | 0.82 | 0.82 |
| Oak quarter-prefix coverage ratio | 1.444 | 1.435 |
| Thinned vs full coverage | 0.0512 vs 0.0395 | 0.0512 vs 0.0395 |

Main Claude round 1 found stale snapshots, shoot-relative expansion, potential seed discontinuities and missing live forest proof. No security findings. A local sheet frame now lives only on the shared template (16 bytes per WebGPU template vertex, two additional UE UV channels). Each instance still occupies three words. The frame follows each connected sheet independently of where the shoot places it. The translated-spray test covers two different attachment points and a rigid sheath. Triangular folds keep the new terms continuous across integer seed boundaries. Both WebGPU caster programs evaluate the same expansion and curl before existing light LOD and wind. The zero setting retains the original planar proxy. The selection vocabulary and shader validation checks passed after renaming the functions and avoiding the selection entry point’s name.

Re-pinned the four digests because the catalogue, wire walk and preset tables now include two new material rows. All eight catalogue identity tests and all 18 Studio library tests pass, including hydration of both missing fields as zero (raw/fix1.log).


## Live forest verification

On the default 12-worker pool the baseline and revised renderer both missed the 55 ms growth budget (83.4 and 83.3 ms p95, raw/landscape-{base,final}.log). The cold revised run also missed the five-second sapling deadline. A queued run reached 116.7 ms growth p95. Motion p95 stayed within budget. These results do not establish default-pool growth smoothness.

To isolate worker contention, landscape-workers.mjs uses Chromium's hardware concurrency override to report four logical cores. This starts three workers through the existing production rule. No scene, harness, deadline or pass condition changes. The live harness passed (raw/landscape-workers.log). It presented 10,120 growth steps across 256 trees, first tree 3.483 s, growth p95 50 ms, 15 growing Heroes and 63 uploads. Camera motion p50/p95 was 16.7/16.8 ms with nine uploads. It reported zero errors and nonblank pixels. Maturity took 58.33 s. Lower growth throughput buys smoother presentation.

## Final live checks

The corrected template and shader passed the live UE 5.9 script with 14/14 checks (raw/after/ue/verified.log). Maple measured 0.30% blue, median 0.230 in the close-up and 0.202 in the whole tree. The guard pose still points to the original leaf cluster. The WebGPU live harness passed 12 presets, age and views plus two timed sessions and both 601-frame orbits (raw/render-verified.log). Both wall-clock orbit p95s were 16.8 ms. Checked all 60 gallery images again for dimensions, matched framing, attachments, colour and depth.

Main Claude round 2 identified an obsolete eight-byte coordinate stride for the forest reflection. The mirror, normal, depth and shadow draws now get their vertex layout from one function. The focused GPU test activates the creek reflection and checks that removing the terrain restores the original frame. Both that test and the updated GPU reference test with a rotated sheet passed (raw/mirror.log). The light uniform and forest row comments now identify the inputs.

## Reviewed build

Main Claude (claude-fable-5-2) reviewed code and security across three rounds. Round 3 returned SHIP at d70980b0362c5937818f85092f701f86e8a253af with no remaining or declined findings. The final commit records evidence and closes the spec only, so it needs no new code review.

The four-core live replay after the reflection fix passed with 256 trees, 10,120 growth steps, 3.027 seconds to first tree and 56.129 seconds to maturity. The p95 frame times were 33.4 ms for growth and 16.8 ms for camera motion. The page reported ten uploads in motion, a nonblank frame and zero errors (raw/landscape-mirror.log).

The intermediate run (raw/gate4.log) compiled the old reflection layout before d70980b0. Four GPU tests hit mirror validation. The shader inventory saw two on-disk files whose comments had changed after compilation. The final run used a clean checkout with no concurrent edits and ran all suites from the beginning.

The full gate on d70980b0 (raw/gate5.log) finished the nextest run in 289.076 seconds. Of 1,361 tests run, 1,354 passed and seven failed, with another 68 skipped. The table above compares the seven failures with the isolated base. The host accepted zero additional failures as the local criterion. The gate remains red. We kept the original assertions and thresholds. Both rapid guards, formatting and the 1,232,389-byte Wasm budget passed on this build.
