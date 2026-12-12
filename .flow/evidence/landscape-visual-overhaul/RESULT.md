# Integrated landscape · 11 Dec 2026

The [Stage 3 branch](../../specs/landscape-visual-overhaul.md) rebased without conflicts onto PR #178 at 67b1d73293b73d1c3757b6e67ec17abbfae78716. The original nonblocking 12-leaf assertion passed unchanged after 16303e797 corrected the fallback count. Both guards passed 2 tests each with 1 ignored each. The render library passed 212 with 3 ignored, forest passed 10 and continuity passed 4. The diff passed the whitespace check.

## Original integration before rebase

Revision 2310c2a29 on 06a6c0c41 supplied the measurements below. The capture and browser checks were not repeated after the rebase. All runs used the shared 8 GB queue with four threads.

## Combined checks

- The generation and compile-size guards each passed 2 tests with 1 ignored. The render library passed 209 with 3 ignored, including the compile-size checks, all six Tint rule fixtures and the 53 passing tests in the focused run. Release Tint, a shader dump and a cold compile measurement are ignored by default.
- All 10 forest integration tests, 4 flythrough example tests and 4 continuity tests passed. No GPU skips. The original custom mesh assertion failed on both the combined branch and a separate build of 06a6c0c41. First draw reports 16 candidates including cluster parents. Blocking readback returns the 12 emitted instances. The test still requires exactly 12.
- The real site and mesh passed all existing tolerances for terrain, flight, stand and rock separation. Both stone beds now check the same root collar that placement uses. No protected files changed. The diff passed the whitespace check.
- The terrain shader applies shared aerial haze to creek and land. The undergrowth shader applies it to vegetation and stones. The sky uses its own layered atmosphere and the creek samples the planar reflection. The material environment approximation remains specific to wood and foliage.

| Eight-tree check | Observed |
| --- | --- |
| Streaming | 4 Heroes during motion, maximum stopped MAD 0.0000 and jump 0.00000 |
| Approach | mean 3.5277, p95 13.2102, max 14.7351, max jump 0.25042, 3 evictions |
| Wind handoff | p95 MAD 1.1704, max MAD 1.1964, max jump 0.01634 |
| Calm sweep | p95 MAD 0.1594, max MAD 0.1699, p95 jump 0.00220, max jump 0.00247 |

## One native capture

RTX 3080, 1920×1080, 1,024 unique trees, 17,009,646 coarse leaves, cinema grade enabled. Ran `telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --keyframes .flow/evidence/landscape-visual-overhaul/raw/keyframes`. Each view uses the example's third timed draw after settling.

| Time (s) | 0.5 | 4.0 | 8.0 | 11.5 | 14.5 | 17.5 | 20.5 | 24.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| GPU (ms) | 5.098 | 7.009 | 12.571 | 19.820 | 13.994 | 14.175 | 18.183 | 10.710 |

Mean **12.695 ms**, 1.045 ms under the brief's 13.74 ms. Peak settled renderer allocation **1,105.77 MiB**, 70.54 MiB under 1,176.31 MiB. Both pass. The report at 06a6c0c41 listed 13.86 ms and 1,199.62 MiB. These numbers compare different stands. No speedup attribution or motion guarantee follows from one settled run. Memory is the maximum of eight renderer GPU resource counts, excluding driver overhead and transients between samples.

## Visual inspection

Viewed all eight original PNGs. At 0.5 and 4 s the mist separates evergreen ridges from lighter valley groves, though the distant mountain bands look smooth and flat. At 8 s the gaps, uneven canopy and open trail are clear. Dark halos at some tree bases look too strong. At 11.5 and 14.5 s the shallow bed, rippled tree reflections, reeds and bank rocks give the creek depth. The ripples look regular and fine crowns read as bright speckle. At 17.5 s the lit birch trunks and shaded bank frame the strongest view, with dark undergrowth losing detail. At 20.5 s a sparse conifer on the left and a flat ridge edge distract. At 24.5 s several bright boulders stand out against an otherwise shaded slope. No obvious floating roots, rocks, trunk intersections or bloom washout. The flight does not resolve individual veins, cuticle response, fissures, lichen or caustics well enough for a close-up verdict.

## Browser

The render Wasm build completed with zero warnings. The generator Wasm built with current metadata. MergeFoundry reported no WebGPU adapter and a 404, so that attempt was inconclusive. The headless Vulkan fallback (`npm run test:landscape` against the local Vite server) passed at 256 trees with nonblank output, zero errors, 6 Heroes and 13 uploads during motion. Frame intervals were 16.7 ms median, 33.4 ms p95 and 133.4 ms maximum, with 59 of 713 frames skipped. The paused tour had a zero Hero count change and one upload. Only the native continuity test measured stopped pixel change.

A second headless Vulkan check selected each mood on the paused 64-tree Creekside view at 16 s and 1280×900. All three showed 30 draws and no page, console or HTTP errors. The screenshots confirm warm golden light, hazy grey mist and clearer noon hillside lighting. Morning Mist loses much of the bank detail to deep shadows.

## Round 2 · 11 Dec 2026

All five polish commits applied without conflicts on 7b6676c81. Revision e16e8ea2e passed both guards (2 passed and 1 ignored each), the render library (214 passed, 3 ignored), forest (10 passed), continuity (4 passed) and the whitespace check. Four Heroes promoted in motion. Maximum stopped MAD was 0.0000 and jump 0.00000. The three checks covering boulder depth, collar shade and the meadow oak passed.

One queued run used the same command and settings as the original capture with output under `raw/keyframes-r2`. The RTX 3080 rendered 1,024 trees with 17,006,215 coarse leaves and 1,150 stones at 1920×1080. All eight original PNGs still matched their SHA-256 checksums.

| Time (s) | 0.5 | 4.0 | 8.0 | 11.5 | 14.5 | 17.5 | 20.5 | 24.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| R2 GPU (ms) | 4.826 | 8.990 | 11.494 | 18.627 | 12.350 | 12.306 | 13.325 | 10.031 |

Mean **11.493625 ms** from the printed samples, down 1.201375 ms from R1. Peak settled allocation **1,099.02 MiB**, down 6.75 MiB. Both budgets pass. The slowest sample at 11.5 s exceeds the mean budget individually. R1 preceded the upstream rebase and the stand changed, so the comparison cannot isolate the cost of shading.

I inspected all eight R2 PNGs. At 0.5 and 4 s, sharper silhouettes give the mountain layers more shape, though their faces still look flat. At 8 s, root shadows are less circular and the hillside stones sit lower. At 11.5 and 14.5 s the broader ripples keep the canopy reflections readable, with a repeating zigzag still visible. At 17.5 s, pale trunks and the shaded creek frame a clear view through the grove. Fine crowns still look speckled and the right bank is quite dark. At 20.5 s, oak 9006 frames the trail without the clipped spruce or obstruction of the creek. At 24.5 s the hillside stones no longer dominate the view. I saw no obvious floating rocks or trunk intersections.

The Wasm render build finished without warnings and its output matched the module served at localhost:5179 byte for byte. MergeFoundry lacked a WebGPU adapter. Headless Vulkan on that server passed the 256-tree streaming check with no errors, 6 Heroes and 13 uploads during motion, 16.8 ms p95 frame interval and 40 of 687 frames skipped. Two uploads and a one-Hero change followed pause. The browser test does not measure pixel equality. At the paused 64-tree creek view, all three moods rendered with 30 draws and no page, console or HTTP errors. Morning Mist still loses much of the shaded foreground.

## Round 3 · 12 Dec 2026

At 847465696 the conformance run reported `test the_renderer_library_never_names_a_family ... FAILED` because src/shader_tests.rs imported the preset table. At a1b4e315a the same check reported `test the_renderer_library_never_names_a_family ... ok`. The elevated-trunk GPU regression now runs in tests/forest.rs with the original pixel assertions and the suite's GPU helper. The two guards passed 2 each with 1 ignored each, conformance passed 5 with 1 ignored, forest passed 11 and continuity passed 5. No active failures or GPU skips. Prewarming changed zero pixels. Four Heroes promoted in motion with maximum stopped MAD 0.0000 and jump 0.00000.

One queued RTX 3080 capture of 1,024 trees at 1920×1080 on a1b4e315a wrote eight PNGs under `raw/keyframes-r3`. The 16 earlier images retained their SHA-256 checksums. This run used 16,400,564 coarse leaves. Track B's neighbour API is present, but the flythrough does not exchange crowns yet.

| Time (s) | 0.5 | 4.0 | 8.0 | 11.5 | 14.5 | 17.5 | 20.5 | 24.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| R3 GPU (ms) | 4.151 | 6.397 | 9.716 | 15.575 | 15.287 | 13.424 | 15.694 | 10.396 |

Mean **11.330 ms**, down 0.163625 ms against the unrounded R2 mean. Peak settled allocations **985.69 MiB**, down 113.33 MiB. Both budgets pass. The different stand and one run per revision prevent attribution or a claim of sustained improvement.

I viewed all eight originals. At 0.5 and 4 s, the alpine faces now show shaded spurs and haze separates the ridges. The repeated parallel ranges remain stylized. At 8 s, larger clearings reveal the trail and creek, with somewhat uniform exposed grass. At 11.5 and 14.5 s, backlit foliage and varied bank cover frame the shallows. At 17.5 and 20.5 s, distant reflections show conspicuous square flecks, while fine birch crowns remain speckled. The bend stays open. At 24.5 s, the fir groups and meadow gaps give a clear view across the valley. Several small rocks catch bright light. No obvious floating trunks or obstructed trail. Stills cannot establish flowing water or temporal stability.

The rebuilt renderer matched the Wasm served by localhost:5179 byte for byte. Both the 1,024-tree page URL and module returned HTTP 200. The build reported the expected unused `curve_draw` field in renderer.rs, reserved for Track C. MergeFoundry had no WebGPU adapter. The 256-tree headless Vulkan streaming check passed with zero errors, two Heroes and six uploads in motion, 16.8 ms p95 and 83.3 ms maximum frame interval, 23 of 715 frames skipped, one Hero count change and two uploads after pause. The native test alone measured stopped pixel equality.

## Live growth and competition · 12 Dec 2026

The worker regression on ebb51055e produced identical year-13 birch meshes with and without a neighbouring year-8 crown. With the exchange wired, adding that crown 1 m uphill and 1 m along +X changed the encoded mesh from 63,831 to 62,258 bytes. Leaf area fell from 18.93 to 18.03 m². The centre moved from 20.46 to 4.73 mm on X, away from the neighbour. Clearing the worker restored identical open-sky bytes. One-shot benchmark growth also repeated byte for byte after a partially grown shaded session. Both focused Wasm tests passed using Vitest in Node with the unrelated native release setup omitted.

Both guards passed 2 each with 1 ignored each. Conformance passed 5 with 1 ignored, forest 11, eight-tree continuity 5 and render library 221 with 3 ignored, including compile size. No failures. Shadow prewarm changed 0 pixels. Four Heroes promoted in motion and maximum stopped MAD and jump were 0.0000 and 0.00000. The Wasm build produced zero warnings and typecheck exited cleanly. The 1,024-tree page and module on port 5179 returned HTTP 200. The served application/wasm matched the build byte for byte, SHA-256 `81517c4c2949646544e114858472804a21cff958f2a2cc722d91f1daf188d8d4`.

MergeFoundry had no suitable WebGPU adapter. Headless Chromium with Vulkan ran against that server in the 8 GB, four-thread queue. Cumulative times in milliseconds start at navigation or the Regrow click. The standard 256-tree run used 1280×720. A separate instrumented 1280×900 run counted live crowns in worker messages, checked moods and replayed at phone widths. The 1,024-tree run used the same message probe without a capture. Trees reaching maturity early still contribute a crown, while fewer trees advance.

| Year | 8 | 13 | 20 | 30 | 46 | 68 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 256 standard | 1,436 | 3,023 | 4,273 | 6,286 | 9,506 | 14,455 |
| 256 instrumented | 1,373.8 | 3,036.8 | 4,188.8 | 6,039.4 | 9,305.7 | 14,135.4 |
| 256 Regrow | 1,186.9 | 2,820.0 | 3,989.1 | 5,838.9 | 9,085.7 | 13,921.8 |
| 256 live crowns sent on each run with the probe | 0 | 1,096 | 991 | 782 | 654 | 396 |
| 1,024 instrumented | 2,581.0 | 6,667.6 | 10,934.1 | 18,135.8 | 30,702.7 | 45,415.5 |
| 1,024 live crowns sent | 0 | 7,354 | 6,992 | 5,567 | 4,721 | 2,798 |

The 256-tree streaming check passed with six Heroes and 12 uploads in motion. Presented frame intervals were 16.7 ms median, 16.8 ms p95 and 50 ms maximum, with 18 of 1,073 frames skipped. After pause the Hero count changed by one with two uploads. Only the native check measures stopped pixel equality. At 1,024 trees the recent 180 presented intervals at maturity gave 16.8 ms p95. No page or console errors in the Vulkan runs. The separate 64-tree benchmark smoke check emitted no wave jobs.

I inspected the motion and stop views, progress at 1280×900, 390×844 and 375×812, and the paused 17.5 s creek in Golden Hour, Morning Mist and Clear Noon. The growth readout fits all three widths. All moods rendered with 31 draws. Rotating the four distant grazing taps reduced the regular grid visible with axis-aligned taps. Some fine leaf speckle remains and the mist foreground is dark. Water within 14 m retains its single sharp sample. These checks measure live browser behaviour. The earlier 11.330 ms native GPU time predates the exchange and filter.

## Annual growth · 12 Dec 2026

[Live growth](../../specs/landscape-live-growth.md) supersedes the six-wave exchange. Every tree now starts at year 1. In a Wasm probe across all 256 placements, the smallest year-one mesh had 21 curve points and the smallest crown had 0.12 m² of leaf area. The minimum reported height across all four stands was 0.875 m. The scheduler reads available neighbours at dispatch and applies each finished mesh in arrival order. Concurrent completion order can change the exact competing stand. The benchmark retains direct open-sky growth.

Generation and compile-size guards each passed 2 and ignored 1. Conformance passed 5 with 1 ignored, renderer library 222 with 3 ignored (including compile size), forest 11 and continuity 5. Both new eight-tree tests ran on hardware. One tree retained its identity and matched the mature single-pass image. Repacking after unsorted repeated replacements reclaimed GPU bytes and yielded byte-identical pixels. Native prewarm changed zero pixels and stopped MAD and jump were zero. The two Vitest worker cases passed. All heavy runs used the shared 8 GB queue with four threads.

MergeFoundry's browser lacked a WebGPU adapter. The local Vulkan Chromium tests used 1280×720. Times start when population starts, including initial renderer creation, and end after final compaction. Memory is the renderer's reported allocation in MiB, which varies with camera and Hero residency. It excludes the browser and worker heaps. The earlier 1080p native GPU numbers do not measure annual browser growth.

The 256-tree live test observed a partial first pass and 5,129 distinct progress readings. Selected successive counts were 1, 2,890, 5,165, 6,510, 7,529, 8,202, 8,844 and 9,486 before all 10,120 steps completed. The main thread spent 34.288 s applying meshes, including automatic repacking. Growth p95 and the post-maturity moving p95 both measured 16.8 ms. The moving check saw two Heroes and six uploads. 273 of 5,472 frames were skipped. One upload followed pause with no change in Hero count. No console or page errors.

Regrow interrupted the next run after 434 steps. The new session started sprouting in 160.3 ms, completed all 10,120 annual updates in 85.592 s and compacted 37 times. The probe observed zero skipped or repeated ages for any tree and 9,347 jobs with neighbour payloads, including 182 in year one. The first network-intercepting test probe caused a Vite WebSocket failure. Observing worker messages directly removed that interference. The completed replay had zero errors.

I inspected all four stills in `raw/live-growth/` at the fixed Creekside view. Early stems are easy to lose in the grass at 5% progress. At 22%, thin trunks and separate crowns are clear on both banks. At 48%, the pale trunks extend above the ridge and the reflected tree line is visible. The mature stand frames the open channel with a deeper continuous canopy. Fine leaves still sparkle against bright sky and the right hillside is dark. At this closer view the settled frame held 16 Heroes and 347.39 MiB.

| Moving tour | First tree (ms) | Annual steps | Steps/s | Maturity (s) | Compactions | Peak MiB | Settled MiB | Growth p95 (ms) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 256 | 964.5 | 10,120 | 114.86 | 88.1059 | 37 | 319.55 | 210.33 | 16.8 |
| 1,024 | 928.1 | 39,945 | 118.69 | 336.5606 | 43 | 978.30 | 582.52 | 16.8 |

Settled samples follow maturity by 5.5 s at 256 and 2.5 s at 1,024, with the camera moving. At 1,024, the first sample after final compaction reported 810.01 MiB. The renderer promoted nine Heroes by the settled sample. The worker probe saw 39,517 neighbour payloads, 888 in year one, with no skipped or repeated annual steps or page or console errors. Among 18,588 presented intervals the 99th percentile was 50 ms and the longest was 300 ms. At maturity 1,059 of 19,648 frame attempts had been skipped. A low p95 still leaves visible stalls.

**Why 1,024 trees took over 180 seconds.** Workers returned 17,165,002,245 bytes of annual mesh data. Time in the main-thread drain, which includes decode, packing and automatic compactions, totalled 126.938 s. Between 1.053 and 31.339 s the drain averaged 0.952 ms per update and applied 4.94 updates per animation frame. Between 152.345 and 182.766 s it averaged 4.246 ms and 1.40 updates per frame. Between 304.643 and 334.917 s it averaged 12.341 ms and 0.99 updates per frame. Once the cost of a single synchronous mesh exceeds the 4 ms budget, that update finishes and the next waits for the next frame. This limits late throughput to roughly one tree per frame. The six worker threads used 485.07 aggregate CPU seconds and Chromium's renderer main thread 179.17 CPU seconds by the last OS sample. They overlap. A test-only worker message timer included idle gaps, so CPU times here come from the browser thread counters. No years were batched or dropped.

The final renderer build emitted no warnings, typecheck had zero errors and the 64-tree benchmark smoke check produced no annual jobs or errors. Both landscape URLs on localhost:5179 returned HTTP 200. The served application/wasm matched the local module byte for byte with SHA-256 `e1dc710bc0226347fb4f4382594038c34cdda33710c0d6de7439b6f8d3cc636b`. No new native full-flight capture was run.

## Presentation checks

[Annual presentation](../../specs/landscape-growth-presentation.md) follows the three review findings at 38dbceb01. That rebase onto the merged hierarchy at 70ae6b69b had the same tree as 7f09dbab8. The full gate on the rebase passed 1,275 nextest cases (53 skipped), 133 core tests without geometry (four ignored) and 217 Node tests. Against the package artifact from master run 48894342861, telperion.wasm grew from 933,114 to 936,980 bytes. All four measured scripts retained their sizes.

- S1. On the 64-tree page, a diagnostic wrapper simulated 30 consecutive busy draws from year 63. Before the fix, eight replacement uploads overwrote an update with no intervening successful draw. Afterward the wrapper counted zero, all 2,509 steps reached a draw, and all 64 trees matured without errors. The last-tree regression observed no presented years before the fix and both years afterward. The three worker and scheduler tests passed.
- S2. Replacing the tallest tree in the eight-tree test retained a 5.8734 m upper bound after the live maximum fell to 1.5961 m. The corrected renderer restored the exact bounds immediately and produced identical pixels before and after compaction. All three streaming tests passed.
- S3. A synthetic error card for a worker decode failure produced exit 2 because the heading mentioned WebGPU. After the fix the worker failure and device loss each produced exit 1. Missing adapter and software fallback each produced exit 2. The built-in browser again found no adapter, so live checks used headless Vulkan.

The corrected 256-tree run on port 5179 showed the first tree at 1,050.9 ms and all 10,120 annual steps in 94.1562 s with 37 compactions and 5,422 distinct progress readings. Presented p95 measured 33.3 ms through growth and 16.8 ms afterward in motion. The camera saw up to 13 Heroes with 19 uploads. Memory peaked at 330.46 MiB and settled at 316.12 MiB. The nonblank check passed with zero browser errors. The earlier 1,024-tree timings above predate the presentation fix. The final renderer build was warning-free and byte-identical to the served Wasm. Typecheck passed.
