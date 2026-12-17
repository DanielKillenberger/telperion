# Per-leaf verification · 16 December 2026

For the final measured state, see [the needle correction](#needle-correction-b1--16-december-2026) below. The initial passes document the earlier comparison. Base 98fd21bf. RTX 3080, single tree, seed 42. Raw PNGs and logs live in the ignored raw directory. Use the Unreal QA commandlet with --leaf-gallery --age=20 and gallery.mjs with the Vite site on localhost:5284. The browser replays the UE cameras at its fixed 38° field of view with distance adjusted for framing.

## WebGPU before B1

The MergeFoundry browser returned no adapter. Headless Chromium with Vulkan rendered the actual Wasm module. The square front oak used 6,305 instances, 15 draws and 380,625 non-wood triangles both times. The original Wasm, glue and presets were replayed through BASELINE_DIR. All five 120-frame timing sessions per side were valid (raw/{before,veto-8d90f4e8}/webgpu/oregon-white-oak/metrics.json). Shadows were cached. Before vegetation medians were 0.5960, 0.5960, 0.7137, 0.6420 and 0.6513 ms. After medians were 0.6011, 0.7219, 0.6502, 0.6431 and 0.6420 ms. Median vegetation cost rose by 0.0011 ms, from 0.6420 to 0.6431 ms.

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

## Matched Unreal comparison before B1

The baseline FFI and plugin were rebuilt from 98fd21bf in an isolated target using the same revised QA commandlet for both builds. At 1280×720, 40-year oak, seed 42 over 120 animated frames with GPU synchronization, the baseline measured 5.8578 ms and the final build 5.4961 ms (−0.3617 ms). See raw/before/ue/matched and raw/after/ue/verified. A concurrent compiler run earlier measured 19.2157 ms and missed the speed guard. The isolated replay measured 4.9812 ms. Timing noise exceeds the target, so no shader speedup is claimed.

The browser gallery shows a different per-instance random sequence from Unreal. Both adapters consume the same WGSL law (Unreal via generated HLSL), but browser IDs and Unreal's seeded instance stream do not identify the same blade by the same integer. Dormancy concerns identical inputs to the laws. Unreal now initializes its instance stream from the tree seed, so a former editor-random stream cannot be reconstructed.

## Full gate and isolated baseline

The first completed full run (raw/gate2.log) passed 1,347 of 1,359 tests, with 68 skipped. Four stale catalogue digests and a selection vocabulary check failed on the branch. A separate build from 98fd21bf reproduced all seven other failures (raw/base-{bark,render,render2,render3}.log). No test limits were changed.

| Check | 98fd21bf | d70980b0 and 67b2235e |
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

## Live checks before B1

The corrected template and shader passed the live UE 5.9 script with 14/14 checks (raw/after/ue/verified.log). Maple measured 0.30% blue, median 0.230 in the close-up and 0.202 in the whole tree. The guard pose still points to the original leaf cluster. The WebGPU live harness passed 12 presets, age and views plus two timed sessions and both 601-frame orbits (raw/render-verified.log). Both wall-clock orbit p95s were 16.8 ms. Checked all 60 gallery images again for dimensions, matched framing, attachments, colour and depth.

Main Claude round 2 identified an obsolete eight-byte coordinate stride for the forest reflection. The mirror, normal, depth and shadow draws now get their vertex layout from one function. The focused GPU test activates the creek reflection and checks that removing the terrain restores the original frame. Both that test and the updated GPU reference test with a rotated sheet passed (raw/mirror.log). The light uniform and forest row comments now identify the inputs.

## Round 3 build

Main Claude (claude-fable-5-2) reviewed code and security across three rounds. Round 3 returned SHIP at d70980b0362c5937818f85092f701f86e8a253af with no remaining or declined findings. The next commit documented those results. Independent reinspection subsequently flagged B1 below.

The four-core live replay after the reflection fix passed with 256 trees, 10,120 growth steps, 3.027 seconds to first tree and 56.129 seconds to maturity. The p95 frame times were 33.4 ms for growth and 16.8 ms for camera motion. The page reported ten uploads in motion, a nonblank frame and zero errors (raw/landscape-mirror.log).

The intermediate run (raw/gate4.log) compiled the old reflection layout before d70980b0. Four GPU tests hit mirror validation. The shader inventory saw two on-disk files whose comments had changed after compilation. The final run used a clean checkout with no concurrent edits and ran all suites from the beginning.

The full gate on d70980b0 (raw/gate5.log) finished the nextest run in 289.076 seconds. Of 1,361 tests run, 1,354 passed and seven failed, with another 68 skipped. The table above compares the seven failures with the isolated base. The host accepted zero additional failures as the local criterion. The gate remains red. We kept the original assertions and thresholds. Both rapid guards, formatting and the 1,232,389-byte Wasm budget passed on this build.

## Needle correction B1 · 16 December 2026

Independent review of 8d90f4e8 vetoed the spruce macro. Opposing faces cancelled the summed area normal, and a zero frame suppressed growth. The focused test first reproduced a zero vector on the actual Norway spruce element (raw/shaft-red.log). At 67b2235e, each connected closed shaft carries a base-to-tip vector, including the mid-distance spray. The fourth template float carries two radial coordinates. This preserves a single offset at coincident edges regardless of shading normal. All three growth terms vanish at the base. The sheen and transmission inputs retain the original per-face shading normals on thick, rigid needles.

Spruce uses 0.69 form and 0.54 chroma. Pine uses 0.61 and 0.48. The shaft axis shifts the seed for sweep, length, girth and flush. Independent seeds are statistical. Two needles with identical axes and a common placement still match. Open sheets retain their original seed. No instance changes, extra template bytes or added draws in B1.

All 30 AFTER captures were regenerated. The cameras match the original 30 baseline captures. All 12 broadleaf WebGPU images and nine of the 12 Unreal broadleaf images match the previously approved images byte-for-byte. The other three UE images (oak front and macro, beech macro) differ by at most one level per channel. Both spruce comparison sheets changed. Tip lengths and directions now vary along both shoots while the centres stay joined to the stem.

In the two flagged rectangles, count pixels where the maximum absolute change in any RGB channel from 98fd21bf exceeds 20/255. Bounds exclude the upper endpoint. These are pixel changes, not a segmentation of the silhouette (raw/needle-rois.log).

| Engine | x, y | Size | Vetoed 8d90f4e8 | Corrected 67b2235e |
|---|---|---:|---:|---:|
| WebGPU | 390, 300 | 265×510 | 0 | 6,280 |
| WebGPU | 0, 470 | 280×380 | 0 | 5,099 |
| Unreal | 390, 300 | 265×510 | 15 | 9,425 |
| Unreal | 0, 470 | 280×380 | 16 | 7,184 |

The 11 materials tests include generated HLSL identity, the real four-sided element, a translated rotated second shaft using the LOD index input, girth and seam checks. The GPU probe compares opposite normals, offsets and pigment to the CPU at 0, 0.5 and 1. All eight catalogue checks passed after updating three digests for the conifer preset changes. The refusal digest stayed fixed. Shader checks, site build and package budgets passed (raw/needle-{test,recheck,site,cook}.log). The four-core landscape replay passed with 10,120 steps on 256 trees, 33.3 ms growth p95 and 16.8 ms motion p95 (raw/needle-landscape.log).

Main Claude claude-fable-5-2 reviewed the B1 delta and full range for code and security. Round 4 returned SHIP at 67b2235ed7b03a02f605300e4116ca6eb3aad22d. Two nonblocking observations remain relevant to interpretation. Identical axes share a response. The unit fixture uses a pair of actual elements with synthetic placement, while the live renders exercise the production composite. Subsequent changes are evidence only.

### Final RTX 3080 checks

For each WebGPU measurement, compare the median of five valid 120-frame sessions per side using the same age-20 front camera at 1024² and cached shadows. The oak draw statistics remained at 15 calls, 6,305 instances and 380,625 triangles. The spruce used 12 calls, 4,058 instances and 9,481,813 triangles both times. Triangle counts exclude wood. The additional spruce session runs the gallery with the timing-only filter and timed species set to Norway spruce (raw/spruce-{before,after}/webgpu/norway-spruce/metrics.json). A p50 increase of 0.0819 ms on spruce is below the 0.15 ms target. Tail time increased more.

| Metric (ms) | Before | After | Difference |
|---|---:|---:|---:|
| WebGPU oak total p50 | 1.4193 | 1.2216 | −0.1977 |
| WebGPU oak vegetation p50 | 0.6420 | 0.5652 | −0.0768 |
| WebGPU oak total p95 | 1.6312 | 1.7091 | +0.0779 |
| WebGPU spruce total p50 | 2.0726 | 2.1545 | +0.0819 |
| WebGPU spruce vegetation p50 | 1.5084 | 1.5944 | +0.0860 |
| WebGPU spruce total p95 | 2.5221 | 3.3034 | +0.7813 |

The live browser harness passed all 12 presets, the dial, views, two timing sessions and both 601-frame orbits. Wall p95 was 16.7 ms for both oak and spruce (raw/needle-render.log).

All 14 Unreal guard checks passed on the changed plugin and on the matched base (raw/after/ue/needle-guards.log and raw/before/ue/needle-baseline.log). The first run overlapped the site build and took 10.2221 ms on oak. The matched repeat used three new commandlet launches per build, after first, on 40-year oak at 1280×720 with seed 42. The original 120-frame UE measurement synchronizes Vulkan and includes tick, capture submission and queue waits. The three base runs took 4.3483, 4.2348 and 4.2198 ms. The three changed runs took 4.7558, 8.7085 and 4.8628 ms (raw/needle-bench.log). Their medians differ by +0.6280 ms, above target. In the slowest launch the CPU tick alone doubled to 1.6409 ms. Neither this short run nor the earlier negative delta isolates shader cost.

To measure sustained rendering, use the same QA camera and commandlet on each plugin and apply [the additional timing loop](steady.patch) only in the two isolated benchmark trees. The guard window is unchanged. Then take 15 more synchronized 120-frame windows in each of three launches on each revision, base first. Compare the median of all 45 window means per revision, excluding no windows. Logs live at raw/{before,after}/ue/steady{0,1,2}-capture.log.

The full gate ran on 061c57ac, containing only new contact sheets above the reviewed 67b2235e. The Rust run took 528.184 seconds. Of 1,362 tests, 1,355 passed and the same seven failed with the same measurements shown above. Another 68 were skipped. Both guards, formatting, the package, 206 core tests without default features, 629 Node tests and type checking passed (raw/gate6.log). The local gate remains red with zero new failures. The site build passed separately.

The 45-window median for oak was **7.52163 → 7.53215 ms** (+0.01052 ms). Median CPU ticks were 1.39336 → 1.39843 ms. The three individual launch medians were 6.70983, 7.70514 and 8.50072 ms before, and 7.36564, 8.96565 and 7.06062 ms after. Deduplicate the two identical log emissions by window index within each launch. See raw/needle-steady-summary.log. The measured steady median change was within target. Launch variation and the conflicting short results prevent a claim that the shader has zero cost.

## Catalogue integration after B1

While the draft was open, master advanced to 1b1effe9. Removal of 75 retired wire rows in #259 conflicted with the new traits. The integration commit de9ba74c retains master’s 401 rows and adds the two traits at 401 and 402 (before #258). Studio hydrates them on the cloned family after removing retired fields. The four digests and generated reference reflect the combined catalogue. The full feature diff against that master passed Main Claude round 5 (SHIP, no security or blocking findings). Later evidence-only changes require no further code review.

All ten catalogue checks, eight identity checks, two reference checks, 18 Studio library tests, both fast guards, formatting, type checking, package and site builds passed. The final Wasm is 1,216,804 bytes. See raw/fresh-{base,check,artifacts}.log for the initial stale digest failure and corrected rerun. The full local rerun is recorded in raw/gate7.log.

The integration changes no renderer, material math or plugin code. Rebuilt the Wasm renderer and UE FFI and recaptured all five species in both engines. All 30 new 1024² captures in raw/integrated/{ue,webgpu} are byte-identical to raw/after. All 14 live UE guards passed again (raw/integrated-guards.log). The short oak guard window took 5.5577 ms. The matched timing series above remains the controlled comparison.

The integrated WebGPU oak replay returned five valid sessions with total p50 1.4326 ms (+0.0133 ms from baseline), 15 draws, 6,305 instances and 380,625 non-wood triangles.

### CI integration

The integrated upstream tree reduced the total Rust and no-default-feature test inventories. The first combined full run had the seven known failures and a new upstream surface fixture failure (raw/gate7.log). At 1b1effe9 in an isolated worktree the same public build test expected two worker launches and observed zero (raw/upstream-admission.log). The grown oak introduced by #259 does not always qualify for parallel sweep. Use a deterministic branching fixture with enough runs for the existing admission rule. Keep both injected failures, exact launch counts and full mesh comparisons. No production path or threshold changes.

The first integrated Actions run rejected three stale parameter search expectations. Material rows belong to the existing bark and colour group, now 108 entries. The test checks both new paths explicitly. The supernatural group moved earlier when upstream kept the supernatural skeleton rows. The two exact error strings now follow catalogue order. Both affected suites passed all 48 tests in a detached checkout (raw/ci-search.log).

## Crown release integration

PR #258 landed during the final verification cycle and added crownArrest at wire 401. The two leaf rows now follow at 402 and 403. The integrated catalogue contains 404 rows. Rebuilt the references and four digest pins on e0d4368b. Identity, reference and generation limit tests passed. Wasm measured 1,230,606 bytes (raw/crown-{check,verify,artifacts}.log). The isolated surface retry fixture passed in 0.281 s in the full suite before #258 (raw/gate8.log). The new master includes the same supernatural order correction for MCP.

### Verification on the final software revision

Main Claude (claude-fable-5-2) returned SHIP in round 7 for 8bfe90907 with no open blockers. Actions passed all 14 checks (raw/ci-crown.json). The closing update changes only evidence, so the repository's evidence-only exception applies to code review.

Both renderers recaptured every AFTER view on this revision. The 30 images under raw/after match raw/crown pixel for pixel. Compared with the earlier B1 capture, 29 views matched exactly, including both spruce macros. Five pixels changed in the Unreal beech front view, with a maximum channel difference of 14/255. The paired sheet now uses that recapture. All 14 live UE 5.9 guards passed (raw/crown-guards.log). The single 120-frame guard measured 6.5472 ms. Use the paired sustained comparison above for the UE delta.

WebGPU oak measured 1.2954 ms total p50 and 1.6998 ms p95 in the median of five 120-frame sessions (raw/crown/webgpu/oregon-white-oak/metrics.json). Relative to 98fd21bf these moved by −0.1239 and +0.0686 ms respectively. The same 15 calls drew 6,305 instances and 380,625 non-wood triangles with a cached shadow.

The final full local gate (raw/gate9.log) remains red only on rust-render. Nextest ran 1,250 tests in 312.597 seconds. Of these, 1,243 passed and seven reproduced the same failures and values in the isolated base comparison above. Another 43 were skipped. Formatting, both fast guards, the package budget, 177 tests without default features (four ignored), all 645 Vitest tests and type checking passed.
