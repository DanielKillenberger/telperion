# Rung 2C Results (`fn-385-rung-2c-direct-grower-to-field-and-slim`)

Date: 2026-12-04
Branch: `rung-2-020` (worktree `.worktrees/rung2`)

## Summary

Rung 2C completed all four objectives on the closed-loop grower without leaving any legacy `telperion-space` dependency in `telperion-wasm`:

1. **Direct Grower-to-Field (`R3`, `0104e5aae`)**: `plan::plan_carried` reads `Tree::carried` directly for woody trees, bypassing legacy `bearing_runs` traversal and skipping `build_element` on field-only requests while preserving limb-system attribution, count conservation, and `limb_clumping > 0` refusal by name.
2. **`telperion-space` Detached from Wasm (`2bddc9f95`)**: Inlined the tiny shared helpers (`libm` `Transcendental`, bit-exact `hypot`, `mix32`, `contract::{child, draw}`, `lineage_keys`, `organ`/`organs`, `unfold`, `stage`) into `crates/telperion-core/src/support.rs` and gated `telperion-space` behind optional feature `legacy-space` (enabled in `default`, disabled in `telperion-wasm`). `cargo tree -p telperion-wasm | grep telperion-space` is empty.
3. **Wasm Hot-Path Optimization (`ffc0b18ab` + `Transcendental` parity)**:
   - Exact algebraic pipe-bound fast path in `mechanics.rs` (`M^2 <= (sigma^2 / (16 * pi)) * T^3`), eliminating `sqrt`, `2x hypot`, and `cbrt` on ~90% of segment evaluations.
   - 6-extremum seeded bounding box + `bounds_validated` in `foliage.rs` / `drawn.rs`, eliminating redundant multi-thousand-vertex conifer frond scans.
   - Per-cell primary slot in `field::splat::Tally`, wood early-out, and flat triple loops (zero `HashMap` probes on single-system and zero-weight boundary touches).
   - Inline `fast_exp_neg` (`< 2e-7` error) and reusable scratch buffers in `light.rs`.
   - Pinned `Transcendental` (`*_fixed`) across all 12 `pipeline/grow/` modules for bit-identical native/Wasm parity on all 8 presets.
4. **Full JS, Wasm, and Rust Verification**: All budgets and suites green.

## Artifact Sizes

| Artifact / Metric | Rung 2C Baseline (`21148369d`) | Rung 2C Final | Budget | Status |
|---|---|---|---|---|
| `telperion_wasm.wasm` (raw) | 1,169,257 B | **1,022,337 B** | — | -146,920 B |
| `dist/telperion.wasm` (stripped) | 974,856 B | **833,795 B** | `<= 1,338,000 B` | **PASS** (-141,061 B) |
| `dist/telperion.wasm` (Brotli-11) | 271,711 B (265.3 KiB) | **245,662 B (239.9 KiB)** | `<= 256,000 B` (250 KB) | **PASS** (-26,049 B) |
| Entire growth path Brotli (`field.js + core.js + voxelize.js + telperion.wasm`) | — | **249,980 B (244.1 KiB)** | `<= 256,000 B` | **PASS** |
| `dist/presets.js` | ~150,000 B | **85,572 B** (8.78 kB gzip) | `<= 200,000 B` | **PASS** |
| `cargo tree -p telperion-wasm \| grep telperion-space` | present | **empty** | zero | **PASS** |

## Wasm Build Speed (`dist/telperion.wasm` in Node V8)

All six age-40 real species build in **9.0–75.6 ms** in Wasm (1.6x–11x faster than the `<= 124 ms` target), and Telperion/Laurelin dropped from 1.20–1.42 s to **0.50–0.59 s**:

| Preset | Age | Height | Baseline `fol` / `fld32` | Final `fol` (`growth` + `foliage`) | Final `fld32` (`growth` + `plan` + `field`) | `<= 124 ms` |
|---|---|---|---|---|---|---|
| `ordinary` | 40 | 11.10 m | 60.7 / 82.2 ms | **34.2 ms** (26.0 + 8.1) | **31.9 ms** (20.1 + 0.9 + 11.0) | **PASS** |
| `oregon-white-oak` | 40 | 11.39 m | 58.7 / 77.0 ms | **31.7 ms** (19.0 + 12.0) | **29.9 ms** (18.8 + 0.4 + 10.7) | **PASS** |
| `norway-spruce` | 40 | 10.72 m | 132.8 / 125.5 ms | **61.0 ms** (46.2 + 14.5) | **67.9 ms** (45.3 + 0.4 + 22.2) | **PASS** |
| `european-beech` | 40 | 9.85 m | 136.1 / 170.4 ms | **67.4 ms** (53.0 + 14.1) | **75.6 ms** (51.6 + 1.3 + 22.7) | **PASS** |
| `silver-birch` | 40 | 15.24 m | 80.1 / 94.8 ms | **40.2 ms** (26.6 + 13.1) | **41.0 ms** (26.7 + 0.4 + 13.8) | **PASS** |
| `date-palm` | 40 | 21.84 m | 13.5 / 21.0 ms | **9.0 ms** (6.0 + 2.8) | **12.3 ms** (5.8 + 1.8 + 4.6) | **PASS** |
| `telperion` | 82 | 42.04 m | 1,254 / 1,424 ms | **545.4 ms** (524.2 + 15.0) | **594.3 ms** (520.5 + 3.2 + 70.6) | Legendary |
| `laurelin` | 80 | 41.47 m | 1,197 / 1,352 ms | **503.4 ms** (472.0 + 14.8) | **563.8 ms** (482.2 + 2.9 + 78.7) | Legendary |

## Wasm Peak Memory (`npm run test:dist`, surface + foliage)

All 24 preset × seed cases (`[1, 7, 42]`) completed in **7–137 MiB** (0.0–1.1 s each, well under the 3,584 MiB bar), and the extreme-productivity `age = 70` OOM case triggered the exact named refusal (`Tree core: the wood needs 733824 bytes and the machine did not give them`) and recovered cleanly on the next build.

## Verification Gates

- `npm run build` + `node scripts/artifact-budgets.mjs`: **PASS** (all 7 artifact ceilings + growth path 249,980 Brotli bytes).
- `npm run typecheck`: **PASS** (0 TS errors).
- `npm run catalogue:check`: **PASS** (6 species pass structure check).
- `npx vitest run`: **PASS** (27/27 test files, 221/221 tests, including all 8 native/Wasm bit-identical `parity.test.ts` cases).
- `npm run test:bindings`: **PASS** (all 10 headless Chromium browser binding checks).
- `npm run rust:test:wasm`: **PASS** (field worker in headless Chromium: 80 wood cells of 512).
- `npm run test:dist`: **PASS** (all 24 preset/seed cases + 4 GiB OOM refusal & recovery + `field.js` in Node).
- `cargo test --profile ci --workspace --no-fail-fast`: **PASS** (159 suites, 1,405 passed, 0 failed, 86 ignored across all 5 crates after updating `twigs.rs` `hypot_fixed` inventory entry and `catalogue/date-palm/pins.json` skeleton hash).
