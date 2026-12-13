# studio-glb-export-and-colliders: evidence

Measured 13 Dec 2026 on `feat/studio-glb-export-and-colliders` (based on `18f5fab83b394ab205439da369e8a0fc02b2d021`).

## Packaging and artifact budgets (R16)

`npm run build` + `node scripts/artifact-budgets.mjs` + `npm pack --dry-run` + `npm run site:build`:

- npm package (`telperion-0.4.0.tgz`, 26 files): zero `telperion-studio-export` or `export-worker` files included; `npm run test:dist` verifies absence and passes all 24 cases.
- `dist/telperion.wasm`: 1,049,407 bytes (ceiling 1,338,000; unchanged)
- `dist/telperion.js`: 2,544 bytes (ceiling 200,000)
- `dist/presets.js`: 90,552 bytes (ceiling 200,000)
- `dist/field.js`: 1,269 bytes (ceiling 16,000)
- `dist/voxelize.js`: 4,573 bytes (ceiling 16,000)
- `dist/three.js`: 12,586 bytes (ceiling 16,000)
- Site-only lazy `telperion-studio-export.wasm`: 1,272,678 bytes raw, 325,458 bytes Brotli (`dist-site/telperion-studio-export-*.wasm`, `dist-site/export-worker-*.js` 7.65 kB). Zero network requests on initial Studio load in both Vite dev and `dist-site` production builds.
- Site-only `telperion-render.wasm` (with lazy `ColliderOverlay`): 2,786,084 bytes raw, 666,983 bytes Brotli.

## Browser worker GLB validation (R1, R5–R12)

`npm run studio:export:verify` ran the real ES module worker (`apps/studio/export-worker.ts`) and lazy `telperion-studio-export.wasm` in headless Chromium, validated all 15 browser-exported GLBs with Khronos `gltf-validator` (`2.0.0-dev.3.10`, `maxIssues: 50`) and Three.js `GLTFLoader` (`0.187.0`), verified repeatability (identical SHA-256 on repeat compact oak export), verified detail reduction while preserving exact scaffold capsules and joints, and verified scaffold bone rotation moves bound wood and attached colliders in Three.js.

| Case | GLB bytes | Estimate delta | Wood tris | Rendered foliage tris | Capsules | Joints | Prepare (ms) | Encode (ms) | Validator E/W/I |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| `oak15` static / no foliage / no col | 916,448 | +0.03% | 47,762 | 0 | 0 | 0 | 39.5 | 6.7 | 0 / 0 / 0 |
| `oak15` static / no foliage / col | 926,464 | -0.24% | 47,762 | 0 | 22 | 0 | 11.7 | 1.4 | 0 / 0 / 0 |
| `oak15` static / foliage / no col | 1,164,600 | -0.03% | 47,762 | 1,044,900 | 0 | 0 | 10.5 | 2.6 | 0 / 0 / 6 |
| `oak15` static / foliage / col | 1,174,620 | -0.24% | 47,762 | 1,044,900 | 22 | 0 | 13.0 | 2.0 | 0 / 0 / 6 |
| `oak15` skinned / no foliage / no col | 1,235,624 | +0.02% | 47,762 | 0 | 0 | 11 | 10.2 | 1.7 | 0 / 0 / 0 |
| `oak15` skinned / no foliage / col | 1,245,756 | -0.19% | 47,762 | 0 | 22 | 11 | 9.3 | 1.8 | 0 / 0 / 0 |
| `oak15` skinned / foliage / no col | 1,485,784 | +0.41% | 47,762 | 1,044,900 | 0 | 11 | 9.5 | 2.3 | 0 / 0 / 18 |
| `oak15` skinned / foliage / col | 1,495,868 | +0.23% | 47,762 | 1,044,900 | 22 | 11 | 9.2 | 2.3 | 0 / 0 / 18 |
| `reducible-full` (`lobes=0, segs=24`) | 1,557,356 | +0.22% | 50,324 | 1,044,900 | 22 | 11 | 9.5 | 2.4 | 0 / 0 / 18 |
| `reducible-light` (`Wood=Light, Foliage=Light`) | 885,344 | +0.39% | 29,932 | 259,892 | 22 | 11 | 6.4 | 1.0 | 0 / 0 / 18 |
| `ordinary` (shipped, static) | 7,353,616 | -0.19% | 330,714 | 1,436,672 | 121 | 0 | 62.2 | 15.2 | 0 / 0 / 6 |
| `oregon-white-oak` (shipped, skinned) | 10,335,128 | -0.08% | 344,264 | 5,420,580 | 210 | 35 | 67.9 | 16.4 | 0 / 0 / 50 |
| `norway-spruce` (shipped, static) | 37,098,044 | -0.12% | 1,782,060 | 104,580,384 | 355 | 0 | 262.1 | 80.1 | 0 / 0 / 6 |
| `date-palm` (shipped, static) | 6,269,824 | -2.00% | 305,040 | 419,456 | 1,094 | 0 | 29.1 | 10.4 | 0 / 0 / 8 |
| `telperion` (shipped, static) | 75,627,536 | -0.66% | 3,513,602 | 8,590,948 | 4,456 | 0 | 932.8 | 142.0 | 0 / 0 / 8 |

- Main-thread heartbeat max lag during `norway-spruce` and 75.6 MB `telperion` exports: `25.1–25.2 ms` on a 25 ms timer (zero main-thread blocking).
- Informational validator notes are exclusively `UNSUPPORTED_EXTENSION` (`EXT_mesh_gpu_instancing`) and dependent `UNUSED_OBJECT` notices on instancing accessors / unused foliage material slots; foliage-off exports report `0 / 0 / 0`.
- Production `dist-site` smoke test: fingerprinted `export-worker-*.js` loaded lazily and produced a valid 165,896-byte GLB.
- Oregon white oak collider inspection: 210 capsules, measured max fit error `4.22 cm` in `51.3 ms`.

## UI, accessibility, and WebGPU status (R2, R4, R15)

- Verified real Studio UI (`GrowerDev`, `CollidersControl`, `ExportDialog`, real Wasm worker + browser download) at `1280×900` and `390×844` with zero horizontal overflow, zero header nav overflow, zero control overlap, Escape dismissal + focus restoration, and ≥ 44×44 touch targets on the mobile export sheet.
- **Local WebGPU status (inconclusive for live GPU wireframe pixels):** Both MergeFoundry's session browser and headless Chromium reported `adapterInfo: "no-adapter"` on this host (headless NVIDIA ICD unavailable). The WGSL overlay shader (`collider_overlay.wgsl`), naga validation, storage-buffer limit, `compile_size` ceiling, CPU capsule transform (sphere, vertical, branching), dormant resource counts, and `Stage.setColliders` integration all passed CPU and Wasm checks.
