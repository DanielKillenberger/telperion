# fn-391-thousand-tree-unique-mixed-forest.2 Build paged WoodArena, FoliageArena, batched forest WGSL shaders, and LRU HeroPool

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Built Rung C shared GPU arenas, batched WGSL shaders, 1-cantilever far wind, LRU HeroPool, and per-level foliage depth prepass gating:
- `foliage.rs`: per-level depth prepass threshold (`<= 64` tris prepass, `> 64` single-pass `Depth::Surface`).
- `forest/arena.rs` + `arena/foliage.rs`: paged `WoodArena` and deduplicated `FoliageArena` under device limits with lazy `sync(&gpu)` and `RenderError::Oversize`.
- `forest/gpu_table.rs` + `gpu_table/wind.rs`: 112-B `ForestTreeGpu`, 256-B deduplicated `ForestMaterialGpu`, `ForestGpuTable`, and 1-cantilever `FarWindState`.
- `shaders/forest_{pack,wood,foliage,shadow}.wgsl` + `forest/batch*.rs`: WebGPU 1.0 batched compute packing + vegetation + shadow pipelines, zero anatomy words, passing `compile_size` and `conformance`.
- `forest/hero_pool.rs`: bounded LRU `HeroPool` supporting `Mesh` and `Recipe` promotion & eviction.
Verified `--lib` (124/124), `conformance` (5/5), `forest` (4/4), and `cargo fmt`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test conformance, cargo test --profile ci -p telperion-render --test forest
- PRs: