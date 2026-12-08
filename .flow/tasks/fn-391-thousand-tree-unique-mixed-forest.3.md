# fn-391-thousand-tree-unique-mixed-forest.3 Wire batched 1,024-tree ForestRenderer, 1-cantilever far wind, and scalable grove.html

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Wired ForestRenderer onto shared paged WoodArena, FoliageArena, ForestGpuTable, ForestBatch, 1-cantilever FarWindState, and LRU HeroPool, and added 8/64/256/1024 progressive forest scaling to WebForestRenderer and grove.html:
- `forest/tier.rs`: added `horizon_px` (40.0), `horizon_prefix` (0.02), `max_heroes` (8), `mid_prefix` (0.20), and `classify_planes`.
- `forest/{renderer,passes,tree,pack_cache,shadow_pack}.rs` + `passes/record.rs`: compact per-tree records, single-pass batched wood/foliage packing & drawing, LRU HeroPool promotion/eviction, `add_tree_recipe`, `gpu_bytes() -> ForestMemory`.
- `web/forest.rs` + `harness/grove*.{ts,tsx,css}`: added `gpuBytes()`, `setMaxHeroes()`, 8/64/256/1024 progressive builder, extent-scaled camera presets, and live VRAM readout.
- Verified `--lib` (125/125), `forest` (5/5), `conformance` (5/5), `forest_grove` (wide-tiered 0.604 ms / 11 draws, establishing-tiered 2.140 ms, establishing-wind 2.337 ms), `npm run build` + `artifact-budgets.mjs` (telperion-render.wasm 2.01 MB / 3.70 MB, module.js 57.6 KB / 63 KB), `typecheck`, and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test forest, cargo test --profile ci -p telperion-render --test conformance, npm run build && node scripts/artifact-budgets.mjs && npm run typecheck
- PRs: