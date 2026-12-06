# fn-383-rung-2a-renderer-shading-shadow.2 Task 2: Upgrade shadow map resolution/PCF, non-bloated casters, and foliage shading in telperion-render

## Description
Raise shadow map RESOLUTION to 2048, set default casterStride=1.0 and shadowFilterTexels=2.0, stabilize sub-pixel needle/leaflet grazing lighting in foliage.wgsl, and keep telperion-render + bench tests green.

## Acceptance
R2 passes: cargo test --profile ci -p telperion-render and bench stills tests pass with zero warnings.

## Done summary
Raised shadow map `RESOLUTION` to `2_048`, defaulted `casterStride` to `1.0` and `shadowFilterTexels` to `2.0` (5x5 hardware PCF), added sub-pixel needle/leaflet highlight broadening and grazing sky-sheen damping in `foliage.wgsl`, and updated `tests/shadow.rs` to match the new 1x caster default. Verified 99/99 render unit tests, 5/5 shadow + 2/2 sun_cache integration tests, and 25/25 bench tests green.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 28f290d53061a6199290c110b086f3293dde3ffc
- Tests: cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test shadow --test sun_cache, cargo test --manifest-path bench/Cargo.toml --release --features stills
- PRs: