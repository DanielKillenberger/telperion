# fn-390-unique-mixed-forest-renderer-rung-b-8.1 StaticWood draw path, TreePlacement rigid transforms, and TierPolicy

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Task 1 completed (built by Gemini 4 Neon High):
- Added `StaticWood` (`crates/telperion-render/src/curve/static_wood.rs`, 40-byte interleaved vertex packing from `CoarseWood` + `run_to_limb`) and `CurveDraw::draw_static` / `draw_static_shadow` in `curve/draw.rs`.
- Added `TreePlacement` (`crates/telperion-render/src/forest/placement.rs`) with exact rigid Y-rotation + translation transforms (`world_point`, `local_point`, `local_direction`, `model_matrix`, `world_bounds`, `local_camera`, `local_light`, `local_scene_row` verified against `wind.rs` / `frame.rs` azimuth convention).
- Added `ForestTier` & `TierPolicy` (`crates/telperion-render/src/forest/tier.rs`) with frustum culling and screen-height `Hero / Mid / Far / Culled` classification + prefix mapping.
- Re-exported `TreePlacement`, `ForestTier`, `TierPolicy` from `forest.rs` and `lib.rs`.
- Verified `forest` (8/8), `static_wood` (1/1), `compile_size` (2/2), `conformance` (5/5), and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib forest, cargo test --profile ci -p telperion-render --lib static_wood, cargo test --profile ci -p telperion-render --lib compile_size, cargo test --profile ci -p telperion-render --test conformance, cargo fmt --all --check
- PRs: