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
