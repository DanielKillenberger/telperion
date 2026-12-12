---
id: photoreal-bark-and-materials
title: Resolve bark relief and leaf optics in both renderers
after: [continuous-tree-space-r3]
---

## Goal

Keep the bark relief visible from a macro view through a normal walk across the grove. Let sunlight pick out veins, warm the outer crown and separate it from the interior in both renderers without increasing forest memory or distant cost.

## Acceptance Criteria

- R1. Use continuous material and radius controls, shared filtered height intersections, three or four sun samples, fine fibre and pore detail, rough diffuse, warm matte recesses and dielectric highlights. Fade out the walks on twigs and at distance. Preserve the lit and shaded sides.
- R2. Share cuticle and epidermal reflection with variance filtering, energy compensation, refracted forward scattering, differential vein absorption and cell relief. Preserve shaded canopy bounce.
- R3. Inspect matched Hero and eight-tree images including grazing bark and backlighting. Compare five alternating RTX 3080 pairs for close oak and birch and the grove at rest, close, wide and in wind. Target less than 0.15 ms added close Hero cost and zero distant cost. Keep 22,369,600 atlas bytes.
- R3a. After the operator saw no texture change on the live walk, inspect matched grove trunk, bough and crown views at about 3, 8 and 18 m. Require broad ridge and fissure contrast through the mip chain, papery bark where authored and visibly warmer transmitted sunlight. Stop with a fresh local Wasm build for operator inspection before R4's large capture, independent review or gate.
- R3b. After the coordinator found the live views much darker than the native proof, keep the preferred WebGPU canvas format and draw through a compatible sRGB view. Verify both canvas paths in hardware Chromium, including the eight-tree Hero Close-up and 64-tree landscape. Hold the large capture and gate for operator inspection.
- R3c. The operator found that European beech lost its texture when zooming out in Tree Studio. Preserve grain on trunks and medium branches using the actual projected footprint. Check live beech at 2.5 and 7 m and oak at 3 and 8 m. Keep the existing resolution and redraw limits and stop again for operator inspection.
- R4. Preserve all thresholds including continuity and resolution. Only after small-stand proof, inspect eight frames from one 1,024-tree 1080p run, compare GPU mean with the historical pre-e2045acf3 R3 measurement (12.575750 ms, 1,098.06 MiB) and keep settled allocation under 1,100 MiB.
- R5. Run requested narrow checks, Wasm and TypeScript builds, live proof, independent Main Codex review through SHIP and the repository gate. Leave a clean local branch.

## Boundaries

Material shaders, atlas implementation, narrow tests and this evidence. The coordinator extended the scope for R3b to the canvas setup in device.rs, web.rs and web/forest.rs. For the endpoint fixes the coordinator also authorized replacing the unused smooth flag in forest/gpu_table.rs with the authored depth and correcting the highlight paragraph in README.md. No growth, harness, streaming, preset, geometry or allocation changes. No push or merge.

## Decision Context

The operator selected Main Codex gpt-6.3-astra high for implementation and review. Base e2045acf3 has two Hero fixed-point corrections and no Forest displacement. Both sample the same two circular projections. Use the atlas already bound in both passes. At the base the Forest table carried radius, ridge, furrow and occlusion but lacked the Hero depth override and smooth-mark controls.

Use [Tatarchuk's filtered visibility and intersection method](https://cgg.mff.cuni.cz/~pepca/lectures/pdf/Tatarchuk-ParallaxOcclusionMapping-Sketch-print.pdf), [rough diffuse theory](https://arxiv.org/abs/2410.18026), [microfacet multiple scattering](https://gpuopen.com/download/publications/Bounded_VNDF_Sampling_for_the_Smith-GGX_BRDF_%28Supplementary_Document%29.pdf) and [Habel et al. on leaf thickness and transmission](https://www.cg.tuwien.ac.at/research/publications/2007/Habel_2007_RTT/) as references for real-time approximations.

[Proof and limitations](../evidence/photoreal-bark-and-materials/SUMMARY.md)

## Digest

[inferred] Repeat the R3 seed and young-tree poses alongside a larger trunk. Share resolved shading across both draws. R1–R2 cover materials, R3–R4 cover visual and measured proof, R5 covers delivery. The generator and renderer layouts stay fixed.

## Walk-distance checkpoint

The operator reported “i don't see any changes to textures” on the live landscape. Reproduced on the paused build with a lower-trunk comparison holding the mesh and camera fixed. The old extra contrast filters retained only 2.7% of the normal response above 1 mm per pixel. The new distance test disables the analytic plate overlay and the view walk, so the baked relief itself has to remain visible.

Keep the 512² atlas. Two stretched, irregular networks supply the outer plates and smaller overlapping scales. A separate baked skin coverage follows pore density, span, strength and curl. Both draws already evaluate the broad mottling at full stem coordinates, freeing its redundant bake input. Normal, height and cavity use the filtered mip response. Only fine pigment and fibre detail receive an extra cutoff. Ridge width, local girth, footprint and view direction bound both ray walks. Lift transmitted light where exposed green tissue faces the sun, with dense veins absorbing more light. [Measured comparison](../evidence/photoreal-bark-and-materials/SUMMARY.md#walk-distance-checkpoint).

## Tree Studio grain

On the sRGB build the beech grain control changed the 2.5 m patch by less than one ten-thousandth of an 8-bit level and had no effect at 7 or 18 m. The old draw forced coarser mips with distance and suppressed fibre contrast before the grain became subpixel. Measure the actual projected widths of the two texture charts, integrate the noise under each pixel, and bake the wider bundles and folds into the existing mip chain. The normal and pigment response can develop on a young limb before it can carry full-depth displacement. [Live comparison](../evidence/photoreal-bark-and-materials/SUMMARY.md#tree-studio-grain).

## Filter cost

On the approved build the close Hero oak and birch exceeded the requested 0.15 ms budget. The coordinator requested the same appearance at walking distances with lower filtering cost before the sole valley run. Replace the variable lattice traversal for the two fine octaves with a fixed four-site estimate of value and slope. Keep the footprint from the actual texture derivatives, the baked mid-scale bundles and the independent limb skin response. [Final timings](../evidence/photoreal-bark-and-materials/SUMMARY.md#final-five-pair-timings).

## Endpoint and distance checks

The same full-radius trunk must render identically when changing young furrow strength if ridge scale is zero or the wood is fully mature. A young ridged control must respond. Keep longitudinal ridges with zero plate scale and omit the transverse plate networks at that endpoint. Zero depth disables the height walk in both passes. The Forest material row carries this value in its existing fourth bark-extra component. Avoid detailed lighting for shoots too thin to resolve, retaining pigment, sunlight, crown bounce and shadow. Compare the small scenes again against the same base, including establishing and wide.

## R4 disposition

The sole approved run peaked at 1,138.91 MiB. The coordinator accepted the missed 1,100 MiB absolute target as an external wood allocation issue on the inherited base. The material budget remains fixed. Historical wood residency rose from 419.34 to 460.18 MiB, while the atlas still reported 22,369,600 bytes. The allocation code is unchanged from e2045acf3. The coordinator ruled out another large capture and changes to the forest arenas. [Measurement and limits of the comparison](../evidence/photoreal-bark-and-materials/SUMMARY.md#one-1024-tree-valley-capture).

## Friction

Local RAM contention added an initial 23 queue ticks, two further waits of eight and four minutes and several shorter waits. The operator requested batching and the sibling branch also used the same desk. Grouping related builds and checks amortized the delay. The live browser connection stalled for over two minutes. The headless render fallback reported no WebGPU adapter. The dedicated Chromium bark probe needs a headless override here. No desktop window was opened. The local evidence harness initially selected a different core build by timestamp after a guard ran. Pinning it to the artifact linked with the base example resolved the mismatch without changing production tooling.

The pre-checkpoint batch queued for a further 24 ticks while only 4 GiB was available, even after the sibling job had finished. The remedy is local capacity and scheduling. After RAM recovered the coordinator resumed the small stand and requested a visual checkpoint. The coordinator approved the visual result at 885013806 and requested a cheaper filter before the single valley capture.

Two local measurement shells exited during the fourth and fifth pairs. Running the remaining pair in the foreground and retaining only whole before/after pairs completed the sample. Keep individual logs per pair for future long measurements.

The first Tree Studio gallery preview timed out after 20 seconds and the verification shell was interrupted after logging its last result. Combining each pair into a single preview image and running the confirmation tests in a separate foreground invocation resolved both local issues.

GPU contention during the optimized measurements invalidated three pairs, about 75 seconds of work. Preserve each attempt, accept only whole pairs that return four valid timestamp reports and schedule the sole valley measurement separately from other GPU work. Bundled Chromium with explicit Vulkan flags resolved the earlier adapter failure. These are local scheduling and launch issues.

The first full gate exposed bark_distance, which was absent from the focused batch. Include it alongside smooth_bark for any bark filtering change. Reusing the probe after the full build selected a different wgpu artifact by timestamp. Pinning the same library as the reference build restored the measurement in under a minute. This local linking issue joins the earlier core artifact issue and needs no product change.
