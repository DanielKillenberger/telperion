# Material proof

12 Dec 2026. Base `e2045acf3fb0db36dcf688bc104fd1b96a47e381`. All native runs use the ci profile and the desktop RTX 3080 under the 8 GiB, four-thread queue. The [R3 report](../continuous-tree-space-fidelity/SUMMARY.md#r3-integration) gives the historical 12.575750 ms and 1,098.06 MiB reference. That capture predates the final Hero arrival and free-look changes. The coordinator approved this comparison and one candidate-only valley run.

The coordinator approved [Tree Studio grain](#tree-studio-grain) at 885013806 following the [live canvas comparison](#live-canvas-comparison) and [walk-distance proof](#walk-distance-checkpoint). [Final measurements](#final-measurements) cover the subsequent filter optimization. [Revised timings](#revised-five-pair-timings) cover the review fixes and [final timings](#final-five-pair-timings) include the mip correction.

## Matched protocol

The raw directory holds independent native executables linked before and after the WGSL changes. Raw PNGs stay local in [before](raw/before/) and [after](raw/after/). The headless example uses 960², four samples, seed 7, no figure and the R3 young-tree age override of 16 except for the grazing pose. Camera order below is distance in metres, azimuth, elevation and target height as a fraction of the tree. Sun angles are azimuth then elevation in degrees.

| Frame | Camera | Sun |
|---|---|---|
| Bare oak, birch, spruce, beech and Telperion | 0.55, 90°, 0°, 0.08 | default |
| Combined oak, birch and Laurelin | 2.2, 105°, −10°, 0.42 | 270°, 25° |
| Isolated oak leaf | fitted, 15°, 0° | 195°, 20° |
| Grazing oak, preset age 40 | 0.46, 135°, 32°, 0.055, FOV 28° | 68°, 16° |

The eight-tree fixture uses the stock `forest_grove` trees, placements, scene and timestamp loop. Its original six modes were establishing, establishing with 0.35 wind, wide, close trunk, that trunk forced to Mid, and the oak canopy. The trunk camera looks from (−8.55, 1.05, 10.4) to (−9, 1, 10) at 35°, near 0.01 m. Each initial 1280×720 still followed the timed draws at its own camera. Forced Mid verifies the batched shader directly. Both first samples allocated **22,369,600 bytes** for the material atlas.

The 1920×1080 Hero timing uses `frames` in bare-close mode with seed 7, preset ages and the `bark_depth` camera from (0.765, 2.131, −0.765) to (0, 2, 0) at 38°. Use the Hero vegetation pass p50 from 120 timestamped frames. Bare draws have no leaf-selection timestamps so the report omits a combined p50. The separate surfacing pass builds geometry and does not execute a material. Use total GPU p50 for all 60 frames per grove mode, also at 1920×1080. Alternate base then candidate five times. Only the small scenes give paired measurements.

## Shared shading

A warm diffuse cavity floor, Oren–Nayar azimuth term and strand-oriented dielectric highlight retain the sky and ground bounce. The relief affects shading and view displacement inside the geometric silhouette.

The two wood paths share projection, relief, shadow, grain and direct response. Both paths read the authored depth strength, including zero. Hero also retains its analytic bark markings. The batched material row carries old and young furrow, ridge and occlusion. The forest keeps its own ambient valley reflection and haze.

Both foliage passes call the shared filter and leaf optics. Two normal-variance-filtered GGX lobes split the highlight. The wax layer maps an authored 0.04 reference to 0.0324, with analytic directional escape loss approximating multiple scattering. This is an approximation to Kulla–Conty, without a new lookup table. The thin slab uses an index of 1.44, a normal-bent forward lobe, vein-dependent optical depth and stronger red and blue absorption where green dominates. The bake strengthens cell and vein slopes in the existing mip chain. The GPU probe checks the resolved peak, off-axis response, finiteness and the final rough endpoint.

## Walk-distance checkpoint

12 Dec 2026. The operator's live inspection prompted a second bake and filtering pass. This checkpoint records 1c4772ff0. The reference uses the exact e2045acf3 shaders, built before the new edits. Independent example executables link the same core artifact. The two local image directories now contain ten 960² Hero frames and eleven 1920×1080 eight-tree frames each. This is a native grove comparison with the production forest shaders. It does not measure browser pacing, streaming or the 1,024-tree landscape.

### Matched cameras

In addition to the six grove modes above, move through the eight-tree scene using the following frozen camera pairs. Distance is to the aim point. All five use near 0.05 m, far 600 m, no wind, 132° sun azimuth and 32° sun elevation. Change only the build between sides.

| Grove still | Eye in m | Target in m | FOV | Base | Candidate |
|---|---|---|---:|---|---|
| Oak trunk, 2.77 m | −6.25, 1.6, 10 | −9, 1.9, 10 | 38° | [PNG](raw/before/grove-oak.png) | [PNG](raw/after/grove-oak.png) |
| Birch trunk, 2.77 m | 12.75, 1.6, 6 | 10, 1.9, 6 | 38° | [PNG](raw/before/grove-birch.png) | [PNG](raw/after/grove-birch.png) |
| Boughs, 8.05 m | −2, 3.1, 13.5 | −9, 5, 10 | 42° | [PNG](raw/before/grove-bough.png) | [PNG](raw/after/grove-bough.png) |
| Backlit crown, 18.20 m | −22.3, 2, 21.5 | −9, 6.7, 10 | 42° | [PNG](raw/before/grove-backlit.png) | [PNG](raw/after/grove-backlit.png) |
| Side light, 18.18 m | 8.9, 3, 10 | −9, 6.2, 10 | 42° | [PNG](raw/before/grove-sunlit.png) | [PNG](raw/after/grove-sunlit.png) |

### What changed

Two periodic networks of jittered sites form the long plates and smaller scales. Nearest-site distance differences produce bevels. The axial position of each scale lifts one end while transverse breaks and longitudinal splits cut across the bevels. The loose-skin fraction combines lenticel coverage and peeling on existing material inputs. This trades a redundant baked mottle sample for papery strips and pores in both passes. Broad mottling remains procedural.

The bake filters detail by wavelength. An angular sampling cone limits the finest band while preserving anisotropy. Broad relief, cavity and colour no longer share the pore cutoff. A 32 mm ridge on a trunk has a 31.04 m ray limit and a 26.88 mm maximum footprint. Both limits contract toward the twigs. The adaptive walk uses 4–10 layers with crossing interpolation and four short sun taps. The live oak height spread at 1 mm is 16.675 mm, about 16.13 mm after the oak Hero depth factor. Mip height deviation holds 76% of the near value at a 6.5 mm footprint. On the earlier shader it held 27%.

Leaf transmission weights the illuminated outer tissues by green colour bias and vein relief. Blade camber, venation and thickness modulation break up smooth highlights. Cuticle and epidermal lobes share the existing variance filter. Bright outer leaves read yellow-green against dark green interior sprays.

### Regression and iteration

The new bark_detail test compares a 16 cm by 1 m patch on the exact same geometry at 960² with the atlas ridges on and off. Analytic plate identity and view displacement are disabled. It fails on baccb17ae and passes on the candidate. Mean absolute channel change in 8-bit levels must exceed 4 at each pose.

| Build | 3 m | 8 m | 18 m |
|---|---:|---:|---:|
| Paused shader | 2.645 | 1.091 | 0.422 |
| New shader | 17.416 | 17.014 | 12.643 |

The first new bake gave birch overly deep block-like cracks and the oak resolution error reached 4.451 mean and 17.5 p95. Separating papery skin from deep plates, limiting the sample cone and narrowing the strongest bevels resolved this. Sampling the analytic pore floor at the same physical minimum mip as the ray fixed a 2.15 μm discrepancy across the circular wrap. No existing thresholds changed.

### Image inspection

I inspected all 42 PNGs from the matched runs. At 2.77 m the oak's previously smooth trunk has light plate faces and dark cross-cracks through the lit fork and down the shaded stem. A few transverse breaks repeat conspicuously. Birch has pale horizontal peeling bands with dark, interrupted rims. At 8.05 m the trunk pattern remains visible between sprays and the leaves in the sun have stronger yellow-green edges. At 18.20 m the backlit top and the left and right tips carry the clearest change. Individual bark ridges are harder to distinguish on small branches at that scale. The side-lit view shows a smaller difference. The close trunk and forced Mid show the same broad ridges. The oak canopy retains gaps between sprays. The wide, establishing and wind stills show a subtler change.

In the Hero set, the grazing oak has deeper, soft-bottomed crevices around the lighter faces. Spruce has broader irregular scales. Beech stays grey with close stippling and Telperion keeps its light lichen patches. The isolated backlit leaf is bright lime with dark secondary veins. The combined oak and birch show brighter foliage around dark inner branches. The Laurelin trunk remains very dark under the closest leaves. Stills cannot establish temporal stability in a live browser.

### Walk-distance checks

Inside the 8 GiB four-thread queue, rustfmt passed on the changed Rust files. Both enabled generation_limit_guard tests and both enabled compile_size tests passed. The renderer library passed 243 active tests, including the eight live bark probes. Across 17 integration binaries 55 tests passed with three existing ignores. Coverage included bark_depth, bark_detail, bark_occlusion, bark_parallax, bark_plates, bark_resolution, bark_structure_colour, canopy_terms, conformance, forest, forest_continuity, leaf_mirrors, lobe_shade, prefix_lod, smooth_bark, smooth_means and transmission. All five enabled conformance tests passed. Prewarm shadow changed zero pixels and the maximum stopped MAD was 0.0000.

In 8-bit levels the resolution mean/p95 was 3.5435/14.00 for the trunk, 1.9025/5.50 for grazing oak, 0.9371/2.75 for grazing spruce, 3.1399/11.75 for birch and 2.4598/7.00 for beech. Grazing redraws had zero worst difference. The browser renderer build and typecheck completed without warnings or errors. The local Wasm is 2,667,401 bytes.

## Live canvas comparison

12 Dec 2026. Playwright's bundled headless Chromium with Vulkan reported NVIDIA Ampere and a non-fallback adapter for all three pages. The browser regression source starts and shuts down a temporary Vite server. Recover it from Git at `17f6b2fb1:.flow/evidence/photoreal-bark-and-materials/canvas.mjs` and run it after building both Wasm modules with `telperion-heavy 8 --threads 4 -- node .flow/evidence/photoreal-bark-and-materials/canvas.mjs`. It records the configured canvas format and the actual views created on acquired frames and checks for network, console, page and GPU errors.

On 1c4772ff0 all three pages selected rgba8unorm with an empty view list. The probe failed with `grove-hero expected rgba8unorm-srgb, got rgba8unorm` and the same mismatch for landscape and tree. With the correction the storage format stays rgba8unorm. Every observed canvas view used rgba8unorm-srgb. The final result was `Canvas failures []`. No console, page, WebGPU validation or network errors were recorded. BGRA uses the same suffix conversion but was not the format selected on this machine.

| 1920 × 1080 Chromium capture | Original canvas | Corrected canvas |
|---|---|---|
| Hero Close-up, eight trees, wind 0, sun 132° | [PNG](raw/browser/grove-hero-linear.png) | [PNG](raw/browser/grove-hero-srgb.png) |
| Same oak, panned and zoomed through the grove controls | [PNG](raw/browser/grove-trunk-linear.png) | [PNG](raw/browser/grove-trunk-srgb.png) |
| 64 mature trees at Creekside, tour paused at 16 seconds | [PNG](raw/browser/landscape-linear.png) | [PNG](raw/browser/landscape-srgb.png) |
| Single tree, default pose | [PNG](raw/browser/tree-linear.png) | [PNG](raw/browser/tree-srgb.png) |

The original native grove-canopy still has a different camera. For the [matched native render](raw/browser/grove-hero-native.png) use forest_grove's eight trees, zero wind, eye (−1.5, 4.5, 24.5), target (−9, 6.8, 10), FIELD_OF_VIEW, near 0.5, far 2500. Compare packed 8-bit RGB for the 1920 × 765 area starting at (0, 130), clear of controls. Mean absolute channel error fell from 61.2723 to **0**. Both corrected and native buffers have SHA-256 `b01de86e6ca706605b64b3ed1a9a5db5bcf7f13bba866e8ac38a071f8e0416db`.

I inspected each pair and the native reference. The 112 × 540 shaded trunk patch at (933, 240) rose from mean RGB 6.82 to 42.07 out of 255. Dark fissures now separate grey plate faces and the leaves show translucent green blades around darker veins. The single tree has discernible lower branches and ground shadow. In the valley both riverbanks, hillside and birch trunks retain detail in shade.

The browser render build and TypeScript check passed without warnings. The Wasm is 2,669,053 bytes. Seven device-filtered tests, two enabled compile_size tests, the graded landscape post-processing test and all five forest_continuity tests passed. The asynchronous run promoted four Heroes in motion with stopped MAD 0.0000 and zero prewarm shadow changes. Rust formatting and diff checks passed.

## Tree Studio grain

12 Dec 2026. The operator saw texture on beech only at extreme zoom. On 3d1f2a6fd the new smooth_grain_survives_the_walk_back_from_a_trunk test failed. Fixed seed 7, the same wood mesh, no analytic plates or view displacement and the same 16 cm × 1 m patch as the existing oak test. Mean absolute RGB change when enabling the shipped grain was effectively zero. The regression now passes at each distance.

| Grain contribution in 8-bit levels | 2.5 m | 7 m | 18 m |
|---|---:|---:|---:|
| 3d1f2a6fd | 0.000034 | 0 | 0 |
| New material | 8.389 | 6.025 | 2.390 |

The atlas now uses the unmodified gradients of both projections. The fibre and pore integrals use the projected width in lattice cells. Grain contrast follows the resolvable area. Additional bundles, folds and transverse creases occupy the same 512² atlas. The surface response develops from 4 to 13 mm radius and blends into the full ridge response. Parallax and horizon tracing retain the original macro depth control. No preset lookup or new resource was introduced.

The initial version raised oak resolution error to 4.3934/17.50 and birch to 4.4058/14.25. Reducing fine warp in the cut profile, widening the paper lip and limiting shading contrast in deep recesses brought both within their original bounds. No test limit changed.

### Chromium inspection

Bundled headless Chromium ran on NVIDIA Ampere with rgba8unorm-srgb canvas views and zero console, network or WebGPU errors. I inspected the four matched 1920 × 1080 pairs from Tree Studio on temporary Vite, then closed the server. Use the preset URL with seed 1, preset age, bare branches and the default lighting. Set the live renderer's camera target to (0, 3.5, 0) metres and eye to (distance × cos 35°, 3.5, distance × sin 35°). The original screenshot was unavailable to this session so the angle is a reconstruction. All pairs use the same camera and mesh.

| Camera | Before | After | Inspection |
|---|---|---|---|
| Beech, 2.5 m | [PNG](raw/browser/paused/beech-2m5.png) | [PNG](raw/browser/beech-2m5.png) | Vertical bundles and creases now cross the light and shaded faces. The side limb has grain between the lichen marks. |
| Beech, 7 m | [PNG](raw/browser/paused/beech-7m.png) | [PNG](raw/browser/beech-7m.png) | Broader grain remains on the trunk and lower limbs. Fine twigs taper to smooth skin. |
| Oak, 3 m | [PNG](raw/browser/paused/oak-branches-3m.png) | [PNG](raw/browser/oak-branches-3m.png) | The upper right fork retains lighter plates with finer striations around the joint. |
| Oak, 8 m | [PNG](raw/browser/paused/oak-8m.png) | [PNG](raw/browser/oak-8m.png) | Broad facets remain visible on the main limbs. The difference on small outer branches is subtler than on beech. |

The 885013806 Wasm was 2,670,397 bytes. The renderer build, typecheck and rustfmt passed. Inside the 8 GiB four-thread scope the final log recorded 243 library tests passed, including all eight live bark tests. All five active conformance cases passed. Forest continuity again reported zero prewarm pixel changes and stopped MAD 0.0000. The shell ended with SIGTERM after logging the final transmission result, so I repeated the requested checks in the foreground. All 15 tests across bark_detail, smooth_bark, smooth_means, lobe_shade, prefix_lod and transmission and both enabled compile_size tests passed. Beech resolution mean/p95 was 1.2914/3.50 and birch was 3.6792/12.50. The oak trunk was 3.7225/14.25, exactly at the p95 limit. Grazing oak and spruce had zero redraw error.

## Final measurements

The [approved comparison sheet](studio.jpg) shows Tree Studio with the canvas correction on the left (3d1f2a6fd) and the subsequent grain fix on the right (885013806). Rows follow the four cameras above. At that checkpoint the first five complete pairs versus e2045acf3 missed the close-view target. Oak added 0.4301 ms (0.4208 to 0.4444), birch added 0.1607 ms (0.1003 to 0.3124) and the grove trunk added 0.727 ms (0.720 to 0.732). The grove wide view added 0.003 ms and establishing added 0.037 ms.

The fixed-cost filter at 9351f1de6 changes only the evaluation of the two micro-grain octaves. Projecting the pixel box onto the smoothstep basis gives a second-order approximation with four hashes per octave. For the symmetric basis b on [−1,1], the integrals of b², b′² and b″² are 26/35, 12/5 and 24. Dividing each successive ratio by 24 gives 7/52 for value and 5/12 for slope. The reciprocal fit matches the small-width response, stays positive and gives way to the existing Nyquist fade. It approximates the integral near lattice boundaries. There is no distance-based mip bias or change to the limb, parallax or bake controls.

I compared all four fresh [Chromium captures](raw/browser/opt1/) with 885013806 using the same adapter, camera, bare tree and sRGB view. Thin bark striations still connect the grey beech trunk to its side limb, and the sunlit oak forks retain chiseled faces and recessed seams. On the four sheet crops the mean absolute changes in 8-bit RGB were 0.04571, 0, 0.01519 and 0. Both closer crops had a p99 difference of one level. Crop bounds in the same order are 790×735 at (774,180), 690×685 at (742,208), 930×620 at (958,0) and 810×750 at (595,102). Browser errors were empty. The Wasm build (2,672,445 bytes) and TypeScript checks passed.

The native batch on this filter passed all 243 active library tests and 37 active tests across 14 selected integration binaries, with five existing ignores overall. The cross-resolution mean and p95 were 3.7183 and 14.25 on oak, 1.2761 and 3.50 on beech and 3.6607 and 12.50 on birch. Both grazing redraws were exact. The asynchronous forest test promoted four Heroes in motion with 0.0000 maximum stopped MAD. Prewarm changed zero shadow pixels. No limits changed.

### Paired RTX 3080 timings before review

These measurements cover 9351f1de6, the build captured in the valley below. The methodology is frozen in [Matched protocol](#matched-protocol). The first two entries are Hero. All others are eight-tree views. Each cell gives the median and the full range in ms. Differences use each whole pair. Four Hero reports in attempts 2, 4 and 5 failed the built-in p95 contention check and gave no p50. The first five complete valid pairs, attempts 1, 3, 6, 7 and 8, include a large outlier in attempt 3. All 20 retained Hero reports were valid and all ten grove runs reported **22,369,600 atlas bytes**, unchanged at 512² with ten mips and 4+4 layers. [Local timing log](raw/opt1-valid.log).

| 1080p | e2045acf3 | Candidate | Paired delta |
|---|---:|---:|---:|
| oregon-white-oak | 1.5124 (1.5073…1.9661) | 1.6476 (1.6394…2.9522) | 0.1352 (0.1249…0.9861) |
| silver-birch | 1.8176 (1.8166…3.0546) | 1.7091 (1.6957…1.7981) | -0.1218 (-1.2565…-0.1034) |
| establishing | 0.9160 (0.8960…0.9300) | 0.9390 (0.9180…0.9490) | 0.0180 (0.0020…0.0400) |
| wind | 1.0420 (1.0260…1.0600) | 1.0660 (1.0500…1.0810) | 0.0210 (0.0080…0.0420) |
| wide | 0.2570 (0.2510…0.2590) | 0.2570 (0.2540…0.2580) | -0.0010 (-0.0030…0.0050) |
| trunk | 0.8580 (0.8540…0.8600) | 1.0490 (1.0440…1.0540) | 0.1940 (0.1870…0.1950) |
| mid-trunk | 0.5120 (0.5050…0.5150) | 0.7020 (0.6970…0.7080) | 0.1920 (0.1840…0.1970) |
| canopy | 0.7060 (0.7000…0.7200) | 0.7480 (0.7440…0.7550) | 0.0390 (0.0350…0.0480) |
| oak | 0.3280 (0.3220…0.3360) | 0.3980 (0.3880…0.4040) | 0.0700 (0.0650…0.0700) |
| birch | 1.2430 (1.2240…1.2670) | 1.4200 (1.3840…1.4480) | 0.1730 (0.1600…0.1810) |
| bough | 0.8410 (0.8280…0.8480) | 0.9000 (0.8780…0.9110) | 0.0590 (0.0470…0.0660) |
| backlit | 0.9370 (0.9130…0.9540) | 0.9670 (0.9470…0.9770) | 0.0270 (0.0220…0.0400) |
| sunlit | 0.4430 (0.4420…0.4520) | 0.4740 (0.4670…0.4770) | 0.0270 (0.0220…0.0310) |

Both Hero medians met the 0.15 ms target. The 0.001 ms wide difference is within the spread and both wide medians were 0.257 ms. Establishing added 0.018 ms. This is a small positive cost, not an exact zero. The trunk filling the frame and its forced-Mid counterpart remain the costliest increases. The fixed filter recovered about 0.53 ms on each relative to the previous paired changes.

I checked all 21 fresh [optimized native stills](raw/opt1/) beside the matching originals. The close trunk and forced Mid retain the same large plate faces and shadowed seams. At 2.77 m the lit oak fork and shaded birch trunk keep their ridges and transverse bands. At 8 m the bough grain is visible through the leaves. The backlit tips at 18 m are yellow-green, with comparatively little difference in the distant wide view. Grazing oak still has broader, softer grooves than the original. Some plate contours repeat and the combined Laurelin trunk is still quite dark. The isolated leaf remains bright with clear secondary veins.

## One 1,024-tree valley capture

On 12 Dec 2026 at 21:58 Zurich, commit `9351f1de6d615e195fbaa2d5d944af326e393ee4` ran the unchanged native example once. The run used 1,024 unique trees, 16,063,311 coarse leaves, grading on, 1920 × 1080 and the same RTX 3080. The native keyframe loop settles each pose and records the last of three timed draws. It then renders a still and reads the live allocation. This measures settled poses only. [Local log](raw/valley-935.log) and [eight stills](raw/keyframes/).

```sh
telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --keyframes .flow/evidence/photoreal-bark-and-materials/raw/keyframes
```

I inspected each of the eight captures.

| Time (s) | Hero/Mid/Far/culled | GPU ms | Historical R3 ms | Inspection |
|---|---|---:|---:|---|
| 0.5 | 12/37/569/406 | 4.504 | 4.955 | Warm haze softens the farther trees. The forest edge is distinct against the mountains. |
| 4.0 | 13/56/484/471 | 6.666 | 6.702 | The lit foreground crowns stand out from a low-contrast hillside. |
| 8.0 | 16/106/300/602 | 11.294 | 11.393 | Pale trunks and bright sprays line the stream. The far bank is dark. |
| 11.5 | 16/109/246/653 | 16.904 | 15.159 | The left birch group is much brighter than the shaded conifers across the creek. |
| 14.5 | 16/117/195/696 | 18.062 | 17.867 | Dark oak at right retains visible branches under green sprays. This is the slowest pose. |
| 17.5 | 16/123/180/705 | 15.225 | 14.904 | The left birch has clear horizontal marks and fine drooping shoots. The densest tips still look wiry. |
| 20.5 | 16/108/104/796 | 17.682 | 17.514 | Left trunk separates from the crown. Some low vegetation on the right bank falls into deep shade. |
| 24.5 | 16/72/294/642 | 11.787 | 12.112 | Green and grey crown layers frame the stream below the mountain ridge. |

Mean of the eight reported totals was **12.765500 ms**. Three poses exceeded 16.67 ms. The difference from the [historical R3 reference](../continuous-tree-space-fidelity/SUMMARY.md#one-1024-tree-flight-at-1920--1080) is **+0.189750 ms**. That run predates e2045acf3, in particular its earlier Hero activation. At 11.5 s the surface pass alone accounted for 1.84 ms compared to 0.00 in R3. There is no exact 1,024-tree A/B timing or memory attribution.

**The 1,138.91 MiB settled peak missed the 1,100 MiB cap by 38.91 MiB.** The last pose also held 1,138.91 MiB. The historical peak was 1,098.06 MiB. Wood reported 460.18 MiB versus 419.34 previously, accounting for the difference within rounding. Foliage was 420.97 MiB, Hero pool 171.85 MiB, terrain 49.97 MiB, GPU table 0.71 MiB, undergrowth 4.00 MiB and post 9.89 MiB. The atlas reported exactly **22,369,600 bytes** with four live bark and four live leaf layers. ForestRenderer::gpu_bytes in forest/renderer.rs accounts for wood arenas, shadow buffers and uniforms separately from the material atlas. None of those allocation paths or the example differ from e2045acf3 in this branch. The historical comparison cannot isolate which of the earlier changes increased wood residency. No further large capture was run.

The coordinator accepted the absolute miss as an external base-branch wood allocation issue for this materials PR. The +40.84 MiB wood difference is relative to historical R3. The material allocation is unchanged. No forest allocation change or second valley run is authorized.

## Material endpoint fixes

The new fixed-mesh bark_detail regression failed on the first implementation. Switching young furrow strength from 0.1 to 1.0 changed the trunk even with zero ridge scale. The revised bake uses ridge width for the shared cut profile and limits the main plate shoulder to nonzero axial scale. Per-pixel strength follows the local radius. The two atlas inputs for pore and curl coverage now remain separate until the bake. Their union supplies loose skin. The new regression checks the smooth endpoint and the fully mature endpoint for exact equality while requiring a difference on a young ridged control.

The Forest table replaces an unread smooth flag with the authored depth. An explicit row test covers the value. The byte layout and allocations remain unchanged. At zero there is no view walk or horizon march. Hero retains its additional analytic plate lift.

The five-pair establishing result before review was positive in every pair. In three-pair diagnostics, applying an additional physical cutoff to leaf lobes returned +0.021 ms, a simplified reflected endpoint +0.016 ms and reorganizing shadow taps +0.027 ms. None gave a reliable improvement. Restoring the original leaf optics in isolation still cost +0.025 ms. Those experiments were discarded. A Forest twig spanning at most 0.55 pixel in radius now uses its base pigment and mottle under the same direct and ambient light, transitioning continuously to full relief by 1.5 pixels. The common frame computes derivatives before that branch. This brought the establishing median change to −0.044 ms in the three-pair diagnostic.

### Revised five-pair timings

Same RTX 3080, e2045acf3 binaries and cameras as above. Each cell gives the median in ms and the range across five interleaved pairs. Deltas use the difference within each pair. All 20 Hero timestamp reports were valid. All ten Forest readings gave 22,369,600 atlas bytes. The final guard against plate pigment on ridgeless bark has GPU test coverage. It is the identity at every measured preset's ridge scale (at least 0.002 m).

| 1080p | e2045acf3 | Candidate | Paired delta |
|---|---:|---:|---:|
| oregon-white-oak | 1.5063 (1.4971…1.5124) | 1.6364 (1.6302…1.6404) | 0.1301 (0.1178…0.1433) |
| silver-birch | 1.8125 (1.7981…1.8186) | 1.6927 (1.6783…1.6998) | -0.1198 (-0.1280…-0.1024) |
| establishing | 0.9110 (0.9010…0.9400) | 0.8860 (0.8780…0.8900) | -0.0250 (-0.0520…-0.0110) |
| wind | 1.0400 (1.0390…1.0640) | 1.0090 (1.0010…1.0160) | -0.0330 (-0.0630…-0.0230) |
| wide | 0.2570 (0.2550…0.2610) | 0.2580 (0.2570…0.2620) | 0.0000 (-0.0040…0.0060) |
| trunk | 0.8580 (0.8530…0.8630) | 1.0560 (1.0490…1.0610) | 0.1980 (0.1960…0.2000) |
| mid-trunk | 0.5120 (0.5060…0.5140) | 0.7100 (0.7010…0.7150) | 0.1980 (0.1950…0.2050) |
| canopy | 0.7100 (0.7010…0.7190) | 0.6960 (0.6950…0.7010) | -0.0130 (-0.0210…-0.0060) |
| oak | 0.3340 (0.3320…0.3380) | 0.4080 (0.4020…0.4080) | 0.0720 (0.0690…0.0760) |
| birch | 1.2730 (1.2620…1.2770) | 1.3860 (1.3770…1.3930) | 0.1150 (0.1000…0.1240) |
| bough | 0.8510 (0.8460…0.8560) | 0.8530 (0.8470…0.8580) | 0.0010 (0.0000…0.0020) |
| backlit | 0.9360 (0.9240…0.9620) | 0.9060 (0.8960…0.9160) | -0.0310 (-0.0560…-0.0080) |
| sunlit | 0.4500 (0.4450…0.4540) | 0.4320 (0.4300…0.4340) | -0.0180 (-0.0220…-0.0150) |

Both Hero medians and every Hero pair are within +0.15 ms. Establishing improved in every pair and wide had zero paired median change. The two Forest views filled by a single trunk cost an additional 0.198 ms apiece. These are the views where the base Mid shader lacked parallax and horizon taps. The one larger capture above predates the endpoint and subpixel changes.

I inspected the ten revised Hero and eleven grove stills. The grazing trunk has shaded seams alongside lighter ridges. Spruce cuts are softer and beech shows thin vertical fibres. The pale birch has distinct laid-over strips and horizontal marks. The isolated backlit blade is bright yellow-green with dark veins. The grove oak retains ridges on its shaded trunk and the lit birch boughs still stand apart from the foliage. The wide and backlit poses show fine green sprays and thin dark branches. Distant shoots read mainly as silhouettes.

The revised Wasm build is 2,674,590 bytes. TypeScript passed. I inspected all eight new Chromium images from Tree Studio, grove and the 64-tree landscape. Hardware NVIDIA Ampere used only rgba8unorm-srgb canvas views. The probes recorded zero errors. The lit grove leaves stand out over a dark but patterned trunk. Creekside shows pale birches and sunlit yellow-green grasses. Studio beech and oak retain texture on the main forks. Compared with the approved Studio crops, mean absolute differences on the 0–255 scale were 0.04571 and 0.00000 for beech at 2.5 and 7 m, 0.01968 and 0.00293 for oak at 3 and 8 m. The 99th percentile was at most 1.

The final focused run of the render library plus bark_detail, canopy_terms, conformance, forest, forest_continuity, lobe_shade, prefix_lod, smooth_bark, smooth_means and transmission passed 288 tests with four existing ignores. Prewarm changed zero shadow pixels. Moving then stopping gave 0.0000 maximum stopped MAD. An initial attempt to mask plate scale in the CPU input key failed only_surface_inputs_select_a_layer. Keeping the input and masking just the baked pigment preserves that contract. A new GPU test samples the ridgeless output with pores across ten mip levels.

## Coarse bark mip correction

The first full gate passed 1,314 of 1,315 active tests. The oak strip in bark_distance at 2× had mean error 6.623006/255 and p95 18.75 against limits 5.7 and 15.5. At 4× it measured 7.945642 and 21.50. Each coarse texel evaluated a single normal and cavity at its centre, missing adjacent slopes.

On footprints at least four base texels wide, the bake now averages four subcell evaluations of both atlas outputs. The two finest mips stay intact. Integrating the second finest as well had negligible benefit in the failing strip (3.926843 versus 3.926857), so it keeps its original cost. The change adds about 19% to the number of bark evaluations at bake time, with no extra texture space or per-frame instructions. The original test passes at 2× with 3.926857 mean and 12.50 p95, and at 4× with 6.699834 and 18.50. No assertion or threshold changed.

### Final five-pair timings

All five consecutive pairs were valid. Same 1080p median and range protocol. The Hero oak median was +0.1300 ms and the mean of the five deltas was +0.13842 ms. Pair four reached +0.1720 ms, the only pair above +0.15 ms. Wide was within 0.001 ms of the base and establishing was faster in every pair. Each grove reported the same 22,369,600 bytes for materials.

| 1080p | e2045acf3 | Candidate | Paired delta |
|---|---:|---:|---:|
| oregon-white-oak | 1.5165 (1.5104…1.5217) | 1.6466 (1.6404…1.6906) | 0.1300 (0.1300…0.1720) |
| silver-birch | 1.8289 (1.8125…1.8340) | 1.7070 (1.7060…1.7111) | -0.1178 (-0.1280…-0.1055) |
| establishing | 0.9120 (0.9030…0.9340) | 0.8770 (0.8620…0.8810) | -0.0430 (-0.0640…-0.0260) |
| wind | 1.0380 (1.0360…1.0600) | 1.0000 (0.9930…1.0100) | -0.0430 (-0.0530…-0.0280) |
| wide | 0.2560 (0.2540…0.2620) | 0.2570 (0.2540…0.2590) | -0.0010 (-0.0070…0.0030) |
| trunk | 0.8560 (0.8540…0.8620) | 1.0530 (1.0480…1.0570) | 0.1950 (0.1940…0.1970) |
| mid-trunk | 0.5090 (0.5070…0.5110) | 0.7090 (0.7050…0.7140) | 0.2010 (0.1980…0.2030) |
| canopy | 0.7100 (0.7030…0.7150) | 0.6940 (0.6800…0.7020) | -0.0170 (-0.0230…-0.0080) |
| oak | 0.3310 (0.3280…0.3320) | 0.4040 (0.4020…0.4100) | 0.0760 (0.0720…0.0790) |
| birch | 1.2620 (1.2530…1.2640) | 1.3690 (1.3560…1.3810) | 0.1090 (0.1000…0.1170) |
| bough | 0.8460 (0.8330…0.8500) | 0.8420 (0.8380…0.8470) | 0.0010 (-0.0060…0.0050) |
| backlit | 0.9330 (0.9280…0.9500) | 0.8880 (0.8850…0.9050) | -0.0480 (-0.0550…-0.0260) |
| sunlit | 0.4500 (0.4480…0.4520) | 0.4300 (0.4270…0.4340) | -0.0190 (-0.0230…-0.0150) |

The updated [ten Hero and eleven grove stills](raw/mipfix/) preserve the bark and crown observations above. I inspected all 21 as well as the [eight new Chromium stills](raw/browser/mipfix/). In matched Studio crops against 885013806 the beech at 7 m retains more individual flecks and vertical streaks, the oak at 8 m retains dark seams up the main branch and the two closer trunks show little change. Mean absolute differences in 8-bit levels were 0.0982 and 0.6255 for beech at 2.5 and 7 m, 0.2705 and 0.3731 for oak at 3 and 8 m. These are still comparisons. The hardware NVIDIA sRGB runs reported no canvas errors on any page.

The 2,675,294-byte Wasm build and typecheck passed. The render library and 17 focused suites passed 301 tests with five existing ignores. This included bark_distance, the earlier focused checks, bark_depth, bark_resolution, bark_parallax, bark_structure_colour, bark_occlusion and bark_plates. Prewarm changed zero shadow pixels and maximum stopped MAD remained 0.0000. The single 1,024-tree measurement remains specific to 9351f1de6.
