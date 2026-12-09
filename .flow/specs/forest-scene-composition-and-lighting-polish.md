---
id: forest-scene-composition-and-lighting-polish
title: Forest scene composition, endless horizon, grounded shadows, and natural sky polish
after: generation-time-lod-and-pop-free-streaming
---

## Goal

Elevate the 1,024-tree valley landscape from a technical demo into a cohesive, photorealistic mountain forest scene while preserving the ~75 FPS real-time budget, pop-free LOD streaming, and zero-impostor unique-tree architecture.

## Acceptance Criteria

- **R1 (Endless mountain horizon — zero abrupt world edge):**
  - Replace the flat beige `y < 0` sky fill in `forest_sky.wgsl` with 4 layered atmospheric distant forested mountain ridgelines (azimuth-coherent multi-octave silhouettes, sunlit vs shadowed alpine slopes, subtle evergreen-crest micro-roughness on closer layers, progressive golden-hour aerial perspective) seamlessly meeting the sculpted valley.
  - Curve the far creek strongly behind rising wooded headlands in `landscape/ground.rs` and adjust aerial camera elevation/pitch in `landscape/flight.rs` so no keyframe (`0..26 s`) exposes a bald terrain cliff drop-off or river pouring into empty sky.
- **R2 (Natural ecological forest composition — groves, glades, dense crests):**
  - Replace uniform wide park-pin spacing (`6.4–9.6 m`) in `landscape/stand.rs` with domain-warped grove/glade clustering: interlocking `3.4–5.2 m` spacing inside dense groves contrasted with natural sunlit floodplain glades, coherent spatial stand patches (riparian glades, climax mid-slope groves, continuous dark evergreen upper slopes), multi-age stratification (old-growth anchors, co-dominant canopy, understory regeneration), tightened corridor clearance (`15 m → 8.5 m`), and dense outer-crest coverage eliminating bare hill shoulders.
- **R3 (Grounded shadows, forest-floor AO, and natural ground/undergrowth):**
  - Widen the near shadow cascade (`NEAR_HALF_EXTENT_M = 38 → 54 m`) with altitude-aware look-ahead focus in `forest/csm.rs`, increase cached wide-shadow leaf density (`160k → 340k`) and restore smooth 4-tap PCF on wide ground/wood/foliage shadows so shadows stay solid and crisp across the full valley.
  - Deepen age-weighted canopy/trunk ambient occlusion baked into `TerrainMesh` (`ground.rs` `Shade`) and `forest_terrain.wgsl` so every grove roots into deep shaded mossy humus while glades stay sunlit.
  - Remove repetitive blotchy meadow noise in `forest_terrain.wgsl`, soften grass tuft silhouettes in `undergrowth/mesh.rs`, and replace streaky `7.4:1` cirrus bands in `forest_sky.wgsl` with natural warped golden-hour cumulus/cirrus clouds.
- **R4 (Performance & visual verification):**
  - Inspect keyframes across the full 26-second fly-through (`1, 4, 8, 12, 17, 21, 25 s`) confirming zero abrupt horizon cut-offs, zero bald ridge shoulders, natural interlocking forest groves, crisp grounded shadows, and clean sky/ground.
  - Re-record `demos/telperion-forest-flythrough-1080p60.mp4` keeping real-time GPU frame time `<= 16.6 ms` mean (60+ FPS), rebuild Wasm within artifact budgets, and pass `scripts/gate.py` + Codex review.

## Boundaries

- Does not change `telperion-core` botanical growth or single-tree `Renderer`.
- Does not introduce impostors, archetype cloning, or forbidden anatomy/species words in `telperion-render`.
- Does not change `set_terrain(None)` flat-ground geometry, sky, or water (shared CSM shadow improvements and slender tuft geometry apply uniformly rather than introducing a terrain-gated branch).
