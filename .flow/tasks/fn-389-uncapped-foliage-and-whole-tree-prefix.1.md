# fn-389-uncapped-foliage-and-whole-tree-prefix.1 Core uncapped foliage, stratified prefix order, and coarse wood prefix

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Task 1 completed:
- Removed artificial `MAX_INSTANCES = 32_000` from `foliage_pack.rs` and `grow/mod.rs`; replaced with botanical `SHOOTLET_TARGET_AREA = 0.0075` in `spray.rs`.
- Restored exact S1 supernatural scale invariance in `place_carried_sprays` and `plan_carried`; pre-reserved `instances.leaves` and `owners` fallibly with `try_reserve_exact`.
- Added deterministic 3D Morton + golden-ratio stratified prefix ordering (`pipeline/foliage/prefix.rs`) wired into `drawn.rs` with lockstep `owners`/`unquantised` preservation (`2%` prefix worst octant error 3.7%–6.2% on spruce/oak/beech).
- Added static closed-tube `Curve::coarse_prefix(min_radius, error_m) -> Result<CoarseWood>` (Oak 435k -> 10.3k tris at 3 cm cutoff; Spruce 2.18M -> 28.7k tris).
- Updated `docs/generation-limits-inventory.json`, `scale_tests.rs`, `field_fronds.rs`, and `rachis.rs`.
- Verified `generation_limit_guard`, `--no-default-features --lib` (125/125), `uncapped_tests`, `prefix::tests`, `coarse_tests`, `scale_tests`, `field_fronds`, `rachis`, and `cargo fmt --all --check`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-core --test generation_limit_guard, cargo test --profile ci -p telperion-core --no-default-features --lib, cargo test --profile ci -p telperion-core --lib uncapped_tests, cargo test --profile ci -p telperion-core --lib prefix::, cargo test --profile ci -p telperion-core --lib coarse_tests, cargo test --profile ci -p telperion-core --lib scale_tests, cargo fmt --all --check
- PRs: