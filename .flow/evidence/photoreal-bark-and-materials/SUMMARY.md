# Material proof

12 Dec 2026. Base `e2045acf3fb0db36dcf688bc104fd1b96a47e381`. All native runs use the ci profile and the desktop RTX 3080 under the 8 GiB, four-thread queue. The [R3 report](../continuous-tree-space-fidelity/SUMMARY.md#r3-integration) gives the historical 12.575750 ms and 1,098.06 MiB reference. That capture predates the final Hero arrival and free-look changes. The coordinator approved this comparison and one candidate-only valley run.

## Matched protocol

The raw directory holds independent native executables linked before and after the WGSL changes. Raw PNGs stay local in [before](raw/before/) and [after](raw/after/). The headless example uses 960², four samples, seed 7, no figure and the R3 young-tree age override of 16 except for the grazing pose. Camera order below is distance in metres, azimuth, elevation and target height as a fraction of the tree. Sun angles are azimuth then elevation in degrees.

| Frame | Camera | Sun |
|---|---|---|
| Bare oak, birch, spruce, beech and Telperion | 0.55, 90°, 0°, 0.08 | default |
| Combined oak, birch and Laurelin | 2.2, 105°, −10°, 0.42 | 270°, 25° |
| Isolated oak leaf | fitted, 15°, 0° | 195°, 20° |
| Grazing oak, preset age 40 | 0.46, 135°, 32°, 0.055, FOV 28° | 68°, 16° |

The eight-tree fixture uses the stock `forest_grove` trees, placements, scene and timestamp loop. Its six modes are establishing, establishing with 0.35 wind, wide, close trunk, that trunk forced to Mid, and the oak canopy. The trunk camera looks from (−8.55, 1.05, 10.4) to (−9, 1, 10) at 35°, near 0.01 m. Each 1280×720 still follows the timed draws at its own camera. Forced Mid verifies the batched shader directly. Both first samples allocated **22,369,600 bytes** for the material atlas.

The 1920×1080 Hero timing uses `frames` in bare-close mode with seed 7, preset ages and the `bark_depth` camera from (0.765, 2.131, −0.765) to (0, 2, 0) at 38°. Use the Hero vegetation pass p50 from 120 timestamped frames. Bare draws have no leaf-selection timestamps so the report omits a combined p50. The separate surfacing pass builds geometry and does not execute a material. Use total GPU p50 for all 60 frames per grove mode, also at 1920×1080. Alternate base then candidate five times. Only the small scenes give paired measurements.

## Iterations

The first candidate showed 14.67 mm oak height spread between p5 and p95 at 0.4 m radius and 1 mm footprint. The direct probe reversed the sun vector and observed both directions of shadow change. Birch's error between native and box-reduced frames rose to 5.60/255 against 4.05. The separate smooth-means test also exposed a dependency on the canopy helper unavailable in the isolated wood module. Moving the dielectric calculation into the bark shader restored that test. Attaching the markings nearer the surface and prefiltering the view steps reduced birch error to 5.02, still above threshold.

A physical mip tied to the displacement range keeps the intersection on the same ridge when screen resolution changes. Filtering subpixel slopes and the rim width separately brought the smooth test inside its unchanged limits. The first complete five-pair timing showed +0.1003 ms on oak, +0.2058 on birch and +0.003 on the wide grove. The Hero analytic pore correction ran even on flat skin. Skipping zero-depth samples alone saved little. The final filter compares pixel width with actual impressed depth while the box-integrated pigment and normal remain active.

## Shading

Both draws project the same world-space view and solar directions into the two overlapping circular texture charts. A 5–13 layer first-crossing search refines by interpolating signed residuals, then four sun-facing samples measure the highest soft blocker. The walk vanishes on sub-ridge twigs, across the 5–10 mm footprint interval, at the silhouette and from 10 to 16 m. Pore and fibre contrast also rolls off with cell size and vanishes by 6 m. The structural detail has no silhouette displacement. Fine grain perturbs the normal, pigment and roughness. A warm diffuse cavity floor, Oren–Nayar azimuth term and strand-oriented dielectric highlight retain the sky and ground bounce.

The two wood paths share projection, relief, shadow, grain and direct response. Hero retains its editable depth scaling and analytic bark markings. The batched material row carries old and young furrow, ridge and occlusion, without Hero's depth override or analytic marking controls. The forest keeps its own ambient valley reflection and haze. The 14.67 mm probe is a height spread for the current row, not an A/B delta. The printed comparison in that test is a historical broad profile. Oak's shipped depth factor at full visibility scales the measured range by 1.8 × 0.5375 to about 14.19 mm.

Both foliage passes call the shared filter and leaf optics. Two normal-variance-filtered GGX lobes split the highlight. The wax layer maps an authored 0.04 reference to 0.0324, with analytic directional escape loss approximating multiple scattering. This is an approximation to Kulla–Conty, without a new lookup table. The thin slab uses an index of 1.44, a normal-bent forward lobe, vein-dependent optical depth and stronger red and blue absorption where green dominates. The bake strengthens cell and vein slopes in the existing mip chain. The GPU probe checks the resolved peak, off-axis response, finiteness and the final rough endpoint.
