# fn-385-rung-2c-direct-grower-to-field-and-slim.3 Optimize Wasm hot paths to <= 124 ms age-40 and <= 250 KB Brotli

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Eliminated software hypot/cbrt/sqrt on pipe-bound segments in mechanics.rs, added 6-extremum seeded foliage bounds + bounds_validated in foliage.rs/drawn.rs, added per-cell primary slot to field Tally and wood early-out + flat loops in splat.rs, and inline fast_exp_neg + scratch reuse in light.rs. All 6 age-40 presets now build in 8.1-75.7 ms in Wasm (budget <= 124 ms) with 245,979 B Brotli-11 (budget <= 256,000 B).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: ffc0b18ab
- Tests: Node V8 Wasm age-40 foliage/field32 benchmark (8.1-75.7 ms <= 124 ms), cargo test --profile ci -p telperion-core --test generation_limit_guard, cargo test --profile ci -p telperion-core --lib grow::tests, cargo test --profile ci -p telperion-core --lib suite::field, cargo test --profile ci -p telperion-core --lib bounds_tests
- PRs: