# official-threejs-adapter: result

## Tests (measured, 12 Dec 2026)

`npx vitest run packages/three`: 2 files, 23 tests passed in 43 s. All eight `PRESETS` are built through `TreeEngine` with `{ surface: true, foliage: true }` and converted. Telperion and Laurelin carry flowers; the six natural presets carry none, and the test asserts both cases. The first run failed only on the test's own disposal counter, which counted the shared bark material once per chunk; that was fixed in the test, not in the adapter.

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
