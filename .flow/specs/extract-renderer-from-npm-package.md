---
id: extract-renderer-from-npm-package
title: Extract telperion-render from the published npm package
after: forest-scene-composition-and-lighting-polish
---

## Goal

Separate the published `telperion` npm package from the repository's reference WebGPU renderer (`telperion-render`) so npm consumers install only the lean, engine-agnostic CPU tree generator (`telperion.wasm`, `telperion.js`, `core.js`, `presets.js`, `field.js`, `voxelize.js`, and their `.d.ts` declarations), while `crates/telperion-render`, `src/browser/render.ts`, and `src/browser/module.ts` remain completely intact in the repository as the reference WebGPU renderer and demo suite.

## Acceptance Criteria

- **R1 (Generator-only npm public API & build scripts):**
  - `src/index.ts` removes `createRenderer` and renderer type exports (`FrameStats`, `Point`, `Pose`, `Renderer`, `Submitted`, `TimingReport`, `View`), exporting only the engine-agnostic generator API (`TreeEngine`, `initializeTreeCore`, presets, `decodeNormals`, `leaf*` helpers, and generator types).
  - `package.json` removes `"./telperion-render.wasm"` from `exports`, updates `"build"` to `"npm run wasm:build && tsc -p tsconfig.build.json && vite build"`, and clears stale `dist/` output before building (`prebuild`) while keeping `npm run render:build` in `dev`, `pretest`, `pretypecheck`, and as its own script.
- **R2 (Generator-only `dist/` bundle & declarations):**
  - `scripts/build-render.mjs` copies `telperion-render.wasm` only to `src/browser/` (never to `dist/`).
  - `vite.config.ts` removes the `RENDER` / `module` manual chunk and updates comments to reflect that `vite build` emits only the generator library (`telperion.js`, `core.js`, `presets.js`, `field.js`, `voxelize.js` + `telperion.wasm`).
  - `tsconfig.build.json` excludes `src/browser/render.ts`, `src/browser/module.ts`, and `src/browser/render` so `dist/` ships only generator type declarations.
  - A clean `npm run build` and `npm pack --dry-run` contain zero `telperion-render.wasm`, `module.js`, `browser/render.d.ts`, or `browser/module.d.ts`.
- **R3 (Updated package tests & artifact budgets):**
  - `scripts/artifact-budgets.json` removes `dist/telperion-render.wasm` and `dist/module.js` and updates `"recipe"` to reflect `scripts/build-wasm.mjs` + `tsc -p tsconfig.build.json` + `vite build`, leaving `scripts/artifact-budgets.fn170-frozen.json` untouched.
  - `scripts/test-dist.mjs` requires `['telperion.js', 'telperion.wasm', 'field.js', 'presets.js', 'voxelize.js']`, explicitly asserts `telperion-render.wasm`, `module.js`, `browser/render.d.ts`, and `browser/module.d.ts` are absent from `dist/`, explicitly asserts `dist/telperion.js` does not reference `telperion-render.wasm` or `createRenderer`, and preserves all 24 preset builds, the refused-case check, `field.js`, and `presets.js` assertions.
  - `node scripts/artifact-budgets.mjs`, `npm run test:dist`, `scripts/artifact-budgets.test.mjs`, and `scripts/growth-path.test.mjs` pass.
- **R4 (Repository renderer, harness & CI intact):**
  - `crates/telperion-render`, `src/browser/render.ts`, `src/browser/module.ts`, `src/browser/render/`, `harness/`, `tests/browser/render.mjs`, `src/browser/render.test.ts`, and `src/browser/module.test.ts` remain intact and continue passing (`npm test`, `npm run typecheck`, `npm run test:bindings`).
  - `.github/actions/package/action.yml` drops the unnecessary `wasm-bindgen` install step now that `npm run build` no longer builds `telperion-render`.
- **R5 (Documentation updated):**
  - `README.md` clearly states that the published npm package ships only the engine-agnostic generator (`telperion.wasm`, `presets`, `field`, `voxelize`) while `crates/telperion-render` and `src/browser/render.ts` live in the repository as the reference WebGPU renderer and demo harness.

## Boundaries

- Does not delete, modify, or break `crates/telperion-render`, `src/browser/render.ts`, `src/browser/module.ts`, `src/browser/render/`, `harness/`, `tests/browser/render.mjs`, `src/browser/render.test.ts`, or `src/browser/module.test.ts`.
- Does not change `crates/telperion-core` botanical growth, wire protocol, or Wasm core exports.
- Does not modify `scripts/artifact-budgets.fn170-frozen.json` or raise any remaining artifact's `ceilingBytes`.
