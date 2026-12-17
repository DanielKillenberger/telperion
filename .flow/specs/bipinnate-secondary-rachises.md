---
id: bipinnate-secondary-rachises
title: Bipinnate secondary rachises
after: [palmate-compound-and-fan-fronds]
---

## Goal

Let an existing leaflet's midrib persist as a secondary rachis. This pinna carries two ranks of smaller blades (pinnules) on a woody shoot or a rosette frond. The [probe audit](../evidence/bipinnate-secondary-rachises/RESULT.md) separates poinciana 25 from 25a and the fern 15 from its boundary test 15z. Host approved the design on 17 Dec 2026, tightening dormant overhead to zero within noise.

## Acceptance Criteria

- **R1** One continuous developmental propensity, dormant at zero. No species tests, count control, growth cap, new instance stream, shader, material, draw call or renderer change. All eleven public presets produce byte-identical tree artifacts at default settings against the base. Compare SHA-256 per preset, backend and same build settings, including elements, levels, placements and motion owners. Check omitted and explicit zero, existing pins, old input decoding and unchanged preset values. Report catalogue metadata changes separately.
- **R2** Connected tapered pinnae and individually shaded pinnules emerge by degree on both paths. Preserve primary pitch, taper, arch, gathering, terminal alignment, attached stalks, material variation, seed diversity, wind and prefix ownership. Test both paths on native and Wasm, including plan-only, mesh-only, combined and direct builds, finite packed geometry, valid indices, ground rest, containment, repeatability and named errors for invalid values or real allocation/representation failures.
- **R3 [inferred]** Sweep 512 steps plus near-zero and pair-birth cases at fixed seed. Track the same sites, vanishing new area, stationary primary frames before rest, and no whole-spray regrouping. Inspect intermediate stills and motion for gaps, clumps, popping, shimmer and loss of silhouette. Test compact and elongated blades, fractional counts, fan endpoints and both sides of the spray grouping boundary.
- **R4** Show matched RTX 3080 before/after at close, crown and moving forest views. Reproduce 25/25a and 15/15z, then fit separate Royal Poinciana, Jacaranda and Albizia or Acacia examples. Include once-pinnate and palmate controls. Keep camera, age, seed, light and non-treatment rows fixed within each pair. Show seeds 1 and 7, separate any retuning from the single-row change, and check live Studio and Forest including asynchronous streaming. Missing adapter means inconclusive.
- **R5 [inferred]** Apply the cost protocol below. Publish timings, geometry counts and sheets in the linked evidence. Obtain Main Claude Fable 5.2 SHIP, all 14 CI checks and an unmerged draft PR.

## Decision Context

### Proposed law [inferred]

One linear share `/canopy/pinnaContinuation` in [0,1], default 0, consumed by Plan and Expand. Wire 406 on this base. Shift to the next contiguous rank on rebase if a parallel builder lands first. Let d be that share on a non-card compound organ with positive rachis length and at least two whole primary leaflets. Otherwise d = 0. At zero bypass all added work before arithmetic, allocation or random draws. Use the existing seed, spray and leaf frames without consuming a random draw.

In each leaflet's unscaled local frame let L,W be element length and width. Use the existing blade section centres C(t), interpolating linearly between their midrib points from base to tip. Define the continued axis A(t) = C(t) − Z·0.12dLt², with Z the local face. This is local sag in addition to inherited curl and primary arch. Move each section vertex P to A(t) + (P − C(t))·[1 − d + 0.05d(1 − 0.75t)]. Thus the original tissue narrows to a tapered midrib. Retain its connector and seat. Attach to the drawn piecewise linear axis, including its sag at section endpoints.

Let q = 1 + 3L/W, h = L/q. For each integer 1 ≤ j < q place a pair at t = j/q. Pair vigour v = d·smoothstep(0,1,q−j)·(1−0.55t)·(1−leafletTaper·(1−t)). A new distal pair starts at zero when q crosses an integer. This spacing model links initiation to blade proportions. No rounded count parameter or recursive copy of a full blade.

With T the unit pinna tangent, X the transverse side and N = X × T, each side σ = ±1 grows along D = T cos θ + σX sin θ, θ = (60° + leafletPitch/4)·(1−0.2t). Use a continuous interpolated tangent through the sections. Length ℓ = 0.62Wv, width w = 0.84hv. At fractional distance u the centre is A(t) + ℓ(uD − 0.10u²N). Sample the existing outline and cup in this frame, with side D × N and local blade UVs. Use pointed ends and paired margin samples at u = 1/3 and 2/3. Reuse existing material, instance variation and attachment data. The shader’s absolute curl amplitudes are 68 and 30 mm. Give the blade physical UV reach s = uℓ/(ℓ+0.068) and opposite margins v = ±w/(w+0.030), reflecting both the diagonal and the margin handedness on the other rank. Scale the original axis coordinates by 1−d in detailed and strip geometry so the bare midrib stays at its attachment stations. Omit only collapsed zero-area geometry at storage precision.

### Geometry and cost [inferred]

Build the pinna once in core. Replicate it in the primary frame inside compound assembly, preserving the anatomy blade and connector offsets. Rosettes instead instance the pinna itself, including it in planning before rest. Keep the original undivided element as the grouping and site-area reference throughout the walk, also respecting the existing free-appression reference. This preserves the leaf allocation as division opens gaps. Check actual optical coverage and bounds independently. Update carried reach analytically and use the same pinna in the frond boxes and drawing.

| Probe | Pairs per pinna | Added near vertices / triangles per shared element before spray replication |
|---|---:|---:|
| 25, 25a | 8 | 2,496 / 1,664 for 26 pinnae |
| 15 | 34 | 408 / 272 per instanced pinna |
| 15z | 20 | 240 / 160 per instanced pinna |

Per pair add 12 vertices and 8 triangles at finest. No per-pinnule instance or full element tessellation. Check derived products and index offsets before allocation, reserve fallibly and report required bytes by store. Reuse the existing level slots. Finest is the complete mesh. Resolve pairs as two triangles per pinnule at intermediate scale where slots allow. Once gaps are subpixel replace the rank with a tapered strip per pinna following the same bend and matching projected area. Use the original envelope ladder. Measure what the area filter loses as half the mean clear gap between successive pinnules along a rank at the first transverse section. Weight by the lesser neighbouring length so a new distal birth contributes from zero, and scale by d as the midrib opens. Use this as the strip error floor above the intermediate mesh’s maximum geometric error. Retain attachment at every level and ensure the complete strip level including stalks uses disjoint vertices for Forest morphing. No new slots on short ladders. Verify post-spray index ranges and draw counts, and charge the proxy vertices and Forest morph buffers separately.

Use matched optimized CI binaries and isolated RTX timestamp queries at 1920×1080, fixed trajectories and lighting. Alternate baseline, head-zero and head-active in five blocks after 60 warm frames each, recording 240 frames per run. Compare dormant to baseline and active to matched zero, for Hero and eight-tree Forest separately. Report median and p95 GPU ms, draws, submitted triangles by level, placements, upload bytes, peak memory and build latency. Targets for normal crown views are ≤0% dormant within repeated-control noise and ≤15% active median overhead. Report close-up separately and compare Hero with the strategy's 2 ms goal. Recheck noise against repeated controls. Eight trees cannot establish 1,024-tree performance. Use the repository's small-scene red/green rule before any full-forest capture.

## Boundaries

No new presets, third rank, fern caudex, altered wood growth, world-space gravity simulation or forest pipeline replacement. A shared element cannot distinguish individual juvenile strips, spines and cauline blades on mixed crowns. Proposed scope keeps those combinations dormant while retaining pure divided fronds. No species coverage claim from the audit's planning allocation.

## Decision

Host approved the law, area reference, exclusions and thresholds. On 17 Dec 2026 the host also approved measuring the gap at the area filter in place of the distance between the tip and its proxy, after the initial estimate pinned all 3,546 Hero sites to fine geometry. The host approved the physical UV reach on 17 Dec 2026 after opposite-angle views isolated the curl. Collect paired 1024² PNGs under the ignored evidence raw directory. Check GPU idle before ABBA timing.

On 17 Dec 2026 the host approved four corrections after review. For a tiled spray, use the first detail level from index 1 that draws the original blade in every near copy. Keep the strip tip inside the shadow caster's tissue range with transverse coordinate d × f32::EPSILON and zero axial reach at full division. Fade the parent's baked cuts (lobes, fan, teeth) by 1−d as the pinnules acquire their own geometric outlines. Check that the joined level indices, including the strip and middle levels, fit their u32 addressing before allocation.

## Digest

**[inferred]** One row, aspect-derived spacing, preserved site allocation, compact LOD geometry and relative cost thresholds were approved by the host. The same leaflet midrib can carry fine blades in both crowns.

| In | Out | Proof |
|---|---|---|
| Shoots and pure fronds | Mixed special organs, new render paths | Native/Wasm, 11 hashes, RTX, live Studio/Forest |
| Host decision | No merge | Wire 406 and zero dormant overhead |
