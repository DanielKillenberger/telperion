---
id: cambial-burls-and-compression-wrinkles
title: Cambial burls and compression wrinkles
after: [seamless-branch-junction-fillets, amphora-storage-profile]
---

## Goal

Show the scattered small knots, asymmetric boss clusters and curved folds under loaded limbs visible in the owner's ancient baobab photograph. Preserve existing growth and each seed's branch and injury history.

## Acceptance Criteria

- R1. Mature storage boles and heavy axes carry many distinctly sized clusters in geometry. Preserve contact, grounding, continuous strength and CPU, Hero and Forest agreement. Fine detail adds zero polygons.
- R2. Both lit paths show filtered nodules and arcs around heavy exits, with crevice occlusion and normals. No seam, ring-edge bands, swimming or repeated stamp. At zero storage retain all 12 shipped presets byte for byte in native mesh, Wasm buffers and RTX stills.
- R3. Pair 1024² RTX 3080 PNGs on b309cfea83778248f08304e408002aaedb9d0105 and branch using fixed cameras. Both baobabs at seeds 1, 7, 13, 42 get whole, bare, collar and belly. Olive and Oregon white oak get heavy exit crops. [inferred] Use the amphora gallery controls and both dormant and storage-enabled comparisons for olive and oak. Inspect every pair. Keep raw/{before,after}, PNG-PATHS.txt, JPEG sheets and [result](../evidence/cambial-burls-and-compression-wrinkles/RESULT.md).
- R4. Zero added dormant Hero work in surfacing and draw. [inferred] Require active median GPU frame increase ≤5% in each paired Hero and Forest workload. Alternate five warm base/branch pairs with GPU timestamps, same camera, resolution and tree set. Report separate dormant pass medians and noise alongside structural proof of zero added instructions. Check live Studio and asynchronous 256-tree Forest WebGPU after an eight-tree smoke test.
- R5. Focused core, materials, surface, shader and device tests, both guards, full gate, npm build, artifact budgets, typecheck and npm test. Preserve assertions. Require SHIP and 14/14 green checks on an unmerged draft.

## Boundaries

No new traits, presets, growth draws, species cases, changes to socket_contact, tessellation rules, bindings or vertex strides. No merge or separate security review. Host reserves README and Studio for a parallel builder.

## Decision Context

The operator chose Main Codex Astra to build. The base includes #263 and #266. In grow/storage.rs the skeleton already assigns tissue by section, resolves dormant buds using lineage and records healed scars. Surface shoulders.rs currently gives each callus one compact lobe and tapers it near ground. The two curve emitters evaluate the same site shape. Hero selects CAMBIAL_SITES even on zero-storage trees with fillets or strands. The material cannot infer activity from this flag. Both wood shaders already interpolate the 5-bit parent chart share across the skirt.

### Host-approved law, 17 Dec 2026

- Reuse the callus centre and its projected radial frame. Let m = local tissue × smoothstep(.035,.105,r), v = healing, a = sqrt(scar radius/r). Merge the original lobe into a broader irregular core and offset satellite with common scale t = .45 + .55 hash(lineage), h = .75 r m sqrt(v) (a+.12) t / sqrt(1+(a+.12)²). Use heights h and .55h × smoothstep(.55,.85,v), spans (1.10+.45t)r and .88r, sharpness 14/t and 26/t, offsets +.12r and −.20r along and opposite signed .14 and .38 radians around (handedness from lineage). Reuse ground and axis taper, bounds and derivatives. No artificial count. Tune amplitudes, widths and frequency against paired crops and geometric checks.
- For the new lobes only use a healing lip fold of .005+.02m. Recover m once per ring from non-strand sites for those lips, taking max of m times (1−x²)² on axial support, x=(along−centre)/span. This estimates local mature callus coverage independently of azimuth. At each exit the child’s first section contributes its tissue fraction times the fillet support, taking the greater of both signals. Use header[4] in the existing 520 words. Hero moves this value to the first padding word at upload to retain its site address. Earlier readers that required the reserved word to be zero will reject a new active fillet.
- Pass this scalar to lit vertices with seven bits in Forest local_limb bits 24–30 (31 is the hinge), and in the low seven mantissa bits of Hero emitted normal.x only in the active specialization (absolute perturbation <.001 including FTZ protection). Interpolate as a float. No change to sky, chart or shadow radius. Use one source with source specialization on Hero emit and lit variants, keyed on presence of new lobes or stored exits at submit/update, independent of smooth bark. Forest handles mixed materials per vertex. Test zero, endpoints, transitions, shader compilation and actual device data.
- Own the scalar height math in telperion-materials. Use rest-space p=(r cosθ, r sinθ, along). For scales .095 and .036 m, hash each 3D cell to a centre in [.36,.64]³ and a radius in [.13,.35]. B = max(0,1−distance²/radius²)³ has zero edge slope and fits within its cell. Vary height by cell hash and coarse bark noise. Scale the radial plane by .70, warp with two oblique low-frequency noise projections by .035 m, and fade about half the fine cells with a smooth hash threshold. Reflect the cell basis across a plane with normal (1,2,3) to avoid axial rows. Use heights .014 and .0035 m × m × smoothstep(.045,.15,r), fading each octave between .10 and .30 cell per pixel. Blend through existing parent share at the weld.
- First capture, superseded after visual QA below. For share w, envelope 16w²(1−w)², phase 2π(5.5w + .40 noise(p/.13)), groove ((1+cos(phase))/2)³. Height −.067r × groove × envelope × m × smoothstep(.06,.18,r) × (.55+.45 smoothstep(.004,.032,ridge_scale)). Favor downward-facing surfaces by .65+.35 max(0,−normal.y). Use precomputed fwidth(w) to filter between .2 and .5 cycles/pixel. Avoid curvature derivatives for placement. Compute height derivatives uniformly in the bark shader extension bark_storage.wgsl, clamp slopes to .75, perturb the blended normal and attenuate occlusion up to 42% in valleys. Skip hashes for inactive or unresolved samples. No texture reads. Fade the existing socket occlusion with 1−smoothstep(0,.38,maturity) while retaining the contact geometry.
- [inferred] Resolve the global-versus-dormant constraint by requiring tissue for both effects. Untouched olive and oak are negative controls. Exercise the same rule with positive storage on those families.

Host approved the math, control cases, budget and tuning latitude. Guard packed Hero x against subnormals, test both axis normals and floor sparse collar coverage from real local tissue if needed.

### Independent visual QA revision, 17 Dec 2026

The host requested removal of the Madagascar 7 jump (B1), grazing wedges (B2) and repeated complete rings (B3) while preserving the approved burls. Inspect both Madagascar 7 right and oak 3 left, African 13 left and right, Madagascar 13 left, African 1 and 42 left, and Madagascar 1 left. Recheck all 60 pairs, including 16 byte-identical dormant controls. Keep the same timing and live protocol.

- B1. The old phase noise jumped on a projected lattice boundary. Replace it with three nested sinusoidal projections of the same rest-space circle and length. Let the bosses taper to zero by share .32 and return from the parent after .68. This removes stretched boss gradients in the skirt and retains both endpoints. The collar support, share, parent grain and geometry remain unchanged.
- B2. Compute analytic negative phase derivatives of each cubic groove. Multiply by uniform screen derivatives of phase, with a smooth .09–.29 cycles-per-pixel cutoff using the larger phase footprint and 5 × fwidth(w). Keep masking derivatives out of the bump. Scale the derivative by 0.044 × radius and cap valley occlusion at 74%. Cap fold slope at .34 before the shared .75 limit. Fade through grazing view, grazing light and high normal variation. Keep soft occlusion under shadow.
- B3. Modulate frequencies 4.35 and 6.35 by separate wave projections. Vary amplitude around and along the junction with a smooth crossfade between partial arcs. Bias compression toward downward-facing surfaces and flanks, reaching 17% strength at the top. No added parameters, bindings or geometry.
- Exercise continuity across the former lattice on the GPU and azimuth wrap in a stored fillet after wire decoding. Test upper-side attenuation and reject malformed tissue words.

## Tuning and friction

The first paired African crops showed faint valleys and regular dots along the axis. Tilt the sampling lattice, increase depth and frequency, and carry tissue across sparse exits as approved by the host. Use a smooth saturating size law because the generation guard caught the first hard cutoff. Hash the lineage alone so a tiny direction change rotates the same cluster. The shell guard blocked one dynamically named log during setup. Literal scratch paths removed the issue in about a minute. This is local tooling only.

The host approved merging the primary, fading secondary buds by healing, hoisting ring maturity and skipping only outside the first and last supported sites in Forest. Surviving additions keep their order. Hero packs one normal write. WebGPU waits on the selected site program. Existing bark-only consumers keep the base source, with the storage extension included only by lit paths. The header still occupies 520 words, and changing docs/pipeline.md is outside the host file boundary.

The first full gate and browser run exited 143 together. Restart separately from timing and retain the logs. A wildcard also selected a gallery with another feature set. Pin both executables to Cargo's matching package build. These are local measurement issues.

Studio required the Playwright headless shell to reach WebGPU. The first two-thread Forest run under compilation missed startup. Using the hardware shell and separating the live checks from compilation resolved that local delay. The gate caught a derivative declaration after the Forest cut-face function. Move the declaration before the caller and retain the original assertion. An edit to the shader comment during the run also invalidated the old binary’s inventory. Finish source edits before running inventory. Both checks passed on the rebuilt code. Comparing seven inherited RTX failures in independent checkouts took about two minutes. The [summary](../evidence/cambial-burls-and-compression-wrinkles/RESULT.md) records all seven identical measurements. No change to unrelated dormant output or test thresholds is warranted.

On the visual revision, concurrent gate compilation again delayed first sapling to 5.20 s. The following check reached 2.53 s, then npm pretest rebuilt the render glue and Vite reloaded the page before the tour ended. Allow the package and test builds to finish before launching the browser checks. Both are local scheduling issues. Studio later exited 143 before the second orbit completed. Run the unchanged Studio command separately and capture its exit status. The termination cause remains unknown.

## Digest

[inferred] Five percent active frame ceiling and paired storage walks on olive and oak. Extend healed buds and scars into asymmetric burls and shade smaller nodules and folds through the existing fillet. R1–R3 verify shape, shaders and pictures. R4–R5 cover runtime, tests, review and draft CI. Growth and presets stay fixed. Host approved.
