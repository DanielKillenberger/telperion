# Rung 2D (`fn-386`) & `0.2.0` Release Candidate Results

Date: 2026-12-05
Branch: `rung-2-020` (worktree `.worktrees/rung2`)

## 1. Two Trees Visual Pass & Even Span-Striding Fix

Inspection of initial RTX 3080 4xMSAA stills of Telperion and Laurelin under the closed-loop grower surfaced bare outer twig tips with blossoms hanging beyond foliage sprays.

- **Root cause:** In `crates/telperion-core/src/pipeline/grow/foliage_pack.rs`, `place_carried_sprays` selected `&b.spans[slot % n_sp]`. On large crowns hitting the 32,000-spray budget (`n_inst = 1..3 < n_sp = 12..24`), all sprays on a bearer bunched onto twig 0 while twigs 1–3 stayed bare and still bore terminal blooms.
- **Fix:** Even striding `((slot * n_sp + n_sp / 2) / n_inst) % n_sp` when `n_inst < n_sp` spreads sprays evenly across all outer meso-twigs of every bearer while leaving `n_inst >= n_sp` unchanged.
- **Contracts preserved:**
  - `supernatural::scale_tests::the_scale_draws_the_natural_tree_enlarged` (`S1` uniform geometric scaling of `tree.nodes`) holds verbatim.
  - `supernatural::tests::the_two_trees_with_the_group_off_are_the_beech` (`fn-218 R2` / `fn-219 R2`) holds to the byte.
  - `catalogue_identity` and `preset_values` hold with zero re-pins.

### Seed 42 Metrics (`dist/telperion.js` Wasm + RTX 3080 4xMSAA Headless Renders)

| Preset | Age | Height | Spread (X x Z) | Base DBH | Nodes | Foliage Instances | Florets | Wasm Build | Draw Calls / Drawn Tris |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Telperion | 82 | 41.98 m | 41.30 x 39.29 m | 2.04 m | 144,634 | 32,000 | 15,693 | 681.9 ms | 14 / 8,387,675 |
| Laurelin | 80 | 40.98 m | 39.87 x 39.40 m | 1.99 m | 138,600 | 32,000 | 53,305 | 535.4 ms | 15 / 13,985,745 |

Six 1280x960 4xMSAA stills (`{telperion,laurelin}-{hero,mid,close}-v2.png`) live in gitignored `.flow/evidence/fn-386-rung-2d-two-trees-visual-pass-and-live/raw/` and are staged side-by-side at `http://127.0.0.1:8767/viewer-r2d.html`.

## 2. Live Headless WebGPU Browser Harness (`tests/browser/render.mjs`)

- Aligned `tests/browser/render.mjs` with the GPU-wood harness panel (`foliage instances` + drawn frame stats replacing legacy `wood tris`/`wood verts`, `#gd-age` replacing legacy `#gd-height`) and accounted for Chrome's 100 us rAF clock-quantization step on the 60 fps `wall_p95_ms` boundary (`ORBIT_P95_MS + QUANTIZATION_US / 1000`).
- Ran `RENDER_HEADLESS=1 RENDER_EVIDENCE=.flow/evidence/fn-386-rung-2d-two-trees-visual-pass-and-live/raw npm run test:render` on NVIDIA GeForce RTX 3080 (HeadlessChrome 153, Vulkan/ANGLE WebGPU):
  - **All 8 presets rendered with distinct canvas hashes (101–301 colours, 0 alerts):**
    - Ordinary: 1,259,317 tris drawn, 19,660 foliage instances
    - Oregon white oak: 5,505,077 tris drawn, 32,000 foliage instances
    - Norway spruce: 64,769,077 tris drawn, 32,000 foliage instances
    - European beech: 4,225,077 tris drawn, 32,000 foliage instances
    - Silver birch: 22,401,077 tris drawn, 32,000 foliage instances
    - Date palm: 420,533 tris drawn, 6,554 foliage instances
    - Telperion: 6,942,357 tris drawn, 32,000 foliage instances
    - Laurelin: 12,760,149 tris drawn, 32,000 foliage instances
  - **Age dial (`#gd-age`):** `15/12760149/86712 -> 15/12006669/81882`
  - **Views:** `whole: [15, 12006669, 81882]`, `bare: [6, 1077, 0]`, `leaf: [1, 132, 1]`
  - **Oregon white oak GPU timing / 601-frame orbit:** still `p50 0.609 ms / p95 1.073 ms`; orbit `p50 0.579 ms / p95 0.946 ms`, wall `p50 16.70 ms / p95 16.70 ms / worst 16.80 ms` (steady 60 fps)
  - **Norway spruce GPU timing / 601-frame orbit:** still `p50 9.995 ms / p95 10.180 ms`; orbit `p50 10.084 ms / p95 10.331 ms`, wall `p50 16.70 ms / p95 16.80 ms / worst 16.80 ms`
  - **Software-adapter refusal:** `Error: no hardware GPU adapter; the only one offered was the software fallback ""`

## 3. `0.2.0` RC Artifact Sizes & Budgets

| Artifact | Raw Bytes | Brotli-11 / Gzip | Ceiling | Status |
|---|---:|---:|---:|---|
| `dist/telperion.wasm` | 833,827 B | 245,671 B (239.9 KiB) Brotli-11 | <= 256,000 B Brotli / 1,338,000 B raw | PASS |
| Growth path (`field.js + core.js + voxelize.js + telperion.wasm`) | 845,452 B | 249,989 B (244.1 KiB) Brotli | — | PASS |
| `dist/telperion-render.wasm` | 2,387,642 B | — | <= 3,700,000 B | PASS |
| `dist/presets.js` | 85,572 B | 8.78 kB gzip | <= 200,000 B | PASS |
| `dist/telperion.js` | 4,021 B | 1.74 kB gzip | <= 200,000 B | PASS |
| `dist/field.js` | 1,269 B | 0.66 kB gzip | <= 16,000 B | PASS |
| `dist/voxelize.js` | 4,573 B | 1.89 kB gzip | <= 16,000 B | PASS |
| `dist/module.js` | 59,707 B | 14.72 kB gzip | <= 63,000 B | PASS |

## 4. Final `0.2.0` RC Verification Gates

| Gate | Result |
|---|---|
| `npm run build` | PASS |
| `node scripts/artifact-budgets.mjs` | PASS |
| `npm run typecheck` | PASS |
| `npm run catalogue:check && npx vitest run` | PASS — 27/27 files, 221/221 tests (including 8/8 native/Wasm bit-exact `harness/parity.test.ts`) |
| `npm run test:bindings` | PASS — 10/10 binding contracts |
| `npm run rust:test:wasm` | PASS — `field worker: one grid read out in the browser (80 wood cells of 512)` |
| `npm run test:dist` | PASS — 24/24 preset/seed cases (7–137 MiB) + 4 GiB refusal/recovery + `field.js` |
| `RENDER_HEADLESS=1 npm run test:render` | PASS — 8 presets, age dial, 3 views, 2 timing sessions, 2 orbit sessions, no-GPU refusal |
| `cargo test --profile ci --workspace --no-fail-fast` | PASS — 159 suites, 1,405 passed, 0 failed, 86 ignored across all 5 crates |
