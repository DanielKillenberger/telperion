# fn-385-rung-2c-direct-grower-to-field-and-slim.1 Implement direct grower-to-field (R3) from CarriedCrown into field::Grid

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Implemented direct grower-to-field plan (plan::plan_carried) reading Tree::carried directly, skipping legacy bearing_runs and build_element on woody trees, plus fast MixHasher + incremental coordinates in splat.rs and bindings invariants (age=0, spray anatomy, max_instances budget).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 0104e5aae
- Tests: cargo test --profile ci -p telperion-core --lib pipeline::, cargo test --profile ci -p telperion-wasm, cargo test --profile ci -p telperion-core --test generation_limit_guard --test native_entry
- PRs: