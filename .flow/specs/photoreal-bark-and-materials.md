---
id: photoreal-bark-and-materials
title: Resolve bark relief and leaf optics in both renderers
after: [continuous-tree-space-r3]
---

## Goal

Make the same bark feel deep on a nearby trunk and the same leaves transmit and reflect light in both views without increasing forest memory or distant cost.

## Acceptance Criteria

- R1. Use continuous material and radius controls, shared filtered height intersections, three or four sun samples, fine fibre and pore detail, rough diffuse, warm matte recesses and dielectric highlights. Fade out the walks on twigs and at distance. Preserve the lit and shaded sides.
- R2. Share cuticle and epidermal reflection with variance filtering, energy compensation, refracted forward scattering, differential vein absorption and cell relief. Preserve shaded canopy bounce.
- R3. Inspect matched Hero and eight-tree images including grazing bark and backlighting. Compare five alternating RTX 3080 pairs for close oak and birch and the grove at rest, close, wide and in wind. Target less than 0.15 ms added close Hero cost and zero distant cost. Keep 22,369,600 atlas bytes.
- R4. Preserve all thresholds including continuity and resolution. Only after small-stand proof, inspect eight frames from one 1,024-tree 1080p run, compare GPU mean with the historical pre-e2045acf3 R3 measurement (12.575750 ms, 1,098.06 MiB) and keep settled allocation under 1,100 MiB.
- R5. Run requested narrow checks, Wasm and TypeScript builds, live proof, independent Main Codex review through SHIP and the repository gate. Leave a clean local branch.

## Boundaries

Material shaders, atlas implementation, narrow tests and this evidence only. No growth, harness, streaming, preset, geometry or allocation changes. No push or merge.

## Decision Context

The operator selected Main Codex gpt-6.3-astra high for implementation and review. Base e2045acf3 has two Hero fixed-point corrections and no Forest displacement. Both sample the same two circular projections. Use the atlas already bound in both passes. The Forest table carries radius, ridge, furrow and occlusion but lacks the Hero depth override and smooth-mark controls.

Use [Tatarchuk's filtered visibility and intersection method](https://cgg.mff.cuni.cz/~pepca/lectures/pdf/Tatarchuk-ParallaxOcclusionMapping-Sketch-print.pdf), [rough diffuse theory](https://arxiv.org/abs/2410.18026), [microfacet multiple scattering](https://gpuopen.com/download/publications/Bounded_VNDF_Sampling_for_the_Smith-GGX_BRDF_%28Supplementary_Document%29.pdf) and [Habel et al. on leaf thickness and transmission](https://www.cg.tuwien.ac.at/research/publications/2007/Habel_2007_RTT/) as references for real-time approximations.

[Proof and limitations](../evidence/photoreal-bark-and-materials/SUMMARY.md)

## Digest

[inferred] Repeat the R3 seed and young-tree poses alongside a larger trunk. Share resolved shading across both draws. R1–R2 cover materials, R3–R4 cover visual and measured proof, R5 covers delivery. The generator and renderer layouts stay fixed.

## Friction

Local RAM contention added an initial 23 queue ticks, two further waits of eight and four minutes and several shorter waits. The operator requested batching and the sibling branch also used the same desk. Grouping related builds and checks amortized the delay. The live browser connection stalled for over two minutes. The headless render fallback reported no WebGPU adapter. The dedicated Chromium bark probe needs a headless override here. No desktop window was opened. The local evidence harness initially selected a different core build by timestamp after a guard ran. Pinning it to the artifact linked with the base example resolved the mismatch without changing production tooling.

The final batch queued for a further 24 ticks while only 4 GiB was available, even after the sibling job had finished. The remedy is local capacity and scheduling. The [intermediate proof](../evidence/photoreal-bark-and-materials/SUMMARY.md#intermediate-measurements-before-the-final-footprint-adjustment) distinguishes the timed shader from the latest changes. Final timings, the single valley run, review and gate remain pending.
