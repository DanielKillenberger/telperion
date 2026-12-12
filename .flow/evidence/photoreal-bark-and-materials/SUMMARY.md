# Material proof

12 Dec 2026. Base `e2045acf3fb0db36dcf688bc104fd1b96a47e381`. All native runs use the ci profile and the desktop RTX 3080 under the 8 GiB, four-thread queue. The [R3 report](../continuous-tree-space-fidelity/SUMMARY.md#r3-integration) gives the historical 12.575750 ms and 1,098.06 MiB reference. That capture predates the final Hero arrival and free-look changes. The coordinator approved this comparison and one candidate-only valley run.

**Current checkpoint** — [Tree Studio grain](#tree-studio-grain) follows the [live canvas comparison](#live-canvas-comparison) after the [walk-distance comparison](#walk-distance-checkpoint). The 1,024-tree capture, independent review and full gate remain reserved pending operator inspection.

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

## Iterations

The first candidate showed 14.67 mm oak height spread between p5 and p95 at 0.4 m radius and 1 mm footprint. The direct probe reversed the sun vector and observed both directions of shadow change. Birch's error between native and box-reduced frames rose to 5.60/255 against 4.05. The separate smooth-means test also exposed a dependency on the canopy helper unavailable in the isolated wood module. Moving the dielectric calculation into the bark shader restored that test. Attaching the markings nearer the surface and prefiltering the view steps reduced birch error to 5.02, still above threshold.

A physical mip tied to the displacement range keeps the intersection on the same ridge when screen resolution changes. Filtering subpixel slopes and the rim width separately brought the smooth test inside its unchanged limits. The first complete five-pair timing showed +0.1003 ms on oak, +0.2058 on birch and +0.003 on the wide grove. The Hero analytic pore correction ran even on flat skin. Skipping zero-depth samples alone saved little. The final filter compares pixel width with actual impressed depth while the box-integrated pigment and normal remain active.

## Initial shading

Both draws project the same world-space view and solar directions into the two overlapping circular texture charts. A 5–13 layer first-crossing search refines by interpolating signed residuals, then four sun-facing samples measure the highest soft blocker. The walk vanishes on sub-ridge twigs, across the 5–10 mm footprint interval, at the silhouette and from 10 to 16 m. Pore and fibre contrast also rolls off with cell size and vanishes by 6 m. The structural detail has no silhouette displacement. Fine grain perturbs the normal, pigment and roughness. A warm diffuse cavity floor, Oren–Nayar azimuth term and strand-oriented dielectric highlight retain the sky and ground bounce.

The two wood paths share projection, relief, shadow, grain and direct response. Hero retains its editable depth scaling and analytic bark markings. The batched material row carries old and young furrow, ridge and occlusion, without Hero's depth override or analytic marking controls. The forest keeps its own ambient valley reflection and haze. The 14.67 mm probe is a height spread for the initial row, independent of the base comparison. The printed comparison in that test is a historical broad profile. Oak's shipped depth factor at full visibility scales the measured range by 1.8 × 0.5375 to about 14.19 mm.

Both foliage passes call the shared filter and leaf optics. Two normal-variance-filtered GGX lobes split the highlight. The wax layer maps an authored 0.04 reference to 0.0324, with analytic directional escape loss approximating multiple scattering. This is an approximation to Kulla–Conty, without a new lookup table. The thin slab uses an index of 1.44, a normal-bent forward lobe, vein-dependent optical depth and stronger red and blue absorption where green dominates. The bake strengthens cell and vein slopes in the existing mip chain. The GPU probe checks the resolved peak, off-axis response, finiteness and the final rough endpoint.

## Intermediate measurements before the final footprint adjustment

The second set of five full pairs measured median paired changes of +0.1013 ms oak, +0.2017 birch, +0.023 establishing, +0.022 wind, +0.002 wide, +0.176 near trunk, +0.174 forced Mid trunk and +0.044 canopy. The birch result misses the 0.15 ms target. This set precedes the final change to limit the analytic correction to resolved depressions, trace the fading ray to the same point as the shadow and taper reflection near zero. The original executable remains in the local before directory.

The renderer library passed 243 tests, including eight live bark tests. All selected integration tests passed, including the five enabled conformance tests and all five forest continuity tests. The existing jitter exercise remains ignored. Prewarm changed zero pixels and the stopped maximum MAD was 0.0000. Wood mesh hashes were identical. The angular occlusion probe reversed left-minus-right darkening from +3.813 to −1.839. Oak trunk had mean/p95 errors of 3.1954/11.75, grazing oak 2.3452/6.5, grazing spruce 1.0551/3, birch 3.7854/13.75 and beech 2.0654/6 in 8-bit levels. Wasm and TypeScript built without warnings or errors. Headless browser hardware validation was inconclusive on both Chromium builds because no adapter was available.

I inspected all 16 paired views. The grazing oak shows raised lips and directional dark seams where the original looked blurred. Oak and spruce retain some conspicuous closed contours. Birch reads as pale flaking strips with dark lenticels, beech stays quiet and grey, and Telperion keeps its mottled cover. The oak leaf has luminous green panels around darker ribs. The three combined views retain dark interior branches, with fine bright edges especially on Laurelin. The foliage change is subtler than the bark change. Both grove trunk views show the extra plate depth under blue sky fill. The establishing, wide and wind views retain crown separation and the canopy view preserves sparse gaps.

In the 640×620 shaded trunk crop from (405, 50), the forced Mid mean absolute horizontal grey difference at 12 pixels rose from 10.1007 to 11.4611 levels, sampling every fourth row. No pixels in the crop were black. The default/forced Mid mean absolute difference fell from 0.0550 to 0.0471. The live 4,096-ray probe also requires the first crossing to move in both directions relative to the head-on ray and opposite sun directions to cast opposite occlusion. The base batched shader lacked both operations.

## Walk-distance checkpoint

12 Dec 2026. The operator's live inspection prompted a second bake and filtering pass. The reference uses the exact e2045acf3 shaders, built before the new edits. Independent example executables link the same core artifact. The two local image directories now contain ten 960² Hero frames and eleven 1920×1080 eight-tree frames each. This is a native grove comparison with the production forest shaders. It does not measure browser pacing, streaming or the 1,024-tree landscape.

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

### Final small-scene timings

Five alternating base/candidate pairs on the RTX 3080 as described above. The local [measurement log](raw/verified.log) combines three complete pairs from the first batch and one from each continuation, discarding the two interrupted partial pairs. All 20 Hero timestamp reports were valid. Each side is the median of five p50s. The last column is the median of the five within-pair differences. All units are milliseconds.

| 1080p view | e2045acf3 | Candidate | Paired change |
|---|---:|---:|---:|
| Hero oak | 1.5165 | 1.6292 | +0.1146 |
| Hero birch | 1.8330 | 1.7316 | −0.1003 |
| Grove establishing | 0.904 | 0.937 | +0.030 |
| Wind | 1.031 | 1.065 | +0.036 |
| Wide | 0.253 | 0.256 | +0.004 |
| Trunk | 0.859 | 1.044 | +0.183 |
| Forced Mid trunk | 0.511 | 0.697 | +0.185 |
| Canopy | 0.708 | 0.753 | +0.054 |
| Oak at 2.77 m | 0.330 | 0.411 | +0.082 |
| Birch at 2.77 m | 1.253 | 1.501 | +0.250 |
| Boughs at 8.05 m | 0.839 | 0.893 | +0.054 |
| Backlit at 18.20 m | 0.929 | 0.969 | +0.048 |
| Side light at 18.18 m | 0.448 | 0.480 | +0.034 |

Both Hero draws met the +0.15 ms target. Wide deltas ranged from −0.002 to +0.010 ms. The median was close to zero but positive. The most expensive increase was the grove birch view. All ten timed grove passes reported **22,369,600 atlas bytes**, unchanged at 512², ten mips and four layers each for bark and foliage. The valley's GPU time and settled VRAM remain unmeasured on this build.

### Walk-distance checks

Inside the 8 GiB four-thread queue, rustfmt passed on the changed Rust files. Both enabled generation_limit_guard tests and both enabled compile_size tests passed. The renderer library passed 243 active tests, including the eight live bark probes. Across 17 integration binaries 55 tests passed with three existing ignores. Coverage included bark_depth, bark_detail, bark_occlusion, bark_parallax, bark_plates, bark_resolution, bark_structure_colour, canopy_terms, conformance, forest, forest_continuity, leaf_mirrors, lobe_shade, prefix_lod, smooth_bark, smooth_means and transmission. All five enabled conformance tests passed. Prewarm shadow changed zero pixels and the maximum stopped MAD was 0.0000.

In 8-bit levels the resolution mean/p95 was 3.5435/14.00 for the trunk, 1.9025/5.50 for grazing oak, 0.9371/2.75 for grazing spruce, 3.1399/11.75 for birch and 2.4598/7.00 for beech. Grazing redraws had zero worst difference. The browser renderer build and typecheck completed without warnings or errors. The local Wasm is 2,667,401 bytes. Operator inspection of the live landscape, the sole large capture, independent review and the full gate remain pending.

## Live canvas comparison

12 Dec 2026. Playwright's bundled headless Chromium with Vulkan reported NVIDIA Ampere and a non-fallback adapter for all three pages. The earlier Chromium adapter limitation is resolved for this run. [canvas.mjs](canvas.mjs) starts and shuts down a temporary Vite server. Run it after building both Wasm modules with `telperion-heavy 8 --threads 4 -- node .flow/evidence/photoreal-bark-and-materials/canvas.mjs`. It records the configured canvas format and the actual views created on acquired frames and checks for network, console, page and GPU errors.

On 1c4772ff0 all three pages selected rgba8unorm with an empty view list. The probe failed with `grove-hero expected rgba8unorm-srgb, got rgba8unorm` and the same mismatch for landscape and tree. With the correction the storage format stays rgba8unorm. Every observed canvas view used rgba8unorm-srgb. The final result was `Canvas failures []`. No console, page, WebGPU validation or network errors were recorded. BGRA uses the same suffix conversion but was not the format selected on this machine.

| 1920 × 1080 Chromium capture | Original canvas | Corrected canvas |
|---|---|---|
| Hero Close-up, eight trees, wind 0, sun 132° | [PNG](raw/browser/grove-hero-linear.png) | [PNG](raw/browser/grove-hero-srgb.png) |
| Same oak, panned and zoomed through the grove controls | [PNG](raw/browser/grove-trunk-linear.png) | [PNG](raw/browser/grove-trunk-srgb.png) |
| 64 mature trees at Creekside, tour paused at 16 seconds | [PNG](raw/browser/landscape-linear.png) | [PNG](raw/browser/landscape-srgb.png) |
| Single tree, default pose | [PNG](raw/browser/tree-linear.png) | [PNG](raw/browser/tree-srgb.png) |

The original native grove-canopy still has a different camera. For the [matched native render](raw/browser/grove-hero-native.png) use forest_grove's eight trees, zero wind, eye (−1.5, 4.5, 24.5), target (−9, 6.8, 10), FIELD_OF_VIEW, near 0.5, far 2500. Compare packed 8-bit RGB for the 1920 × 765 area starting at (0, 130), clear of controls. Mean absolute channel error fell from 61.2723 to **0**. Both corrected and native buffers have SHA-256 `b01de86e6ca706605b64b3ed1a9a5db5bcf7f13bba866e8ac38a071f8e0416db`.

I inspected each pair and the native reference. The 112 × 540 shaded trunk patch at (933, 240) rose from mean RGB 6.82 to 42.07 out of 255. Dark fissures now separate grey plate faces and the leaves show translucent green blades around darker veins. The single tree has discernible lower branches and ground shadow. In the valley both riverbanks, hillside and birch trunks retain detail in shade.

The browser render build and TypeScript check passed without warnings. The Wasm is 2,669,053 bytes. Seven device-filtered tests, two enabled compile_size tests, the graded landscape post-processing test and all five forest_continuity tests passed. The asynchronous run promoted four Heroes in motion with stopped MAD 0.0000 and zero prewarm shadow changes. Rust formatting and diff checks passed. This checkpoint leaves the large capture, independent review and repository gate for after operator inspection.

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

The fresh Wasm is 2,670,397 bytes. The renderer build, typecheck and rustfmt passed. Inside the 8 GiB four-thread scope the final log recorded 243 library tests passed, including all eight live bark tests. All five active conformance cases passed. Forest continuity again reported zero prewarm pixel changes and stopped MAD 0.0000. The shell ended with SIGTERM after logging the final transmission result, so I repeated the requested checks in the foreground. All 15 tests across bark_detail, smooth_bark, smooth_means, lobe_shade, prefix_lod and transmission and both enabled compile_size tests passed. Beech resolution mean/p95 was 1.2914/3.50 and birch was 3.6792/12.50. The oak trunk was 3.7225/14.25, exactly at the p95 limit. Grazing oak and spruce had zero redraw error. Earlier paired GPU measurements predate this filtering change. The operator checkpoint precedes new timings, the large capture, review and gate.
