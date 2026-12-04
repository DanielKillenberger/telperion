# fn-385-rung-2c-direct-grower-to-field-and-slim.4 Verify npm build, Wasm browser/dist tests, budgets, and workspace CI gate

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Pinned Transcendental across all 12 pipeline/grow modules for bit-identical native/Wasm parity on all 8 presets, regenerated presets.generated.ts and catalogue pages, updated test-dist OOM fixture for the 25x lower Wasm memory footprint, and passed all JS/Wasm/Rust gates (221/221 vitest, test:bindings, rust:test:wasm, test:dist, artifact-budgets, and 1,405/1,405 Rust CI workspace tests). Wrote RUNG2C-RESULTS.md.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 1edcd0dd1
- Tests: npm run build, node scripts/artifact-budgets.mjs, npm run typecheck, npx vitest run (221/221), npm run test:bindings, npm run rust:test:wasm, npm run test:dist (25/25), cargo test --profile ci --workspace --no-fail-fast (1405 passed, 0 failed)
- PRs: