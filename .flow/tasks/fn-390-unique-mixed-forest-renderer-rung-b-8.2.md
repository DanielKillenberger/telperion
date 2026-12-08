# fn-390-unique-mixed-forest-renderer-rung-b-8.2 ForestRenderer shared-pass multi-tree rendering, spatial wind, and tests/forest.rs

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Task 2 completed (built by Gemini 4 Neon High):
- Implemented `ForestRenderer` (`forest/renderer.rs`, `forest/passes.rs`, `forest/tree.rs`, `forest.rs`) with shared GPU pipelines compiled once, per-tree uniform/light bind groups, shared 2048x2048 cached shadow map (including off-camera casters), single shared surfacing/selection/shadow/vegetation passes, spatial upwind-to-downwind wind gust lag, `draw_timed`, and headless `render`.
- Zero `.wgsl` changes; all forest modules under 385 lines.
- Added GPU integration suite `crates/telperion-render/tests/forest.rs` (4/4 passed) and verified `--lib` (115/115), `conformance` (5/5), `prefix_lod` (5/5), `shadow` (5/5), `sun_cache` (2/2), and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --test forest, cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test conformance, cargo test --profile ci -p telperion-render --test prefix_lod, cargo test --profile ci -p telperion-render --test shadow, cargo test --profile ci -p telperion-render --test sun_cache, cargo fmt --all --check
- PRs: