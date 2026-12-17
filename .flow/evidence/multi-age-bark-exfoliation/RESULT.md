# Multi-age bark exfoliation — audit, 17 Dec 2026

Reference revision `eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d` in a separate worktree and target directory. All build and graphics work uses `telperion-heavy 8 --threads 2` on the same RTX 3080.

The supplied `species-500-gap-audit/RESULT.md` (worktree `30750065-1fb0-4003-a2b5-670de07a11e8`, rank 2, estimated 28/500) reports these outcomes. The companion overrides below preserve the two original probes for replay. Both start with Silver Birch, seed 1. These are diagnostic materials, not calibrated species.

- **7**, age 30, orange at full peel. **7a** with half peel plus tint adjustments gave green/orange islands on the same 7,972 runs, lacking four ages in coherent ribbons.
- **26**, age 31, and **26a** with reduced peel and broader scales gave shallow cream/tan patches. The audit separates free sheet geometry from the requested surface relief.

```
7  /material peelCurl=1 plateEdgeLift=1 plateIdentity=1 plateElongation=16 ridgeScale=0.036 barkRed=0.12 barkGreen=0.44 barkBlue=0.06 peelRed=0.56 peelGreen=0.12 peelBlue=0.035 crestStrength=1 crestBlue=0.27 fissureStrength=1 fissureRed=0.33 matureRadius=0
26 /material peelCurl=1 plateEdgeLift=1 plateIdentity=1 plateElongation=1 ridgeScale=0.036 barkRed=0.64 barkGreen=0.55 barkBlue=0.41 peelRed=0.36 peelGreen=0.24 peelBlue=0.14 plateDome=1
```

## Source checks

- `telperion-render/src/shaders/plates.wgsl` uses a warped circular lattice. Its axial run is cell size × (1 + elongation), circumferential span is cell size × (1 + 3 × curl). `bark_plate_identity` returns identity, coverage and lip. `smooth.wgsl::smooth_colour` has one inner colour. `wood.wgsl` applies this before weathering and computes a separate groove.
- `shaders.rs::forest_wood` includes shared `bark.wgsl` but omits plates and smooth. Forest uses `bark_pigment` and a per-material storage table. Both paths already carry local surface, radius, footprint and bark maturation. Height/radius maturation alone gives no local exposure history.
- `telperion-materials/src/inputs.rs` packs twelve bark bake floats. The CPU and WGSL bakes already supply periodic paper relief. Neither packs a pigment sequence. `src/hlsl.rs` generates the Unreal header from MATERIAL_MATH. The Unreal default bark graph reads along, circle and radius and has peel curl in BarkSkinParams. New pigment inputs need an additive route past the existing FFI layout.
- `telperion-core/src/catalogue/{mount,tests}.rs` and `material/params.rs` show highest wire 405, material validation index 114. `params.rs::wire` emits every row. Generated metadata includes internal Ordinary plus eleven selectable presets. Silver Birch and Yoshino Cherry have nonzero peelCurl (0.30 and 0.12). Existing controls cannot be the sole activation test.

## Implementation checkpoint, 17 Dec 2026

Host approved the seven rows at wires 406–412 and material checks 115–121. The catalogue round-trip and named refusal test passed. Comparing both generated catalogues after removing just the seven additive zero values from the candidate yields exact equality for all eleven selectable families and internal Ordinary. The four text digests in catalogue_identity.rs include the additional fields and their refusal checks. The regenerated pins passed all eight catalogue identity checks.

Base captured in the isolated worktree at `eaac34859` with the ci profile, seed 1, Bare, fixed 1024², eye (0.64,0.91,-0.64) aimed at (0,0.82,0), FOV 36°. The base produced 11 preset PNG/RGBA pairs, atlas keys, seven draw calls per scene and 11 generation_digest records. Additional trial materials on Silver Birch age 31 use seeds 1 and 7, plus original audit probes 7 and 26. The [queue log](FRICTION.md) records build admission delays.


## Verification history

The first implementation preserved all eleven RGBA buffers. Its five paired ABBA medians were +0.056164% in Hero and −1.890034% in Forest, missing the Hero target. Appending the new uniforms after the twig slots preserved their offsets and yielded −0.028233% and −1.752880% respectively on the next build. The individual Hero blocks ranged from −1.177130% to +6.838317%, so this is a check against the agreed threshold, not a claim of a speedup.

The built-in browser could not obtain an adapter. Headless Chromium with Vulkan on NVIDIA passed the Studio harness for all eleven families, age edits, views and the two camera orbits. Landscape drew all 256 trees, eight Hero uploads in motion and 16.8 ms motion p95. This first run missed both growth thresholds (8.59 s to first sapling and 83.3 ms growth p95). The follow-up defers compilation of the new pipelines until the first active draw and keeps the new wood functions out of unrelated shaders.

The initial graph 4.3 UE5.9 offscreen Vulkan QA passed at 72.7 fps on Oregon white oak, age 40 seed 42. A diagnostic glslang HLSL compute probe produced zeros on Vulkan (2,078 of 4,096 components differed by over 0.00001). The active zone now uses integer lattice keys and exactly representable binary fractions. The glslang diagnostic still differed on 2,032 components. See UE5 DXC results below. The legacy field retains its original arithmetic. Edge widths are converted back to metres along the site normal so stretching a patch does not stretch the lip.

## Camera and controls

The context views use (2.8, 3.1, −2.8) toward (0, 2.7, 0), FOV 52°, sun azimuth 42° and elevation 18°. The close and context pairs use identical material rows on the same tree except for the seven new values. The named material studies sit on Silver Birch geometry. They do not add presets or claim a complete species fit. The age map is anchored in the rest coordinates, so corresponding points on identically sized stems can share markings.

| Study | Cell size (m) | Elongation | Fresh / early / late / mature |
| --- | ---: | ---: | --- |
| Rainbow Eucalyptus | .0115 | 16 | (.061,.32,.077) / (.61,.19,.072) / (.131,.057,.091) / 635748 |
| Broad-leaved Paperbark | .029 | .2 | f6e5bc / d4af81 / ab714a / 87644c |
| London Plane | .054 | 3 | ddd3ae / bfb28c / 87865e / 635c49 |
| River Birch | .024 | 0 | f7dab8 / e29f7a / ad6148 / 63483c |

Triples are linear. For hex entries convert each byte by `(byte / 255)^2.2`. Set curl, edge lift and active exfoliation to 1, ridge scale .023 m, lenticel strength .08, lenticel tint −.25, depth strength .08, grain strength .34, mature radius, plate identity, plate dome and lichen strength 0.

## Matched results

[RTX close-ups](peel.jpg) use the table order. Rows show base seed 1, candidate seed 1 and candidate seed 7. The broad olive patches, vertical succession and horizontal cream and salmon bands remain distinct at [branch scale](context.jpg). That sheet shows base and candidate under low sun and then the base and candidate Silver Birch and European Beech pairs. All eight trial zero-strength close-ups and both original audit probes match their base RGBA bytes. Relief affects normals and contact shadow only.

On seed 1, 11/11 authored .values files, 11/11 generation records, atlas keys, draw counts and 1024² raw RGBA buffers have equal SHA-256 on both builds. The sorted JSON of these digests hashes to `c72564213cd66b1729ec4345e7f716ec1063c31eec84533a12930c0eae652b5c`. For a direct check, stream each Debug representation in generation_digest into sha256sum (skeleton consumer rows, element, plan, wood, leaves, field, structure, field-only outputs and mesh). Both 11-line manifests matched byte for byte, SHA-256 `2d3e2864a003f71ebeb0733688930611ff8f43a5eed3e97331e48f129e7ff1d8`.

### GPU timestamps

The first lazy-pipeline run measured +0.198751% Hero and −13.508573% Forest with substantial interference (one Forest block at −36.23%). The final specialization removes tagged field calls and data reads before module creation. Dormant Forest also omits the network. A shader source test checks this. The active-only roughness floor was subsequently corrected to honour values below 0.18. Both affected lines are excluded from the timed dormant sources.

RTX 3080, Vulkan ci profile, 1920×1080. The GPU lock was held and nvidia-smi reported 0% twice five seconds apart before timing. Each of five blocks used A B B A, warming up and measuring 120 frames per leg. Compute 100 × (sum of B leg p50s / sum of A leg p50s − 1) and take the median of five percentages. All blocks retained.

| Scene | Block changes (%) | Median (%) |
| --- | --- | ---: |
| Dormant Hero | 0.000, −0.112, +0.480, −4.345, +0.337 | 0 exactly |
| Dormant Forest | −2.104, −1.643, −2.590, −2.138, −1.777 | −2.104050 |
| Active Hero | +19.337, +20.412, +19.182, +17.616, +21.668 | +19.336706 |
| Active Forest | +3.159, +2.864, +2.958, +3.060, +2.654 | +2.957882 |

Dormant compares base and candidate. Active compares candidate off and on, with alternate trees active in Forest. Hero uses the Silver Birch close-up. Forest uses the eight-tree forest_grove establishing camera, streamed trees and default tier policy. Forest drew 13 calls and 40,988 instances, with five Mid and three Far. The numbers cover these scenes only. Activation may incur a one-time pipeline compile.

### Consumer checks

UE5.9 DXC compiled a Vulkan compute probe against the emitted TelperionMaterialMath.ush. spirv-val passed. At 512 axial positions 0.021 m apart (radius 0.23 m, footprint 0.1 mm), WGSL and DXC agreed across 4,096 pigment, freshness, slope, shadow and weight components to a maximum absolute difference of 5.96 × 10⁻⁸ and p95 zero. The generated-header drift test passed. The legacy FFI layout is unchanged.

The live Studio check moved Exfoliation 0 → 1 → 0 on Silver Birch at age 40, wind 0.22, with camera motion and no page or console errors. Shader validation, both guards, two GPU field checks, dormant shader test, eight-tree streaming edit and removal test, catalogue and FFI checks passed. Studio and render material suites passed 43 tests.

[Live Unreal comparison](unreal.jpg) shows the cooked default and a dynamic peeling material on the same oak under the rotated sun. The right-hand trunk shows orange and violet ribbons with green exposures. The commandlet finished all captures and metrics. Its wrapper exited 143 during pixel verification, so the same offline check-ue-visual-qa.py ran against the saved files and reported OVERALL PASS. Standard age-40 Vulkan performance was 99.74 fps over 120 frames. The separate active close-up is visual proof only.

## Round 1 checks, 17 Dec 2026

On aeec13699 the fresh Vite server and single WebAssembly binding import resolved the browser probe. Headless Vulkan Landscape passed with 3.015 s to the first sapling, 256 mature trees, 49.9 ms growth p95, 33.4 ms moving p95, 12 uploads in motion and zero errors. The separate eight-tree addTreeStreaming probe rendered mixed bark in wind, retreated and cleared the forest, then approached the dormant replacements. Each view took nine draws.

The full local gate on that revision passed packaging but failed 9 of 1,298 Rust tests and 2 of 663 Node tests. The no-default-features run also caught the catalogue count. The new catalogue length (410), seven held material paths and two RGB triples (24 total) are now explicitly checked. The focused rerun passed 14 catalogue tests, the preset walk and all 19 Studio colour-picker tests.

Seven remaining renderer failures match the independently measured eaac34859 base in the aerial-roots audit (commit ccfe91863, .flow/evidence/adventitious-aerial-roots/RESULT.md, Full gate). Grazing oak mean 2.965222 and p95 12.75, fallen log 0 left and 350 right, close foliage demand 62,438, Mid draws 15, lower lobe 0.82, prefix 0.06320 vs 0.04407 and thinned coverage 0.0512 vs 0.0395. The [earlier local gate](../trunk-contact-bands-and-collar-polish/RESULT.md#local-gate) records the same failures. No thresholds were changed. The full local gate remains red.

Both added regression checks failed before the fixes. The shadow material stride was 368 bytes against 432, and a rejected Hero replacement left the dormant forest on the active path. The corrected checks compare shadow field offsets and force real GPU storage refusal in both material directions, followed by successful replacement. All 15 focused renderer tests, both guards, all 12 material tests and all eight FFI tests passed. No Unreal assets, emitted HLSL or canonical exfoliation shader changed. A new input test covers all four activation fields at underflow and subnormal magnitudes.

The refreshed Hero comparisons above now fade the same legacy lip in colour and normal relief. All 11 dormant preset frames and eight zero-strength trials remain exact. The [multi-material Forest comparison](forest.jpg) shows base, dormant and four active trees out of eight from left to right. Both 1024² RGBA buffers match the base exactly at zero. The grove hashes to `567ac6ffdd7d58f5fe14dfd6f7c69d35290a13c42c17029f9bc52797d1b38aef` and the close-up to `e3c8465c219b607fc89649628dfce6f3bb65c9959d0aa0ba81ef80474f523d97`. All three versions draw 12 calls in the grove and 13 on the close-up. The views use the same eight streamed forest_grove trees at rest. The close-up looks from (10.76, 1.04, 5.24) to (10, 0.9, 6), FOV 38°.

The corrected Forest shadow layout supersedes the earlier Forest timing for acceptance. With the same 1080p ABBA protocol and two 0% GPU readings before the run, the five dormant Forest changes were −3.278462%, −0.474471%, −0.014272%, +0.092804% and −0.014292%. Median −0.01429184%, 13 calls, 40,988 instances. Hero still uses the same dormant arithmetic. Its prior 0% result and both active cost estimates predate Round 1 fixes.
