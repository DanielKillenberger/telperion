# fn-389-uncapped-foliage-and-whole-tree-prefix.2 Renderer area-preserving foliage prefix LOD and shadow prefix

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Task 2 completed (built by Gemini 4 Neon High):
- Added `Renderer::set_foliage_prefix`, `foliage_prefix_share`, and `foliage_active_instances` in `crates/telperion-render/src/lib.rs`.
- Wired automatic lossless distance prefix and explicit prefix share into `Select::dispatch`, dispatching only `active_instances.div_ceil(256)` workgroups, passing `instances = active_instances` and `box_extent.w = realized_share` (zero struct growth), leaving organs unsliced, and folding skipped instances into the unseen bucket in `Select::counted()`.
- Updated `select.wgsl` and `foliage.wgsl` with `kept = min(prefix_keep, leaf_kept(...))` (zero double-thinning, zero anatomy words) and `leaf_box_extent.w` in `scene.rs`/`scene/frame.rs` (forced to `1.0` on `View::Leaf` and organs).
- Wired shadow prefix slicing and area-preserving caster scaling (`sqrt(stride / prefix_share)`) under explicit prefix while keeping automatic distance prefix camera-independent for shadow cache stability.
- Added GPU integration test `crates/telperion-render/tests/prefix_lod.rs`; passed `compile_size`, `conformance`, `thinning`, `submit`, `sun_cache`, `shadow`, `prefix_lod`, `--lib` (103/103), and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib compile_size, cargo test --profile ci -p telperion-render --test conformance, cargo test --profile ci -p telperion-render --test thinning, cargo test --profile ci -p telperion-render --test submit, cargo test --profile ci -p telperion-render --test sun_cache, cargo test --profile ci -p telperion-render --test shadow, cargo test --profile ci -p telperion-render --test prefix_lod, cargo test --profile ci -p telperion-render --lib, cargo fmt --all --check
- PRs: