# fn-385-rung-2c-direct-grower-to-field-and-slim.2 Inline shared helpers and detach telperion-space from telperion-wasm

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Inlined tiny shared helpers (libm Transcendental, bit-exact hypot, mix32, contract, lineage_keys, organ/organs, unfold, stage) into telperion-core/src/support.rs and gated telperion-space behind optional feature legacy-space (off in telperion-wasm). Zero telperion-space in cargo tree -p telperion-wasm; stripped Wasm dropped from 974,856 B to 835,899 B and Brotli-11 from 271,711 B (265.3 KiB) to 245,236 B (239.5 KiB), passing <= 250 KB.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 2bddc9f95
- Tests: cargo tree -p telperion-wasm | grep telperion-space (empty), cargo build --release --target wasm32-unknown-unknown -p telperion-wasm, cargo test --profile ci -p telperion-wasm, cargo test --profile ci -p telperion-core --test generation_limit_guard --test space_presets
- PRs: