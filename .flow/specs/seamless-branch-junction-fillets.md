---
id: seamless-branch-junction-fillets
title: Seamless branch junction fillets
after: [vascular-strand-weave, amphora-storage-profile]
---

## Goal

At a structural fork, carry the parent surface and its lighting into the limb. The baobab reference shows a broad sweep below a horizontal arm with a short return in the crotch. Apply one law to existing branch exits across the catalogue. Keep growth, stochastic branch fate and preset rows unchanged.

## Decision Context

Main Codex Astra builds by operator choice. Base 87cd93c2119a8a1d6d13a000039c5e68ef54d5b4 contains #262, #264 and #263. In samples.rs branch_run sinks and bounds the first ring. shoulders.rs adds relief and can enlarge even the buried ring. Curve retains the parent run but CPU polygon, Hero tube_vertex and Forest emit_ring_vertices evaluate each run's own profile and normal. wood.wgsl rotates normals with wind and applies bark.wgsl displacement after emission. The requested weld concerns the underlying wood. Independent bark coordinates, displacement, wind transforms and approximating polygons preclude an exact shared edge at every LOD.

### Host decision, 17 Dec 2026

Prepare a sparse table once after run ordering in Curve. Exclude roots, trunk, shaped cells and grounded stool feet. Let r be the first free ring radius, R the parent's radius at the socket. Use w = smoothstep(.025,.075,r) × smoothstep(.045,.16,r/R), lengths in metres. Do no preparation when w = 0. Recheck the cap against the parent's inscribed wall including relief. Reduce only excess radius to keep the full disk inside. Preserve the centre and fan. Include skirt displacement in bounds and culling.

Sample 32 periodic child meridians. Along each meridian find the first inside-to-outside crossing of the profiled child with its actual bearer. Project to the nearest local parent centreline span, evaluate azimuth in its transported frame and reuse the CPU profile and derivatives including oval, buttress, shoulders and strands. Bisect a bracketed radial residual to 0.0001r. At this child distance s0, project the outward child radial onto the parent tangent plane, normalize to U, and map a step of .30r along U back onto the bearer. Call that surface point Q and its outward normal N. Use the reprojected tangent U at Q. Avoid extrapolating beyond an end or across an unrelated bend.

For s ≥ s0 set t = clamp((s−s0)/(.90r),0,1), H = t²(3−2t). For ordinary vertex P and normal n the full fillet is

    F = mix(Q − .60(s−s0) U, P, H)
    M = normalize(mix(N, n, H))

The 25° crotch fixture showed a reversed normal against the surface at 0.37r. In the approved angle-dependent return, M uses a width of r × (.90 − .30 smoothstep(.30,.85,−n·N)) above the crossing. A cap that exceeds the wall at one of 64 samples contracts to the fitting scale with a 1% inset and eases back to the ordinary envelope over .45r.

Thus F starts tangent to the parent, M starts at N, and both return with zero blend derivative. For s below s0, use F = mix(Q, P, H) to avoid extending the tangent outside the wall, with t = clamp((s0−s)/min(.45r,s0−s_cap),0,1), preserving the cap. Apply w to the difference from ordinary position and normal and renormalize. Interpolate adjacent angular records with periodic wrap. Multiply w by smoothstep(0,.45r,s0−s_cap) × smoothstep(0,.90r,s_end−s0) and angular conditioning, fading over 0…0.15 for outward crossing speed and 0…0.20 for tangent projection length. A missing crossing has zero support. Test signed triangle orientation and burial on acute and codominant fixtures before accepting this construction. A failure returns to host for design revision. Log coverage of partially supported exits.

### Vascular handoff added 17 Dec 2026

Daniel’s Telperion crop shows longitudinal channels ending against a straight trunk. vascular.rs prepares each branch from its own downstream outlets. Only trunks pull their starts toward root collars. Existing strand_term carries the same phase law on GPU. Carry the parent's actual signed crest and valley field over the weld, including bend, taper and spiral, without changing the anatomical route at the next fork.

At each Q store the dimensionless signed parent vascular::profile value multiplied by the parent's local cambial weight, sampled at Q's parent azimuth and distance. Sample the parent after its own handoff in parent-first order. Use the child transported meridian as the coordinate, so a crest traveling around a bent parent enters the child at the corresponding physical azimuth. Interpolate the inherited field A, contact distance s0 and support w with periodic monotone cubic Hermite interpolation. Store slopes per meridian interval as harmonic means of adjacent secants with zero at extrema. Convert the cubic derivative to radians by multiplying by 32/(2π). For ordinary child dimensionless strand field B, use

    u = clamp((s−s0−.45r)/(1.8r), 0, 1)
    k = w (1−u²(3−2u))
    G = B + k (A−B)
    ∂G = ∂B + k (∂A−∂B) + ∂k (A−B)

Differentiate angular and axial coordinates including s0 and w. Apply the existing child radius gate, fluting strength, taper derivative and Forest resolution weight once. Replace only the vascular term before oval scaling. At full support G starts in the parent phase, then splits or merges into the child field by 2.25r. No azimuth winner, no new outlet or parameter. Q and N still anchor the full weld exactly. Solve contact on the original child envelope before applying this correction. Check the shifted surface for burial and folds. Fluting zero bypasses handoff exactly, leaving the requested global fillet active.

socket_contact in bark.wgsl receives screen derivatives of the smooth normal in wood.wgsl. Check paired bare and clay images at pipe-model stations, including the remote face away from the collar. A step there can survive a child-only weld. Compare real concavity on the same camera. No global masking or reduction of weathering. Escalate a remaining independent defect with evidence.

### Transport and budget

Mesh wire v8 → v9 adds a sorted list keyed by child first point. One header of eight words (first, r, start, end, cap distance, reserved, cap contraction, reserved) followed by 32 × 16 f32 (s0, weight, Q.xyz, N.xyz, U.xyz, A, slopes for s0, weight and A, zero). Validate run membership, ordering, spans, finite fields, directions, weights and lengths before indexing. Hero stores exactly 19 section rows per collar. Cluster flag 128 selects a fillet and header word 5 carries the original site tag. A 31-span coverage mask occupies the redundant level-zero error word. This keeps planning independent of the section binding. Ordinary site and shape tags are unchanged. Forest packed v6 → v7 uses sparse directory words 4 and 5 for tail-relative offset and length in eight-word rows. Permit empty site lists only with valid collar data. Preserve relocation, streaming, felling, existing point and segment strides and 176-byte ForestTreeGpu.

Use one WGSL helper shared by both emitters with binding-specific loads. No new dispatch, binding, vertex attribute or per-point word. At most 2,080 bytes of data per active run before alignment and directory, two neighboring records per affected vertex, no parent search in shaders. Reuse existing site dispatch so twigs have no table loads, collar arithmetic or subdivision. Keep ordinary specialization when no active records. Refine only overlapping intervals in CPU/Hero error planning and Forest endpoint sampling, targeting at most .15r station spacing at close views. Preserve ribbons, bark coordinates, limb ownership and view budgets.

### Base observation

On the unchanged base, the existing organic_cambial_fluting_gallery vascular_sectors test passed its RTX 3080 capture assertion. In raw/repro/sector_000_clay.png the seed-13 beech's right arm terminates against the trunk near (615,495) with a distinct dark edge even without bark displacement. This establishes the visual defect on Hero. The quoted angle range, other species and other executors remain unmeasured.

## Acceptance Criteria

- **R1** Produce an asymmetric, parent-conformal skirt and a continuous return from parent to child normals over 0.6–1.2 child radii on structural exits. Fade by radius and ratio. No exposed caps, cavities, folds or twig work. Check acute forks, relief, seed variation and both sides of the angular seam.
- **R2** Match CPU, Hero and Forest, preserving UVs, wind, LOD and asynchronous streaming. Run focused surface, fork, shoulder, wire, shader and GPU tests, generation_limit_guard, compile_size, package build, artifact budgets, typecheck and npm tests. Keep assertions intact and reproduce any local render failure on base.
- **R3** Compare matched RTX 3080 1024×1024 whole trees and close forks on Oregon White Oak, European Beech, Mediterranean Olive and both Madagascar and African Baobab. Inspect bare and clay junctions and alternate base/head GPU timings on Hero and Forest. Verify live NVIDIA Studio and 256-tree Forest. Record [results](../evidence/seamless-branch-junction-fillets/RESULT.md), raw/{before,after} PNGs, JPEG sheets and PNG-PATHS.txt for independent QA.
- **R4** Obtain cross-family SHIP, verify all 14 GitHub checks and leave the PR draft and unmerged. No separate security pass.
- **R5** [inferred] On full-weight analytic anchors require parent position within .001r and normal dot ≥ .999. Between anchors target .02r and .99. Measure signed triangle orientation, support fraction, bytes, generation time and GPU median of five paired warm samples. Target ≤5% median frame regression per rig. Verify inactive vertices match base and fine twigs allocate no collar records or extra rings.
- **R6** Carry signed vascular phase from trunk onto structural boughs. Check periodicity, crest and valley alignment, derivative continuity and return to independent distal routes. Compare 12/12 dormant cases for the handoff in isolation. Preserve all preset inputs.
- **R7** Add matched RTX 3080 macro pairs for Telperion, Laurelin, European Beech musclewood, African and Madagascar Baobab. Check horizontal socket-contact steps on both legends and distant madagascar_07, retaining real concave shading. Independent visual QA follows standard Main Claude Fable 5.2 code review.

## Boundaries

No new parameters, species rules, growth or preset changes, topology union, SDF, material rewrite or replacement of the Curve pipeline.

The first active Hero frame exposed a ninth measure binding when planning read the section table. The coverage mask fixed the layout and the matched gallery rendered at scale one. The Telperion buttress device test also found a normal dot of 0.5757835 when rounding chose opposite one-sided derivatives. Snapping within 1e−5 meridian intervals gave 1.000000 on both trees.

The host approved tolerance-based underlying contact, the shared branch, math, strand transfer, sparse transport and timing budget. The consolidated 17 Dec sign-off on 4ec3a897a supersedes the earlier linear table. Periodic Hermite slopes remove the need to snap to one-sided derivatives. Skirt reach may vary smoothly with exit angle.

## Digest

[inferred] R5 proposes positional, normal and cost limits. Carry each parent's measured surface into existing structural branches through a sparse per-exit table. R1–R2 cover shape and executor parity, R3 covers five species and live proof, R4 stops at a green draft. R6–R7 cover strand flow and contact shading. The host approved the design on 17 Dec 2026.

## Friction

The first beech crop exceeded scale one. A near plane tied to target distance kept matched cameras within budget. An extra binding in the first Hero measure pass exceeded the eight-binding limit. The cluster mask removed that read. Shared queue admission delayed the live checks by multiple 30-second intervals. Grouping sequential checks reduced contention. This last item concerns machine scheduling only.

## Review follow-up

Count 19 section rows for each fillet before Hero allocation. Keep the reserved site word zero when a fillet has no sites, avoiding a NaN payload. The approved larger table fits the same v9/v7 draft wire versions. Hero zero-pads the last section row, Forest stores exactly 65 rows.

## First visual review and host amendment, 17 Dec 2026

Independent QA vetoed exposed slivers in musclewood, dark or scalloped bark in oak, olive and Telperion, and a shelf in the Laurelin crotch. Host-approved option A supersedes the two reserved chart fields above. Preserve the 2,080-byte record, v9/v7, the 176-byte Forest row and all existing bindings, dispatches and vertex attributes. Retain the geometric tolerances and 5% median frame limit.

- V3 varies reach between .23r and .30r by the local opening. Sink the buried return along −N with zero initial slope. Where the crossing distance or wall position jumps, taper support on both sides of that edge over four angular samples.
- V1/V2/V4/V5 use the parent radius at the attachment in header word 7. Each final meridian word carries 11 bits of parent grain angle and rationally encoded axial offset and radius (10 and 9 bits relative to the attachment). Add one exponent unit to keep all 30-bit payloads finite and normal. Unwrap each arc along its short direction and extend the bearing chart inward perpendicular to the unrolled contact chord.
- Tag active wood vertices using the positive radius band beginning at 2³³. Two exponent-biased words carry child and parent distance and angle. The radius word carries two 12-bit radii and a five-bit share. Ordinary vertices and cut faces stay byte-identical. Decode before interpolation, including the caster's radius. Interpolate both angles on the unit circle. Premultiply the parent chart by its weight so a neighboring ordinary vertex contributes zero.
- The weighted skirt inherits the parent chart at contact and returns to its own over .04r–.78r. Blend displacement and both independently sampled materials, including normal, colour, roughness and occlusion. Keep screen derivatives uniform and skip the second material evaluation at share ≤ .001. Attenuate false socket darkening over the weld. Leave ordinary creases intact. Check the actual packed values on GPU, periodic continuity, live paths and all paired pictures before a second independent review.
- Correct the sag of a chord floating over a concave parent. Let g = min(0, ΔN·ΔQ), x the meridian fraction, and b the linear interpolation of adjacent edge means at the two endpoints. Add N × (0.8 x(1−x) g + 0.35 b smoothstep(0,.10r,s−s0)) before blending. Contact anchors do not move and the inset agrees on shared meridians. The larger-scale wall and crossing jumps still taper support. The [evidence](../evidence/seamless-branch-junction-fillets/RESULT.md) records the rejected alternatives and the concurrent and isolated live measurements.

### Review correction to option A

Use a 19-bit biased distance with four exponent and fifteen fraction bits. Add one metre before packing and subtract it after decoding. At 20 m the spacing is about 0.49 mm. The Forest test repeats its weld at 20.5033 m to catch the old 7.8 mm step. Round the rational chart fields at the same scale as their inverses, excluding singular endpoint codes. Keep shared slopes and vertex storage unchanged.
