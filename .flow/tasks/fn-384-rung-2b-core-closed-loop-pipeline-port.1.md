# fn-384-rung-2b-core-closed-loop-pipeline-port.1 Add GrowthTraits catalogue rows and port closed-loop grower engine to core

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Declared 64 continuous `/traits/wood/*` and `/traits/form/*` catalogue rows on `Family` (`wire 369..=432`, `Blend::Linear`, validated in `Family::validate` and `params::parse`) and ported the Wasm-safe closed-loop carbon/hydraulic/mechanical grower engine and cell-centered 0.5 m 9-ray light lattice into `crates/telperion-core/src/pipeline/grow/`. All files under 400 lines; 2 grow + 12 catalogue tests green.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: b1f6481b8976e5b57057853db3726746a4464b16
- Tests: cargo test --profile ci -p telperion-core --lib pipeline::grow, cargo test --profile ci -p telperion-core --lib catalogue::
- PRs: