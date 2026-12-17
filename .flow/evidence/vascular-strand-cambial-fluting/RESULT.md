# Vascular-strand cambial fluting

## Follow-up

Independent visual QA vetoed the straight channels on 4d2ab4b5a. The [zero-grain follow-up](../vascular-strand-weave/RESULT.md) supersedes the image counts, spans, timings and verification below. The remainder of this file records the first draft.

## Matched RTX 3080 views

The reference is master 74c34ff2e, retaining the four Fourier harmonics of #261. Both sides use the same native gallery, seeds, poses, sun, view modes and 1024 × 1024 Vulkan target on an NVIDIA GeForce RTX 3080 (620.85.02). Each reported curve view has zero overrun at scale one. The initial unsigned profile looked too smooth in the original lighting. A narrower crest drawing from a broader bed restored the valleys without changing the lights.

The musclewood study uses the age-55 European beech from #261 as a hornbeam proxy. Seed 13 is 11.92 m high with a 0.328 m trunk and eight root collars. Child cross-sectional area stands in for vascular demand. This study measures surface geometry, not sap flow.

The local raw/sha256.txt lists 47 pairs by their exact relative PNG paths. Each row of a raw/sheets contact sheet puts before on the left and after on the right. In raw/before and raw/after look for these names.

| PNG stem | Contents |
| --- | --- |
| walk_fluting_{000,035,070,100}_{trunk,collar}_{bare,clay} | Strength walk with grain zero |
| walk_fluting_{000,100}_limb_bare | Extremes at the same limb |
| walk_spiral_{neg60,000,pos60}_trunk_bare | Fluting 0.80 at signed grain −0.60, 0, +0.60 |
| diversity_seed_{01,07,13,42}_trunk_bare | Fluting 0.75, grain 0.18 |
| {laurelin,telperion}_{trunk,limb}_{bare,clay} and {laurelin,telperion}_whole | Shipped settings |
| sector_{000,060,120,180,240,300}_{bare,clay} | Six matched directions around the first forks at full fluting |

To reproduce, build each checkout with its own target directory. Put the same crates/telperion-render/tests/organic_cambial_fluting_gallery.rs in the reference checkout. Set FLUTING_AFTER_DIR to the absolute before or after directory and run the following through the local queue.

```
cargo test --profile ci -p telperion-render --test organic_cambial_fluting_gallery -- capture_after vascular_sectors --ignored --test-threads=1 --nocapture
```

## Geometry

The isolated scaffold peaks within 1/128 turn of its collar and exit with either grain sign. At 4 m, above a 3 m fork, all 128 samples have unit profile and zero derivatives. A separate bough carries a route to its own lateral. The overlapping-strand fixture checks analytical partials against central differences within 1e-5 and verifies both sides of the azimuth seam. The sweep and curve check ordered rings and outward normals. The asymmetry check tries every rotational order from three through eight.

The 12 zero-fluting TreeMesh hash rows were measured on 74c34ff2e before replacing the profile. The ten dormant rows stayed unchanged. The two normally active legends were zeroed on both sides, including the reference run in raw/basehash.log. Their existing seed metadata remains part of the mesh hash. The renderer no longer uploads it as a shape input.

At 512 azimuths sampled from the seed-13 beech's real strand rows with the radius gate fully open, measured spans as fractions of nominal radius were 0.3735 at the base and 0.3389, 0.3276, 0.3368 at 0.75, 1.5 and 2.25 m. These numbers isolate the strand profile, before adding buttress relief or taper. The base exceeds the 35% visual target by 2.35 percentage points. In the matched bare images the old continuous grooves give way to narrower cords, particularly around the fork in sector_240 and the lower stem in sector_180. The diffuse clay views have lower contrast. Leaves obscure some of the legendary limb views. The five zero-strength PNG pairs match byte for byte.

The focused core run passed 40 tests including the parallel sweep and empty-root regressions. All nine Hero curve comparisons passed. Maximum measured position gaps were 1.91 μm on the active grain specimen and 3.81 μm at Telperion's collar. Both reported normal cosine 1.000000. The separate Forest readback compares both endpoint rings to CPU radii after undoing screen coverage, with error below 0.001 of radius. Asynchronous uploads passed streamed_trees_draw_mid_until_submitted_hero_meshes_upload_one_a_frame. The gate's Studio export detail test passed all wood detail levels.

## GPU cost

Matched 1024 × 1024 RTX sessions used the full-strength beech at grain zero. The ignored vascular_timing test draws a single Hero followed by eight Forest placements, 120 measured frames per session. The same two binaries took turns in the order below. All Hero measurements were valid at scale 1, zero overrun. Values are milliseconds.

| Order | Hero surfacing p50 | Hero total p50 / p95 | Forest vegetation p50 / p95 |
| --- | ---: | ---: | ---: |
| Fourier 1 | 2.629 | 5.688 / 6.232 | 14.676 / 14.716 |
| Vascular 1 | 4.349 | 7.473 / 7.488 | 14.879 / 14.979 |
| Vascular 2 | 4.381 | 7.527 / 7.545 | 14.896 / 14.973 |
| Fourier 2 | 2.647 | 5.729 / 5.743 | 14.732 / 14.802 |

Active Hero surfacing costs roughly 1.73 ms more. Forest vegetation costs about 0.18 ms more. Dormant Hero meshes with no sites select the existing CAMBIAL_SITES=false shader specialization. This is a structural check, not a measurement of a zero timing delta. ForestTreeGpu remains 176 bytes. Both wire round trips, invalid-record checks, shader inventory, size and the shared-ring test passed among 14 renderer checks.

## Live pages

The cockpit browser could not supply a WebGPU adapter. The repository's standalone headless Vulkan runner passed Studio with all 12 presets, three views, two timing and two orbit sessions. The final landscape run saw the first tree at 3.530 s and grew 256 trees in 23.36 s, with 28 uploads during growth and nine during motion. Moving frame p95 was 16.8 ms, maximum 150 ms. The harness reported zero errors and nonblank output.

## Local verification

The full gate began on 6363b95bc and overlapped the signed-profile revision. The workspace run reported 1,261 passes, 11 failures and 48 skips. The separate core build without default features passed 178 tests. Four failures were resolved and verified directly. Restore the root-only early return, prepare vascular rows in the parallel sweep fixture, give the Forest zipper fixture two actual outlets and rebuild the shader inventory test after shader edits. The first gate's Studio search also identified two lost terms in the revised parameter description.

The other seven failures reproduced at identical values on 74c34ff2e in a separate target. They match the [preceding local report](../parenchyma-shoulders-and-callus-knots/RESULT.md). No thresholds changed.

| Local RTX check | Both builds |
| --- | --- |
| Oregon white oak grazing bark | p95 12.5, mean 2.9454 |
| Fallen log | 0 left, 351 right |
| Close-view sizing | 62,438 placements |
| Twelve Mid trees | 15 draws |
| Lower lobe transmission | 0.82 |
| Quarter prefix coverage | ratio 1.435 |
| Thinned crown | 0.0512 vs 0.0395 |

Main Claude Fable 5.2 found the empty-root regression in round one and cleared the revised code and security review in round two. The host approved the measured root-collar span. The maximum-concentration overlap test now checks the polar second derivative against the planner's angular sampling weight. All five vascular tests and both preflight guards passed again. The generated catalogue restores musclewood and sinew in the same parameter description. The 94 raw checksums and 106 absolute paths, including 12 contact sheets, are in raw/sha256.txt and raw/PNG-PATHS.txt.
