---
id: fn-385-rung-2c-direct-grower-to-field-and-slim
title: "Rung 2C: Direct Grower-to-Field and Slim Fast Wasm"
---

# Rung 2C: Direct Grower-to-Field (R3), Detach `telperion-space` from Wasm, and Hit `<= 250 KB` Brotli / `<= 124 ms` Wasm Targets

## Baseline Measurements (checked on `21148369d`)
- `telperion_wasm.wasm`: `1,169,257 B` raw, `974,856 B` stripped, `271,711 B` (`265.3 KiB`) Brotli-11 (with `telperion-space` still linked).
- Wasm age-40 `{ foliage: true }` / `{ field: { n: 32 } }` timings (Node V8):
  - `date-palm`: `13.5 ms` / `21.0 ms`
  - `oregon-white-oak`: `58.7 ms` / `77.0 ms`
  - `ordinary`: `60.7 ms` / `82.2 ms`
  - `silver-birch`: `80.1 ms` / `94.8 ms`
  - `norway-spruce`: `132.8 ms` (`foliageMs = 38.8 ms`) / `125.5 ms`
  - `european-beech`: `136.1 ms` (`growthMs = 117.8 ms`) / `170.4 ms` (`planMs = 6.7 ms`, `fieldMs = 40.1 ms`)

## Acceptance Criteria
1. **Direct Grower-to-Field (`R3`)**: Field requests on woody closed-loop trees (`tree.carried.is_some()` and `canopy.rosette_fronds <= 0.0`) splat wood sweeps and carried bearer spans directly into `pipeline::field::Grid` (with `limb_system` attribution and organ floret counts), bypassing legacy `foliage::plan::plan` and `build_element`. Hybrid/rosette trees (`rosette_fronds > 0.0`) compose rosette frond descriptors cleanly alongside carried spans; `limb_clumping > 0.0` still refuses by name.
2. **Detach `telperion-space` from `telperion-wasm`**: Inline the ~130 lines of shared pure helpers (`Transcendental` via `libm`, `memory::stage`, `mix32`/organ/placement hashes, `unfold::course`) into `crates/telperion-core/src/support.rs` and gate `telperion-space` behind optional feature `legacy-space` (enabled in `default`, disabled in `telperion-wasm`). `cargo tree -p telperion-wasm` lists zero `telperion-space` crate.
3. **Wasm size & speed budgets**:
   - Shipped stripped `dist/telperion.wasm` Brotli-11 `<= 250 KB` (`<= 256,000 B`).
   - Every age-40 real species (`ordinary`, `oregon-white-oak`, `norway-spruce`, `silver-birch`, `european-beech`, `date-palm`) builds in `<= 124 ms` in Wasm (`{ foliage: true }` and `{ field: { n: 32 } }`).
4. **Full verification**: `npm run build`, `npm test`, `npm run test:dist`, `npm run test:bindings`, `npm run rust:test:wasm`, and `cargo test --profile ci --workspace --no-fail-fast` all pass.
