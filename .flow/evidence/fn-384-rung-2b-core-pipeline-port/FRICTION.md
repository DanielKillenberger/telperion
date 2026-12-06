# Friction Reports — `fn-384-rung-2b-core-closed-loop-pipeline-port`

## 2026-12-04 — Legacy `telperion-space` tests dominate full workspace CI runtime
- **What we were doing:** Running the local workspace gate (`cargo test --profile ci --workspace --no-fail-fast`) after porting the closed-loop grower into `telperion-core`.
- **What slowed progress:** Legacy `telperion-space` tests (e.g., `pipeline::space::repeat_tests` running `telperion_space::grow` 3x on Telperion in ~180 s, plus `telperion-space`'s own `every_setting_changes_the_tree_by_degree` suite taking ~355 s) added ~9–11 minutes to each full workspace test run (~15 minutes total), whereas the new closed-loop grower builds Telperion in 0.72 s.
- **Cost:** ~30 minutes wall time across two full workspace test passes.
- **Remedy:** Rung 2C removes `telperion-space` from `telperion-core` / `telperion-wasm` (and retiring obsolete `telperion-space` heavy sweeps once the legacy crate is detached will cut the full workspace CI gate from ~15 minutes to ~2 minutes).
