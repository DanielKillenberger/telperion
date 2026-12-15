---
id: scale-conifer-sprays
status: done
---

# Flat-Scale / Awl Conifer Sprays (`scale-spray`)

Add the continuous, dormant-at-zero **`scale-spray`** botanical capability to Telperion's tree space via two wire rows (`466`–`467`, catalogue count `468`) so the single pipeline continuously expresses Cupressaceae / Sequoiadendron / Sequoia / Araucaria imbricate scale/awl foliage and planar flat-fan conifer sprays without any species branches or changes to shipped presets.

## Requirements

- **R1 — `/element/scaleAppress` (`[0, 1]`, default `0.0`, `"share"`, wire `466`):** Continuously morphs a foliage element in `element.rs` / `outline.rs` from a free petiolate/pegged blade or needle (`0.0`, bit-identical to `master`) into a sleek, thin, gently keeled, forward-appressed ovate-lanceolate conifer scale or awl (`0.5` = Giant Sequoia / Araucaria keeled awl; `1.0` = Cypress / Thuja / Cedar tightly appressed overlapping scale with zero exposed bare petiole gap), keeping mesh validity, optical area, bounds, and Path B procedural leaf synthesis (`telperion-materials`) exact and continuous.
- **R2 — `/canopy/sprayFlatten` (`[0, 1]`, default `0.0`, `"share"`, wire `467`):** Continuously flattens shoot foliage orientation and placement across `spray.rs`, `foliage_pack.rs`, `station.rs`, and `leaflet.rs` from full 3D radial/scattered arrangement (`0.0`, bit-identical to `master`) into planar 2D feathery branching, forward-imbricated conifer branchlet sprays (`1.0`) hugging the lateral shoot plane (plagiotropic flat fans on lateral Cedar/Redwood boughs; tight ascending braided plumes on upright Italian Cypress shoots) while accounting for imbricate longitudinal overlap so crowns stay lush and never thin out.
- **R3 — Capability, Blend, Catalogue & Studio Continuity:** Declare `"scale-spray"` in `capability::EXPRESSED`, preserve linear/permutation-invariant `blend::families` and `blend::centroid` walks, keep all 12 shipped `.values` presets untouched and bit-identical at `0.0`, hydrate legacy Studio library entries (`apps/studio/trees.ts`), and refresh catalogue digests and generated parameter/preset references.
- **R4 — Verification & RTX 3080 Visual Proof:** Prove dormancy, element geometry, shoot-plane collapse, optical-area / density conservation, and zero-pop fixed-seed continuous walks (`0.0 -> 1.0`) in `scale_spray_tests.rs`, and render full-resolution `1024×1024` RTX 3080 WebGPU Studio stills for synthetic Western Red Cedar / Coast Redwood (`scaleAppress = 0.85, sprayFlatten = 0.95`), synthetic Italian Cypress (`scaleAppress = 1.0, sprayFlatten = 0.75`), `0.0` baselines at the same seed, multi-angle macro spray close-ups, and a 6-step morph strip (`0.00 -> 1.00`).

## Scope

- `crates/telperion-core/src/pipeline/foliage/{element.rs, outline.rs, canopy/params.rs, station.rs, leaflet.rs, prepared.rs, rosette.rs, scale_spray_tests.rs}` and `crates/telperion-core/src/pipeline/foliage.rs`
- `crates/telperion-core/src/pipeline/grow/{spray.rs, foliage_pack.rs}` and `crates/telperion-core/src/pipeline/{stage.rs, drawn.rs}`
- `crates/telperion-core/src/{capability.rs, catalogue/tests.rs, suite/sweep.rs, suite/geometry_benchmark.rs}` and `crates/telperion-core/tests/catalogue_identity.rs`
- `apps/studio/trees.ts`, `tests/public-library.test.ts`
- Regenerated `docs/parameters.md`, `src/browser/parameters.generated.ts`, `src/browser/presets.generated.ts`
- `.flow/specs/scale-conifer-sprays.md`, `.flow/evidence/scale-conifer-sprays/`

Out of scope: editing any shipped `.values` preset or pin file, adding species branches, or modifying renderer/FFI/UE5 shaders (`telperion-materials` already reads exact 3D element geometry span/hash and keeps `carrier == 0` full-mesh alpha for entire-margined scales).

## Decision Context

Built on `feat/scale-conifer-sprays` from `23fc7cd783cc9cd56eb8dbb2864d362687373f13`.

- **Wire and check ranks:** Appended `/element/scaleAppress` at wire `466` (`Site::Leaf` rank `12`) and `/canopy/sprayFlatten` at wire `467` (`Site::Canopy` rank `16`), bringing the catalogue to `468` contiguous wire rows (`0..468`).
- **Zero `Element` struct or shader churn:** Passing `input.element.scale_appress` and `input.canopy.spray_flatten` directly from `stage::leaf_element` into `grow::build_composite_spray` and from `drawn::leaves` into `grow::place_carried_sprays` avoids adding fields to `Element` or touching `telperion-render` wire serialization and `telperion-materials`/`TelperionMaterialMath.ush`.
- **Zero bare petiole gap without degenerate connector triangles:** At `scaleAppress -> 1.0`, the scale base vertex slides continuously from `y = connector_length` down to `y = 0.0`, the outline forms a sleek decurrent ovate-lanceolate scale (`widest_at = 0.34`, width widening smoothly toward `0.30 * length` for narrow needles, thin convex clasping lens section), and the internal connector core shortens to `0.45 * connector_length` and narrows by `45%`, staying strictly non-degenerate (`Element::validate` + `retain_petiole` + `attachment_tests` invariants preserved) and completely sheathed inside the clasping scale base.
- **Continuous 2D `(scaleAppress, sprayFlatten)` feathery braided spray space:** In `build_conifer_frond`, `scaleAppress` alone pulls 3D radial needles into tightly appressed Sequoia/Araucaria awls and braided scale cords around a continuous tapered green shoot-core sheath; `sprayFlatten` alone collapses needles into a flat 2-ranked Coast Redwood/Yew comb; and their product `pinna_mix = sprayFlatten * scaleAppress` smoothly unfolds an 11-segment hierarchical 2D feathery frond (1 central rachis + 6 alternating primary lateral pinnae + 4 forked secondary sub-pinnae) clothed in 4-ranked decussate braided scales (`8°–15°` forward appression, proportional largest-remainder scale allocation sorted stably by full-fan Y height, segment reach bounded by `(span - 1) * base_len * 0.34` for `>= 50%` axial overlap, and continuous green shoot-core sheaths along active segments tapering cleanly into the terminal clasping scale base at `u = 1.0`). Grouping ratio is derived from the zero-appression element so fixed-seed `scaleAppress` walks never jump grouping/needle counts, and `place_carried_sprays` discounts both longitudinal imbricate overlap and planar spray projection (`(1 - 0.60 * scale_appress) * (1 - 0.26 * spray_flatten)`) while tightening conifer span packing (`step_mult`, `min_sl_mult`, `min_fit`) and applying a bounded `±0.32 rad` shingle bank around each shoot axis so imbricate flat-fan crowns maintain lush green coverage into the upper crown instead of thinning.
- **Path B margin & dormancy parity:** `element.rs` and `outline.rs` attenuate carrier/lobe/palmate/serration margin cuts by `(1 - scale_appress)` so shaped blades (e.g. Japanese Maple) morph smoothly into entire-margined conifer scales without Path B alpha clipping; `stage.rs` keeps `scaleAppress` dormant on cards; `rosette.rs` keeps `sprayFlatten` dormant on rosette crowns.
- **Direct station fallback parity:** `station::place_run`, `station::axis`, and `leaflet::drawn` apply matching lateral-shoot-plane collapse, forward imbrication (~31°), planar face alignment, and scatter damping (preserving RNG draw counts and exact optical area); `prepared::supports_stations` falls back to CPU when `spray_flatten > 0.0`.
- **Evidence:** See [RESULT.md](../evidence/scale-conifer-sprays/RESULT.md) for test results, geometry measurements, and RTX 3080 proof stills.

## Digest

| | Criterion | Proof |
|---|---|---|
| R1 | `/element/scaleAppress` `[0, 1]` wire 466, broad-based keeled scale, zero petiole gap, dormant at 0 | `scale_spray_tests::scale_appress_morphs_element_into_broad_based_keeled_scale_with_zero_gap` + `morph-strip.jpg` |
| R2 | `/canopy/sprayFlatten` `[0, 1]` wire 467, planar overlapping imbricate sprays, conserved optical area | `scale_spray_tests::spray_flatten_collapses_station_axes_into_lateral_shoot_plane_and_conserves_area` + `conifer_shootlet_flattens_into_planar_imbricate_spray_with_valid_lods` |
| R3 | `"scale-spray"` in `EXPRESSED`, 12 presets bit-identical, linear blend/centroid, Studio hydration | `scale_spray_tests` + `capability` + `catalogue::tests` + `catalogue_identity` + `public-library.test.ts` |
| R4 | Fixed-seed continuous walk (`0.0 -> 1.0`) + RTX 3080 Cedar, Cypress, baseline, macro & morph renders | `scale_spray_tests::fixed_seed_continuous_walk_zero_to_one_has_zero_pops` + `RESULT.md` stills |
