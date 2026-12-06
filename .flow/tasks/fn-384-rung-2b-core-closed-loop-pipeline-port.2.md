# fn-384-rung-2b-core-closed-loop-pipeline-port.2 Port meso-twig/spray realizer and populate /growth rows across all 8 presets

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Ported the composite spray builder (`spray.rs`), optical-area foliage packer (`foliage_pack.rs`), light-guided meso-twig realizer (`twigs.rs`), and `Tree` converter (`convert.rs`) into `crates/telperion-core/src/pipeline/grow/`, added `Tree::carried`, and populated `/traits/wood/*` and `/traits/form/*` across all shipped presets. Verified compile-time catalogue validation across all 8 presets and 14/14 grow + catalogue tests green.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: b19c478c8bb0b4d0cf2dc2904d5f2f6dabc91725
- Tests: cargo test --profile ci -p telperion-core --lib pipeline::grow, cargo test --profile ci -p telperion-core --lib catalogue::
- PRs: