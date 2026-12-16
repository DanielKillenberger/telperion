# Per-leaf verification · 16 December 2026

Base 98fd21bf. RTX 3080, single tree, seed 42. Raw PNGs and logs live in the ignored raw directory. Use the Unreal QA commandlet with --leaf-gallery --age=20 and gallery.mjs with the Vite site on localhost:5284. The browser replays the UE cameras at its fixed 38° field of view with distance adjusted for framing.

## WebGPU

The MergeFoundry browser returned no adapter. Headless Chromium with Vulkan rendered the actual Wasm module. The square front oak used 6,305 instances, 15 draws and 380,625 non-wood triangles both times. On 5 × 120 frames per revision the renderer rejected the first session on each side as contended. The remaining four vegetation medians in milliseconds were 0.6134, 0.6124, 0.6134, 0.6216 before and 0.6410, 0.6298, 0.6308, 0.6298 after. The medians of those sessions were 0.6134 and 0.6303 (+0.0169 ms). Shadows were cached. BASELINE_DIR held the original Wasm, bindings and presets. The paired records are in raw/{baseline-timing,after}/webgpu/oregon-white-oak/metrics.json.

## Unreal 5.9

The 1280×720 guard run on the base passed 13/14 at 15.9876 ms per synchronized frame over 120 frames on 40-year oak. The maple macro flagged 2.69% blue pixels against a 1.5% ceiling. Replaying the predicate traced 18,367 of 18,373 flagged pixels to the rightmost 340 columns over the cast ground shadow. The first implementation flagged 2.70% there and its whole maple median was 0.199 against a minimum 0.20. The revised flush term raises young tissue reflectance without changing the authored hue or brightness ranges.

## Checks

The two fast guards, packed wood contact, async streaming in motion, CPU variation and GPU transmission probes passed. The GPU probe compares form, pigment and scaled analytical slopes against reference values at 0, 0.5 and 1. Package Wasm weighed 1,232,389 bytes against 1,338,000. TypeScript, 628 node tests and site build passed. The initial live renderer run passed 12 presets, the age dial, views, two timings and two orbits. Landscape presented growth then timed out on screenshot capture. Final verification in progress.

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

The WebGPU total GPU frame medians including surfacing were 1.3481 ms before and 1.3860 ms after (+0.0379 ms). Before and after total p95 medians were 1.5514 and 1.6149 ms. All timings are comparisons within one engine. The Unreal synchronized offscreen harness includes CPU work and uses a different view, age and resolution.

The upward maple experiment included blue sky and yielded 15.73% flagged pixels. Narrowing the field from 40° to 24° on the original sunlit pose instead measured 0.33% with the unchanged verifier, 0.232 close-up and 0.201 whole-tree median luma. All 14 checks passed. The first 15.9876 ms base run and 15.3649 ms early implementation ran at different load from subsequent captures. Use the matched camera runs for cost.

## Matched Unreal comparison

Rebuilt the baseline FFI and plugin from 98fd21bf in an isolated target and used the same revised QA commandlet on both builds. Both passed 14/14 from raw/{before,after}/ue/matched. At 1280×720, 40-year oak, seed 42 over 120 animated frames with GPU synchronization, the baseline took 5.8578 ms and the change 5.4166 ms (−0.4412 ms). Another passing run of the change took 5.9408 ms (+0.0830 ms vs the matched base). Variation in the full-frame benchmark exceeds the target, so this is evidence of no observed slowdown over 0.15 ms, not a measured shader speedup.

The browser gallery shows a different per-instance random sequence from Unreal. Both adapters consume the same WGSL law (Unreal via generated HLSL), but browser IDs and Unreal's seeded instance stream do not identify the same blade by the same integer. Dormancy concerns identical inputs to the laws. Unreal now initializes its instance stream from the tree seed, so a former editor-random stream cannot be reconstructed.

## Full gate and isolated baseline

The first completed full run (raw/gate2.log) passed 1,347 of 1,359 tests, with 68 skipped. Four stale catalogue digests and a selection vocabulary check failed on the branch. A separate build from 98fd21bf reproduced all seven other failures (raw/base-{bark,render,render2,render3}.log). No test limits were changed.

| Check | 98fd21bf | 22e443c0 |
|---|---:|---:|
| Grazing oak p95 out of 255 | 12.50 | 12.50 |
| Fallen log pixels on right | 357 | 351 |
| Fresh close view demand | 62,438 | 62,438 |
| Batched Mid draws | 15 | 15 |
| Lower lobe light retained | 0.82 | 0.82 |
| Oak quarter-prefix coverage ratio | 1.444 | 1.436 |
| Thinned vs full coverage | 0.0512 vs 0.0395 | 0.0512 vs 0.0395 |

Main Claude round 1 found stale wire snapshots, composite element displacement relative to the shoot origin, potential seed discontinuities through forest morphs and missing passing landscape proof. The current separate shadow projections omit blade deformation. These remain open until corrected and rechecked. No security findings.

Re-pinned the four digests because the catalogue, wire walk and preset tables now include two new material rows. All eight catalogue identity tests and all 18 Studio library tests pass, including hydration of both missing fields as zero (raw/fix1.log).
