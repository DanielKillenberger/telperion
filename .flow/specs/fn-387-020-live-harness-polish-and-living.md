---
id: fn-387-020-live-harness-polish-and-living
title: 0.2.0 live-harness polish and living growth dynamics
---

# 0.2.0 live-harness polish, botanical spruce validation, and living growth dynamics

## Purpose
Resolve live WebGPU harness issues found by the owner after closing `fn-386`:
1. Route `WebGrowth` (`grow in` / `play the year`) through the closed-loop grower.
2. Preserve mid/far-distance bark relief without breaking the four bark GPU contracts.
3. Validate Norway spruce needles, shootlets, whorl/inter-whorl branching, and secondary volume against real *Picea abies* data (`OSU-SPRUCE`, `NCSU-SPRUCE`, forestry literature, `S1`/`S3`/`S4`/`S5`).
4. Replace integer-year flipbook growth and straight-rail branching with incremental `GrowthSession` + within-year botanical unfolding + annual woody creep + 3D crowding-avoidance steering, then re-verify all 8 shipped presets.

## Acceptance Criteria
- **R1 (Landed `89e1656e7`, `3ef8a3eac`, `9b299b16c`, `9def9fd11`, `f2e1a601e`)**: `grow in` works on all presets; mid-distance bark relief holds across distance/resolution contracts; `norway-spruce` passes all 3 `species_measure` gating metrics (`height_m`, `crown_width_m`, `foliage_length_m`) on seeds 1, 7, 42 with zero species branches.
- **R2 (Incremental `GrowthSession` + within-year unfolding)**: `GrowthSession` advances 1 year at a time without re-simulating `1..=y`, and `drawGrowth(at)` smoothly animates autumn colouring, deciduous leaf fall, dormant winter wood, spring budburst/shoot elongation (`birth_year == year`), and leaf expansion while remaining bit-identical at integer ages.
- **R3 (Living annual sag + local 3D crowding avoidance)**: `grow_closed_loop` bakes annual woody creep (`length`/`section` invariant -> exact carbon conservation `< 1e-11`) and steers lateral branches away from crowded foliage density (`LightField::crowding_avoidance`) into open light pockets at negligible runtime overhead.
- **R4 (8-preset re-verification & Codex review)**: Re-verify all 8 shipped presets (carbon conservation, `species_measure` for spruce, `bark_resolution`, `parity.test.ts`, `test:bindings`, `test-dist.mjs`, visual stills, and full `cargo test --profile ci --workspace --no-fail-fast` + Codex review).
