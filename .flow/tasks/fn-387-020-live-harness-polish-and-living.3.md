---
satisfies: [R4]
---
# fn-387-020-live-harness-polish-and-living.3 Re-verify all 8 presets, visual stills, full CI gate, and Codex review

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Completed full 8-preset re-verification, cross-family Codex implementation review (`gpt-6-astra`, `VERDICT: SHIP`), and final CI/Wasm/GPU gates for `fn-387`:

- Resolved all Codex review findings across `35b388508`, `01e75c00a`, `c356daabe`, `73e10001a`, `a1cafef6a`, and `736f34a8a`:
  - Fallible OOM-safe allocations (`try_sag_tree`, `try_mark_main_stem`, `try_build_with_scratch`, `try_vec`, `collect_active_bearers`, exact rosette node capacity) and resumable `pending_creep` recovery on same-age `GrowthSession::grow_to` retries including at the horizon.
  - Zero-clone `GrowthSession::drawn` routed through shared `pipeline::from_tree` (exact `Curve`, `Instances`, and `Bounds` equality verified on oak, spruce, and date palm).
  - Continuous `section_roundness` blend, zero-activation-floor continuous `CarriedSpan.weight` evergreen ramp, aligned straight short sub-twigs, unified world-metre conifer fitting using exact `element.positions` Y-extent (scale-invariant 1x == 2x), and closest-node spring lateral anchoring with 1-to-1 distinct `CurveRun` verification.
  - Restored scale-invariant physical `macro_kept` band in `bark.wgsl` and updated baseline pins (`catalogue_identity.rs`, `catalogue/date-palm/pins.json`) and `bark_occlusion.rs` bole framing (`r * 3.0`, assertions unchanged).
- Verified all gates green:
  - `cargo test --profile ci --workspace --no-fail-fast`: all workspace crates green (`telperion-core`, `telperion-jev`, `telperion-render`, `telperion-space`, `telperion-wasm`, `boundary`, doc-tests); all 6 bark GPU contracts (`bark_depth`, `bark_distance`, `bark_occlusion`, `bark_plates`, `bark_resolution`, `bark_structure_colour`) pass.
  - `species_measure` (`norway-spruce` seeds `1, 7, 42`): 3/3 `pass`.
  - `npm run build` + `node scripts/artifact-budgets.mjs`: `telperion.wasm` 873,263 B (ceiling 1,338,000 B), `telperion-render.wasm` 1,890,044 B (ceiling 3,700,000 B), growth path 259,149 Brotli B.
  - `npm run test:bindings`: 10/10 pass; `npm run rust:test:wasm`: pass (`88 wood cells of 512`).
  - `vitest run harness/parity.test.ts harness/grow-in.test.ts src/browser/render.test.ts`: 18/18 pass (8/8 presets byte-identical native vs Wasm).
  - `node scripts/test-dist.mjs`: oak 125 ms / 13.0 MiB, beech 228 ms / 24.2 MiB, birch 156 ms / 19.6 MiB, spruce 356 ms / 47.2 MiB, `--refused` pass with clean recovery.
  - Cross-family Codex review (`gpt-6-astra`): `VERDICT: SHIP`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 35b388508, 01e75c00a, c356daabe, 73e10001a, a1cafef6a, 736f34a8a
- Tests: cargo test --profile ci --workspace --no-fail-fast, cargo test --profile ci -p telperion-render --test bark_depth --test bark_distance --test bark_occlusion --test bark_plates --test bark_resolution --test bark_structure_colour, ./target/ci/examples/species_measure --case spruce-1:norway-spruce:norway-spruce:1 --case spruce-7:norway-spruce:norway-spruce:7 --case spruce-42:norway-spruce:norway-spruce:42, npm run build && node scripts/artifact-budgets.mjs, npm run test:bindings && npm run rust:test:wasm, npx vitest run harness/parity.test.ts harness/grow-in.test.ts src/browser/render.test.ts, node scripts/test-dist.mjs --case oregon-white-oak 42 && --case european-beech 42 && --case silver-birch 42 && --case norway-spruce 42 && --refused, codex exec -s read-only (gpt-6-astra): VERDICT: SHIP
- PRs: