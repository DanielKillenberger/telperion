# official-threejs-adapter: result

## Tests (measured, 12 Dec 2026)

`npx vitest run packages/three`: 2 files, 23 tests passed in 43 s. All eight `PRESETS` are built through `TreeEngine` with `{ surface: true, foliage: true }` and converted. Telperion and Laurelin carry flowers; the six natural presets carry none, and the test asserts both cases. The first run failed only on the test's own disposal counter, which counted the shared bark material once per chunk; that was fixed in the test, not in the adapter.

## Final verification (measured, 13 Dec 2026, at 0fe217af0)

- `npx vitest run packages/three`: 2 files, 26 tests passed. Round 2's S4 added two assertions (a disposed clone is left empty; copying onto a built tree frees its own buffers once). Both fail on 2cd62e00a.
- `npm run typecheck`, `npm run build` and `node scripts/artifact-budgets.mjs` passed. The wasm stays at 943,691 bytes; no file under `crates/`, `src/`, `dist/` or `scripts/artifact-budgets.json` changed.
- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`: green. Every suite ran, none skipped on a receipt. nextest: 1,319 passed, 53 skipped, test run 341 s against the 1,560 s budget. node: 35 files, 286 tests. The package check and the core without geometry both passed.
- The S4 clone fix was not re-proved live. The live proof below disposes only the original tree.

## Live proof (measured, MergeFoundry session browser, 13 Dec 2026)

A throwaway Vite page (ignored, `raw/live/`) imports `three`, `three/webgpu`, `telperion` and `@telperion/three`, then draws the same output once with `WebGLRenderer` and once with `WebGPURenderer`.

| preset | wood chunks | leaves | flowers | WebGL triangles | WebGPURenderer triangles | backend |
|---|---|---|---|---|---|---|
| silver-birch | 6 | 38,615 | none | 27,697,324 | 27,697,325 | WebGL2 fallback |
| telperion | 43 | 189,286 | 18,716 | drawn | drawn | WebGL2 fallback |

- After a render, `dispose()` took a `WebGLRenderer`'s `info.memory.geometries` from 7 to 0 (silver birch).
- No console errors from the page. The one 404 was the favicon.
- The session browser offered no WebGPU adapter, so `WebGPURenderer` ran on its WebGL2 backend. The node-material path that converts `MeshStandardMaterial` was exercised. A native WebGPU device was **not**: that is inconclusive, not a pass.
- Stills stay local in `raw/live-*.jpg`. The birch draws white bark and varied green leaves. Telperion's leaves are near-black because its family's front colour is 0.021/0.016/0.007 linear. Telperion's flowers show white.
