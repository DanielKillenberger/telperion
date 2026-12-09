# Extract `telperion-render` from the published npm package (Result)

Spec: [`.flow/specs/extract-renderer-from-npm-package.md`](../../specs/extract-renderer-from-npm-package.md)

## Delivered

- **R1 (Generator-only npm public API & build scripts):**
  - Removed `createRenderer` and renderer type exports (`FrameStats`, `Point`, `Pose`, `Renderer`, `Submitted`, `TimingReport`, `View`) from `src/index.ts`; exported `Stages` alongside the generator API (`TreeEngine`, `initializeTreeCore`, presets, `decodeNormals`, `leaf*` helpers, and generator types).
  - Removed `"./telperion-render.wasm"` from `package.json` `exports`, removed `npm run render:build` from `"build"`, and added `"prebuild"` to clear stale `dist/` output before building while keeping `npm run render:build` in `dev`, `pretest`, `pretypecheck`, and as a standalone script.
- **R2 (Generator-only `dist/` bundle & declarations):**
  - Updated `scripts/build-render.mjs` to copy `telperion-render.wasm` only to `src/browser/`.
  - Removed `RENDER` / `module` from `vite.config.ts` `manualChunks` and updated comments.
  - Excluded `src/browser/render.ts`, `src/browser/module.ts`, and `src/browser/render` in `tsconfig.build.json`.
- **R3 (Updated package tests & artifact budgets):**
  - Removed `dist/telperion-render.wasm` and `dist/module.js` from `scripts/artifact-budgets.json` and updated `"recipe"`, leaving `scripts/artifact-budgets.fn170-frozen.json` unmodified.
  - Updated `scripts/artifact-budgets.test.mjs` so live `b` checks use `dist/telperion.wasm` while historical `fn150`/`fn170`/`Decisions` replays validate against `frozen` and `frozenRecorded`.
  - Updated `scripts/test-dist.mjs` to require `telperion.js`, `telperion.wasm`, `field.js`, `presets.js`, and `voxelize.js`, fail if `telperion-render.wasm`, `module.js`, `browser/render.d.ts`, or `browser/module.d.ts` exist in `dist/`, and fail if `dist/telperion.js` references `telperion-render.wasm` or `createRenderer`.
- **R4 (Repository renderer, harness & CI intact):**
  - Kept `crates/telperion-render`, `src/browser/render.ts`, `src/browser/module.ts`, `src/browser/render/`, `harness/`, `tests/browser/render.mjs`, `src/browser/render.test.ts`, and `src/browser/module.test.ts` intact.
  - Removed the redundant `./.github/actions/wasm-bindgen` step from `.github/actions/package/action.yml`.
- **R5 (Documentation updated):**
  - Updated `README.md` so consumers see that the npm package ships only the engine-agnostic generator (`telperion.wasm`, `telperion/presets`, `telperion/field`, `telperion/field/voxelize`) while `crates/telperion-render` and `src/browser/render.ts` live in the repository as the reference WebGPU renderer and demo harness.

## Measured `dist/` & `npm pack --dry-run` Output

All builds and checks ran with `CARGO_TARGET_DIR=/home/daniel/Projects/telperion/target-track2`.

### `dist/` Artifact Sizes & Budgets (`node scripts/artifact-budgets.mjs`)

| Artifact | Bytes | Ceiling |
|---|---:|---:|
| `dist/telperion.wasm` | 927,591 | 1,338,000 |
| `dist/telperion.js` | 2,461 | 200,000 |
| `dist/presets.js` | 85,574 | 200,000 |
| `dist/field.js` | 1,269 | 16,000 |
| `dist/voxelize.js` | 4,573 | 16,000 |
| `dist/core.js` | 5,773 | — |

Growth path (`node scripts/growth-path.mjs`): `272,825` Brotli bytes (`939,206` raw) across 4 files:
- `field.js`: `1,269` raw, `591` Brotli
- `core.js`: `5,773` raw, `2,020` Brotli
- `voxelize.js`: `4,573` raw, `1,703` Brotli
- `telperion.wasm`: `927,591` raw, `268,511` Brotli

### `npm pack --dry-run` File List (`21` files, `396.3 kB` packed notice / `388K` tarball, `1.2 MB` unpacked)

- `LICENSE` (`1.1kB`)
- `README.md` (`34.9kB`)
- `dist/browser/core.d.ts` (`6.5kB`)
- `dist/browser/leaf.d.ts` (`2.5kB`)
- `dist/browser/parameters.generated.d.ts` (`69.5kB`)
- `dist/browser/presets.d.ts` (`785B`)
- `dist/browser/presets.generated.d.ts` (`208B`)
- `dist/browser/wire.d.ts` (`515B`)
- `dist/browser/wood.d.ts` (`471B`)
- `dist/core.js` (`5.8kB`)
- `dist/field.js` (`1.3kB`)
- `dist/field/index.d.ts` (`1.9kB`)
- `dist/field/types.d.ts` (`1.4kB`)
- `dist/field/voxelize.d.ts` (`2.0kB`)
- `dist/index.d.ts` (`552B`)
- `dist/presets.js` (`85.6kB`)
- `dist/telperion.js` (`2.5kB`)
- `dist/telperion.wasm` (`927.6kB`)
- `dist/voxelize.js` (`4.6kB`)
- `dist/wasm-source.d.ts` (`78B`)
- `package.json` (`3.3kB`)

## Verification

- `rm -rf dist && npm run build`: exited `0`; verified `prebuild` removed stale `telperion-render.wasm`, `module.js`, `browser/render.d.ts`, and `browser/module.d.ts` before rebuilding.
- `npm pack` + unpack `package/dist` + `node scripts/artifact-budgets.mjs` + `node scripts/growth-path.mjs` + `npm run test:dist`: exited `0`; built all 24 preset/seed cases (`<= 139 MiB` Wasm memory under `3,584 MiB` bar), verified the refused age-70 `norway-spruce` case and subsequent recovery (`81,281` nodes in `3,059 MiB`), verified `field.js` and `presets.js`, and confirmed `telperion-render.wasm`, `module.js`, `browser/render.d.ts`, and `browser/module.d.ts` are absent.
- `npm test`: `catalogue:check` (`6` species pass) + `vitest run` (`27` test files, `215/215` tests passed).
- `npm run typecheck`: `pretypecheck` (`render:build`) wrote `src/browser/telperion-render.wasm` (`2,337,613` bytes) without touching `dist/`, and `tsc --noEmit` exited `0`.
- `npm run test:bindings`: exited `0` in headless Chromium (`10/10` binding contract checks passed).
