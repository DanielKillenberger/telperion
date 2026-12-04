# fn-384-rung-2b-core-closed-loop-pipeline-port.3 Switch pipeline::build to single closed-loop pipeline with supernatural and rosette support

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Switched `pipeline::skeleton` exclusively to `pipeline::grow::grow`, integrated composite sprays and cauline+rosette instance merging into `stage::prepare` and `drawn::leaves`, wired `/supernatural` scale/internode/flowering/writhe bias, and verified all 8 presets (`ordinary`, `oak`, `spruce`, `birch`, `beech`, `palm`, `telperion`, `laurelin`) plus 4 hybrid blends build through `telperion_core::mesh::drawn` cleanly (`6.5-90.1 ms` ci-profile at age 40; Telperion 41.9 m with 16,272 florets; Laurelin 41.5 m with 54,558 florets).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: a22f2680b0d9745763c4087fa863875d98a2b84f
- Tests: cargo test --profile ci -p telperion-core --lib pipeline::grow
- PRs: