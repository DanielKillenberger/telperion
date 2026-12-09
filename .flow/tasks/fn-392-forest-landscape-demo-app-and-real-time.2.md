# fn-392-forest-landscape-demo-app-and-real-time.2 Build interactive WebGPU landscape.html demo app with live fly-through and free-fly controls

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Exposed sculpted valley terrain, specs, moods, height queries, and 26-second fly-through spline on `WebForestRenderer` (`web/forest.rs`, zero species names) and built the interactive WebGPU Valley Landscape demo app (`landscape.html`, `harness/landscape{,-hud,-tour}.{ts,tsx}`, `harness/landscape.css`) served at `http://127.0.0.1:5173/landscape.html`. Verified `--lib` (139/139), `conformance` (5/5), `forest` (8/8), `npm run build` + `artifact-budgets.mjs` (`telperion-render.wasm` +2.43%, `module.js` +2.40%), `typecheck`, `cargo fmt`, and headless browser smoke test.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test conformance, cargo test --profile ci -p telperion-render --test forest, npm run build && node scripts/artifact-budgets.mjs && npm run typecheck
- PRs: