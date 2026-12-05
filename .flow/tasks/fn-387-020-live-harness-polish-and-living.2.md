---
satisfies: [R2, R3]
---
# fn-387-020-live-harness-polish-and-living.2 Add incremental GrowthSession, within-year unfolding, annual sag creep, and crowding steering

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Implemented incremental `GrowthSession`, within-year botanical unfolding, annual mechanical sag creep, and 3D crowding-avoidance steering in `226cc8c89`:
- `engine.rs` / `mesh.rs` / `growing.rs`: `GrowthSession` advances incrementally 1 year at a time without re-simulating `1..=y`; `SeasonPose` unfolds autumn colouring, deciduous leaf fall, dormant winter wood (omitting newest-year flush), spring budburst shoot elongation, and leaf expansion while remaining bit-identical at integer ages.
- `sag.rs` / `light.rs` / `sinks.rs` / `propose.rs`: annual woody creep (`0.12`, length/section invariant -> exact carbon conservation `< 1e-11`) + local 3D crowding avoidance (`-grad(density)`) on lateral branches.
- All 7 `pipeline::grow::tests`, `generation_limit_guard` (2/2), `bark_resolution` (3/3), and `species_measure` spruce-1/7/42 (3/3 pass) green.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 226cc8c89
- Tests: cargo test --profile ci -p telperion-core --test generation_limit_guard (2/2), cargo test --profile ci -p telperion-core --lib pipeline::grow::tests (7/7), cargo test --profile ci -p telperion-render --test bark_resolution (3/3), species_measure spruce-1/7/42 (3/3 pass)
- PRs: