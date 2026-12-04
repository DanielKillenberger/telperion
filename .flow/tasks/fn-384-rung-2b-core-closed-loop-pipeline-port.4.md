# fn-384-rung-2b-core-closed-loop-pipeline-port.4 Update workspace tests, verify parity stills via mesh::drawn, and stage viewer-r2b

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Completed Rung 2B (`fn-384`) Task 4:
- Fixed `stage::prepare` tuple `element.take()` bug, unified `executor::Expansion` composite spray element and `Reference` box with `pipeline::outputs`, added rosette stem + carried-foliage establishment lowering in `convert.rs`, and enforced `canopy.cauline > 0.0` + bit-exact `merge_instances` in `drawn.rs` (`walk_rachis` passes <= 0.25 mm across all 19 walk points).
- Canonicalized all 8 preset `.values` files, registered `/traits/wood/` and `/traits/form/` browser groups, regenerated `docs/parameters.md` and `src/browser/parameters.generated.ts`, updated `docs/generation-limits-inventory.json`, updated `catalogue/date-palm/pins.json`, and resolved all test baselines across `telperion-core`, `telperion-jev`, and `telperion-render`.
- Built and ran `crates/telperion-render/examples/r2b_parity.rs` (`--release`): every age-40 real species builds under 85 ms (`6.45 ms` Date Palm to `80.63 ms` Beech), Telperion builds in `722.35 ms` (14,970 blooms), Laurelin in `674.11 ms` (52,227 blooms), and all 4 continuous walks blend smoothly with zero switch frames.
- Full workspace CI gate `cargo test --profile ci --workspace --no-fail-fast` passed 100%: **159 suites, 1,402 passed, 0 failed, 86 ignored**.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: d60a8feba
- Tests: cargo test --profile ci --workspace --no-fail-fast
- PRs: