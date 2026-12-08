# fn-391-thousand-tree-unique-mixed-forest.1 Add geometric far/mid LOD levels to composite shoots in spray.rs

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Added geometric far (8-tri crossed tapered envelope, dev=0.0174 m) and mid (288-tri 1-in-4 widened shoot, dev=0.00522 m) LOD levels to composite shoots in `crates/telperion-core/src/pipeline/grow/spray_lod.rs` and `spray.rs` while preserving existing near/fine shoot vertices and bounds. Verified `uncapped_tests` (5/5), `foliage::levels` (2/2), `generation_limit_guard` (2/2), `forest` (4/4), `conformance` (5/5), `compile_size` (2/2), `--no-default-features`, and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-core --lib uncapped_tests, cargo test --profile ci -p telperion-render --test forest, cargo test --profile ci -p telperion-render --test conformance
- PRs: