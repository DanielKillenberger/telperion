---
id: multi-age-bark-exfoliation
title: Multi-age bark exfoliation
after: [core-unified-path-b-materials, height-bark-maturation-and-shoot-radius]
---

## Goal

Show neighbouring generations of exposed tissue on a single bole. A shed patch reveals fresh pigment, then changes colour and roughens as it ages. Its retained edge lifts and shadows the younger face. See the [probe audit and proof record](../evidence/multi-age-bark-exfoliation/RESULT.md). Proposed for host approval before implementation.

## Acceptance Criteria

- **R1** One deterministic mathematical field in `telperion-materials` produces axial ribbons, broad patches and transverse strips by continuous parameter changes. Exposure age controls at least four distinguishable pigment stages, micro-roughness and asymmetric edge relief. No species tests, image files or added draws.
- **R2** Hero and streamed Forest consume the same field as UE5. Verify identical parameter order and units, generated HLSL freshness, swatches at matched coordinates, and live UE5 bark under raking light. [inferred] Preserve existing C ABI layouts and the current CPU/GPU atlas inputs. Reject invalid rows by name. Test defaults, walks, repeatability, wrap, forks, fine twigs, far filtering and mixed active/dormant instances.
- **R3** Zero strength preserves all 11 shipped presets byte for byte. Compare SHA-256 against the specified base for deterministic tree outputs and raw rendered pixels under identical settings. Check unchanged authored values, atlas keys and draw counts. Report generated catalogue metadata separately. Dormant GPU time change must be ≤0% in both Hero and Forest.
- **R4** Record RTX 3080 base and candidate views, CPU/GPU checks and live Studio and Forest proof below. Require Main Claude Fable 5.2 SHIP and 14/14 CI checks for delivery. Leave the PR draft and unmerged.

## Boundaries

Only the material changes. Keep the botanical growth cycle, specimen variation across seeds, topology, artist presets and bark bake intact. No free sheets, backside geometry, silhouette change, stored per-year shed history or new species presets. The field estimates relative exposure age in a snapshot. It makes no claim to simulate actual elapsed years.

## Decision Context

The operator selected Main Codex for this builder. The host owns design approval and rank allocation. Both predecessor specs are finished on origin/master. The [audit](../evidence/multi-age-bark-exfoliation/RESULT.md) explains why the existing plate network is sufficient for directions and why the single peel pigment is insufficient for succession.

### Proposed rows [inferred]

Seven linear Draw rows under `/material`, each in [0,1], default zero. Append only after the host assigns wire and material check indices. Generate documentation, TypeScript metadata and controls from the catalogue. Old inputs resolve to dormant defaults.

| Rows | Meaning |
| --- | --- |
| `exfoliation` | Propensity for successive shedding to expose tissue of different ages |
| `peelEarlyRed`, `peelEarlyGreen`, `peelEarlyBlue` | Early oxidation, linear reflectance |
| `peelLateRed`, `peelLateGreen`, `peelLateBlue` | Later weathered tissue, linear reflectance |

Use existing peel RGB for fresh tissue and locally matured bark for old tissue. Two independent intermediate pigments allow orange and purple on one bole. No extra direction, count, coverage, size or lift rows. All new terms sleep at zero exfoliation, curl, plate cell scale or ridge scale, and on wood too thin for plates.

### Proposed field [inferred]

1. Use the rest-frame point `(radius × circle.xy, along)` in metres. Share the pure plate-site calculation with Hero. Warp with filtered bark noise, scaling the circumferential and axial dimensions by `plateCellScale × girth` times `1 + 3 × peelCurl` and `1 + plateElongation` respectively. For full curl, elongations 0, 3 and 16 give transverse, broad and axial zones. Use distances in scaled space for site selection and convert edge width back to metres. Keep the existing dormant arithmetic intact.
2. Assign each site an independent deterministic exposure time from its spatial key. For each of the nearest two sites use `a = clamp(siteAge + 0.12 × localSignedDrift, 0, 1)`, with smooth filtered drift along the zone. Evaluate each side separately. Blend its response across the torn boundary with a footprint-broadened smoothstep. This avoids painting every intermediate hue along a crack. Fade unresolved zones to their area-mean response and the lip to zero.
3. Interpolate linear RGB with smoothstep between knots at 0, ⅓, ⅔ and 1. Reduce roughness and fibre contrast on fresh tissue, restoring the local finish as age approaches 1. Use age difference to weight a narrow positive ridge on the older side and adjacent cavity on the younger side, scaled by `plateEdgeLift`. Return bounded normal slope and occlusion from that same edge profile. Verify lighting reverses across the lip and equal ages leave no artificial outline.
4. Blend the legacy peel response toward this response by exfoliation × smooth girth/scale gate, using curl as continuous exposed-area share. Replace the corresponding old peel contribution as the new one rises. Preserve pores, lichen, collar blending and weathering. Use precomputed footprints outside divergent control flow. Test continuity at onset and across anisotropy, scale and pigment walks.

### Consumers and cost [inferred]

Keep pure derivative-free math in canonical WGSL, translated by naga into `TelperionMaterialMath.ush`. Feed Hero uniforms, Forest material records and an additive FFI material accessor from the same packed inputs. Bind them in the UE5 default bark graph and verify its cooked version. Compare field outputs before engine-specific lighting. A header generation test alone cannot prove parity.

Specialize the all-dormant wood shaders at pipeline selection so their hot code and data fetches stay unchanged. Select the active Forest variant when an active tree streams in, guard each material before any field work, and restore the dormant variant when the last leaves. Keep draw batching intact. Verify cold, mixed and removal paths. Use UE material specialization for dormant bark. Shader inspection and timings are both required. No performance result has been measured yet.

### Proof protocol [inferred]

Freeze seed, age, camera, light, exposure, resolution and backend before comparison. Replay probes 7 and 26 and compare each proposed material with its own zero-strength version as well as base. Retain matched trunk close-ups and context views, including raking light and a second seed. Inspect every verdict sheet.

| Target | Look for |
| --- | --- |
| Rainbow Eucalyptus | Coherent green, orange, purple and grey-brown ribbons |
| Broad-leaved Paperbark | Torn cream to tan strips, raised lips and shallow adjacent shadow |
| London Plane | Broad interlocking pale, olive and mature patches |
| River Birch | Transverse cream, salmon and cinnamon peeling bands |
| Silver Birch and European Beech | Unchanged papery and smooth controls |

Run GPU timestamp ABBA blocks (A base, B candidate) on the same RTX after warmup, with identical frame counts and isolated workloads. Predeclare five blocks of 120 measured frames per leg, compare median paired percentage change per scene, report dispersion and active cost separately. Use an eight-tree forest. Do not round positive changes down or claim an inconclusive run passed. Verify live WebGPU Studio and Forest with async `add_tree_streaming`, edits, wind, approach and retreat. Missing adapter is inconclusive. Use `telperion-heavy 8 --threads 2 --` for all Rust and GPU work. Retain summaries and verdict JPEGs beside the audit and raw output under ignored `raw/`.

## Open Questions

- **Host** — Approve seven rows, the snapshot model and proof protocol, and assign seven wire and material check indices in coordination with parallel builders?
- **Host** — Confirm byte identity covers unchanged authored presets, generated tree outputs and rendered pixels while generated metadata gains the seven default rows, as in the height-maturation precedent?

## Digest

**[inferred]** Seven rows, existing plate proportions, two intermediate pigments, no stored history. The same exposure field shades Hero, Forest and Unreal.

| In scope | Gate |
| --- | --- |
| Pigment, roughness and lifted edges | Four active looks and two visual controls |
| Dormant path | 11/11 exact outputs and ≤0% GPU change |
| Surface shading only | No detached sheets, new draws or textures |

Host approval, index assignment and byte-comparison scope remain open.
