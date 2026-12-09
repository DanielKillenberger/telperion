# fn-391-thousand-tree-unique-mixed-forest.4 Benchmark 1,024 unique trees (forest_thousand), inspect stills, review, and gate

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Completed 1,024-tree benchmark (`examples/forest_thousand.rs`), visual inspection of all 4 1280x720 stills, perf/VRAM optimization pass, and Codex Round 1 + Round 2 review (`SHIP`):
- 1080p RTX 3080 timings on 1,024 unique mature trees (46,305,642 leaves): `establishing-tiered` 3.897 ms (257 FPS), `establishing-wind` 4.430 ms (226 FPS), `wide-overview` 1.269 ms (788 FPS, 11 draws), `hero-closeup` 3.813 ms (262 FPS).
- Resident non-Hero arena VRAM: 170.55 MB (`wood_arena` 85.73 MB + `foliage_arena` 84.68 MB + `gpu_table` 0.14 MB = 166.6 KB/tree).
- Resolved all 5 Codex Round 1 findings (clamped packed/arena headroom to device limits, preserved caller TreeMesh in `add_tree`, Hero wide shadows use hierarchical `WindSolver` `StaticWood`, removed 20-bit `MAX_ARENA_TREE_ID` panic boundary, wired `horizon_px` into Far->Horizon ramp).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits:
- Tests: cargo test --profile ci -p telperion-render --lib, cargo test --profile ci -p telperion-render --test forest, cargo test --profile ci -p telperion-render --test conformance, cargo run --profile ci -p telperion-render --example forest_thousand -- --no-stills, npm run build && node scripts/artifact-budgets.mjs && npm run typecheck
- PRs: