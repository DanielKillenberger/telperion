---
id: path-b-sdf-palmate-leaves-and-bullation
title: Resolve radiating blades and pillowed leaf tissue in Studio and Forest
after: [photoreal-bark-and-materials]
---

## Goal

Daniel wants Japanese maple to read as a serrated star and leaf tissue to catch light from either side, from one blade to a crown. This replaces the approach of Draft #229.

## Acceptance Criteria

- **R1** Expose continuous palmate radiation, serration depth and frequency through the catalogue, wire, presets, TS and reference. At zero they contribute nothing. Bake signed edge coverage at 1024² with nonzero quadrature. Match 4× hardware coverage in both depth and colour passes and cut out shadow casters. Use no more triangles. Show five to seven pointed rays on maple, rounded deep oak lobes and fine teeth on cherry, beech, birch and maple. Preserve needles and isolate blossoms.
- **R2** Resolve branching veins, raised vascular pigment, puffed tissue, multiscale mottling, blush and deterministic variation. Check front light, transmission, wax and matte undersides, and smooth petal sheen.
- **R3** Compare seed 1 against ce16eb8c4 on RTX 3080 at 1920×1080, 4×, under the GPU lock. Inspect paired front, back and whole views of maple, oak, cherry, beech and spruce, plus cherry bloom. Keep Studio p50 within +0.50 ms. Run the named guards, leaf and render tests, package build, budgets, typecheck and node tests. Obtain Main Claude Fable review, leave a draft unmerged and monitor CI.

## Boundaries

Procedural fields only. No species code, bark, scene lighting, plugins or FFI changes. Include only the additional leaf binding and allocation paths clarified by the coordinator. Skip the full local gate at Daniel's request.

## Decision Context

At ce16eb8c4 the strip samples a notched half-width and both shadow pipelines bind positions alone. The atlas allocator selects 512 and the bake derives its sample count by truncation. Use a cupped carrier and retain analytical morphology in its anatomy descriptor across worker transfer. Evaluate the same filtered field for depth and colour. Bind a separate leaf-only view to shadows so the shadow target is never sampled while being written.

[Gallery observations and GPU measurements](../evidence/path-b-sdf-palmate-leaves-and-bullation/RESULT.md)


## Digest

[inferred] Use the existing seed 1 hero framing for matched measurements. R1 changes outlines and coverage, R2 changes tissue and R3 checks quality and cost. Only leaf paths are in scope. No open design questions.

## Friction

- Atlas allocation and shadow binding paths differed from the brief. The coordinator confirmed the leaf-only paths after inspection. Start future scope lists from the allocation and draw call sites.
- Shared GPU lock contention delayed the first capture. Compiling focused tests before taking the lock shortened subsequent holds.
- Temporary Git fixture setup failed in the first Node run. A worktree-local TMPDIR and the default test worker count passed the unchanged suite. This was a local setup issue.
- Three mixed-storage expectations live alongside bark tests. The coordinator approved just those leaf-byte corrections. Include mixed-storage tests in future atlas sizing checks.

## Host ruling on export scope

The Studio and Forest shaders consume the analytic leaf field. Public Wasm also returns the signed coordinates and the eight outline values. On 14 December 2026 the host excluded offline Three.js and GLB geometry-only export from this change. Those consumers show the carrier, so exported broadleaves lose their cut silhouette. Preserving those silhouettes in geometry-only output is a known follow-up. Static images and extra triangles would violate R1.
