---
id: seamless-branch-junction-fillets
title: Seamless branch junction fillets
after: [vascular-strand-weave, amphora-storage-profile]
---

## Goal

At a structural fork, carry the parent surface and its lighting into the limb. The baobab reference shows a broad sweep below a horizontal arm with a short return in the crotch. Apply one law to existing branch exits across the catalogue. Keep growth, stochastic branch fate and preset rows unchanged.

## Decision Context

Main Codex Astra builds by operator choice. Base 87cd93c2119a8a1d6d13a000039c5e68ef54d5b4 contains #262, #264 and #263. In samples.rs branch_run sinks and bounds the first ring. shoulders.rs adds relief and can enlarge even the buried ring. Curve retains the parent run but CPU polygon, Hero tube_vertex and Forest emit_ring_vertices evaluate each run's own profile and normal. wood.wgsl rotates normals with wind and applies bark.wgsl displacement after emission. The requested weld concerns the underlying wood. Independent bark coordinates, displacement, wind transforms and approximating polygons preclude an exact shared edge at every LOD.

### Proposal for host approval

Prepare a sparse table once after run ordering in Curve. Exclude roots, trunk, shaped cells and grounded stool feet. Let r be the first free ring radius, R the parent's radius at the socket. Use w = smoothstep(.025,.075,r) × smoothstep(.045,.16,r/R), lengths in metres. Do no preparation when w = 0. Recheck the cap against the parent's inscribed wall including relief. Reduce only excess radius to keep the full disk inside. Preserve the centre and fan. Include skirt displacement in bounds and culling.

Sample 32 periodic child meridians. Along each meridian find the first inside-to-outside crossing of the profiled child with its actual bearer. Project to the nearest local parent centreline span, evaluate azimuth in its transported frame and reuse the CPU profile and derivatives including oval, buttress, shoulders and strands. Bisect a bracketed radial residual to 0.0001r. At this child distance s0, project the outward child radial onto the parent tangent plane, normalize to U, and map a step of .30r along U back onto the bearer. Call that surface point Q and its outward normal N. Use the reprojected tangent U at Q. Avoid extrapolating beyond an end or across an unrelated bend.

For s ≥ s0 set t = clamp((s−s0)/(.90r),0,1), H = t²(3−2t). For ordinary vertex P and normal n the full fillet is

    F = mix(Q − .60(s−s0) U, P, H)
    M = normalize(mix(N, n, H))

Thus F starts tangent to the parent, M starts at N, and both return with zero blend derivative. For s below s0, use F = mix(Q, P, H) to avoid extending the tangent outside the wall, with t = clamp((s0−s)/min(.45r,s0−s_cap),0,1), preserving the cap. Apply w to the difference from ordinary position and normal and renormalize. Interpolate adjacent angular records with periodic wrap. Multiply w by smoothstep(0,.45r,s0−s_cap) × smoothstep(0,.90r,s_end−s0) and angular conditioning, fading over 0…0.15 for outward crossing speed and 0…0.20 for tangent projection length. A missing crossing has zero support. Test signed triangle orientation and burial on acute and codominant fixtures before accepting this construction. A failure returns to host for design revision. Log coverage of partially supported exits.

### Transport and budget

Proposed mesh wire v8 → v9 adds a sorted list keyed by child first point. One header of eight words (first, r, start, end, cap distance, three zeros) followed by 32 × 12 f32 (s0, weight, Q.xyz, N.xyz, U.xyz, zero). Validate run membership, ordering, spans, finite fields, directions, weights and lengths before indexing. Hero stores contiguous floats padded to 28-float section rows, addressed by word 11 of the first existing site row or a count-zero header for a collar alone. Preserve site sorting and cluster tag semantics. Forest packed v6 → v7 uses sparse directory words 4 and 5 for tail-relative offset and length in eight-word rows. Permit empty site lists only with valid collar data. Preserve relocation, streaming, felling, existing point and segment strides and 176-byte ForestTreeGpu.

Use one WGSL helper shared by both emitters with binding-specific loads. No new dispatch, binding, vertex attribute or per-point word. At most 1,568 bytes of data per active run before alignment and directory, two neighboring records per affected vertex, no parent search in shaders. Reuse existing site dispatch so twigs have no table loads, collar arithmetic or subdivision. Keep ordinary specialization when no active records. Refine only overlapping intervals in CPU/Hero error planning and Forest endpoint sampling, targeting at most .15r station spacing at close views. Preserve ribbons, bark coordinates, limb ownership and view budgets.

### Base observation

On the unchanged base, the existing organic_cambial_fluting_gallery vascular_sectors test passed its RTX 3080 capture assertion. In raw/repro/sector_000_clay.png the seed-13 beech's right arm terminates against the trunk near (615,495) with a distinct dark edge even without bark displacement. This establishes the visual defect on Hero. The quoted angle range, other species and other executors remain unmeasured.

## Acceptance Criteria

- **R1** Produce an asymmetric, parent-conformal skirt and a continuous return from parent to child normals over 0.6–1.2 child radii on structural exits. Fade by radius and ratio. No exposed caps, cavities, folds or twig work. Check acute forks, relief, seed variation and both sides of the angular seam.
- **R2** Match CPU, Hero and Forest, preserving UVs, wind, LOD and asynchronous streaming. Run focused surface, fork, shoulder, wire, shader and GPU tests, generation_limit_guard, compile_size, package build, artifact budgets, typecheck and npm tests. Keep assertions intact and reproduce any local render failure on base.
- **R3** Compare matched RTX 3080 1024×1024 whole trees and close forks on Oregon White Oak, European Beech, Mediterranean Olive and both Madagascar and African Baobab. Inspect bare and clay junctions and alternate base/head GPU timings on Hero and Forest. Verify live NVIDIA Studio and 256-tree Forest. Record [results](../evidence/seamless-branch-junction-fillets/RESULT.md), raw/{before,after} PNGs, JPEG sheets and PNG-PATHS.txt for independent QA.
- **R4** Obtain cross-family SHIP, verify all 14 GitHub checks and leave the PR draft and unmerged. No separate security pass.
- **R5** [inferred] On full-weight analytic anchors require parent position within .001r and normal dot ≥ .999. Between anchors target .02r and .99. Measure signed triangle orientation, support fraction, bytes, generation time and GPU median of five paired warm samples. Target ≤5% median frame regression per rig. Verify inactive vertices match base and fine twigs allocate no collar records or extra rings.

## Boundaries

No new parameters, species rules, growth or preset changes, topology union, SDF, material rewrite or replacement of the Curve pipeline.

## Open Questions

- **Host** — Approve the sampled tangent construction, support fades, sparse wire and timing limits? Is a tolerance-based underlying wood weld with no extra twig loads or math sufficient given independent mesh sampling and a shared shader branch? Exact shared topology or literal zero extra executed instructions on a mixed draw would require another design.

## Digest

[inferred] R5 proposes positional, normal and cost limits. Carry each parent's measured surface into existing structural branches through a sparse per-exit table. R1–R2 cover shape and executor parity, R3 covers five species and live proof, R4 stops at a green draft. Host approval of math, transport, tolerances and cost is pending.
