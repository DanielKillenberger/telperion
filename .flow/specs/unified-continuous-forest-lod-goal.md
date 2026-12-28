---
id: unified-continuous-forest-lod-goal
title: Unified continuous forest LOD with zero HeroPool cliff and hierarchical foliage
kind: goal
after: [continuous-view-evaluated-forest-foliage]
---

## Goal

Eliminate structural and granular LOD pop-in across Telperion's 1,024-unique-tree forest (`landscape.html` and native `ForestRenderer`) by replacing the two-world `Mid ↔ Hero` split (`~2,088 MiB` 4-slot `HeroPool` + Bayer screen-door tree swaps) with one unified view-evaluated GPU streaming pipeline for wood, foliage, and wind, upgrading flat random-rank foliage thinning to a spatially coherent hierarchical cluster LOD with nested element geomorphing, and making forest shadows continuous — while cutting VRAM well below `2,635 MiB` and sustaining real-time `60+ FPS` (`<= 15.5 ms` mean GPU at 1080p60).

## Acceptance Criteria

- **G1 (One unified streaming GPU forest pipeline — zero `Mid ↔ Hero` cliff):** Close-up wood (`< 14 mm` twigs + fluted trunk lobes), close-up foliage (`30% → 100%`), and hierarchical `WindSolver` poses stream directly into the shared view-evaluated forest arenas (`ForestCurveArena`, `FoliageArena`, `ForestFoliageSelector`, `ForestWindPool`), deleting `HeroPool`'s monolithic per-slot `CurveGpu` (~`520 MiB/slot`) and `Mid ↔ Hero` Bayer tree swaps, recovering `>= 1 GiB` of valley VRAM, and supporting `>= 16` concurrent full-detail trees with smooth wood sub-pixel fade-in.
- **G2 (Spatially coherent hierarchical foliage LOD & nested element geomorphing):** Flat golden-stride `1/sqrt(k)` leaf inflation is replaced by a Morton-spatial leaf cluster hierarchy whose parent clusters smoothly split into their local child leaves, paired with continuous vertex geomorphing across nested `ElementBucket` levels (`levels.rs`), removing granular shoot-level snaps and random-rank canopy bubbling.
- **G3 (Continuous forest shadows & 1,024-tree 1080p60 proof):** Discrete shadow foliage stride and wood caster tier jumps are replaced by continuous distance-weighted shadow LOD; 8-tree temporal continuity measurably improves over PR #176 across `Far → Close`; 1,024-tree 1080p60 fly-through sustains `<= 15.5 ms` mean GPU (`>= 64 FPS`), reduced VRAM, clean visual inspection across stills, Codex `SHIP`, and `python3 scripts/gate.py --device` and GitHub's Tests run green.

## Boundaries

- Zero impostor billboards, zero archetype cloning, zero species/anatomy branches in `telperion-render` or `.wgsl` shaders (`STRATEGY.md`).
- Single-tree `Renderer` (`crates/telperion-render/src/lib.rs`, `curve.rs`, `foliage.rs`) and `telperion-core` botanical growth laws stay intact.
- Flat-ground `set_terrain(None)` mode, planar creek reflections, and flowering `organ` support stay intact.
- No artificial tree, leaf, or segment limits (`generation_limit_guard` stays green).

## Children

1. `unified-streaming-forest-detail-arenas` — Unify streaming fine wood (`< 14 mm` twigs + trunk fluting), streaming `100%` foliage, smooth wood sub-pixel fade-in, and shared `ForestWindPool` into the shared forest arenas, deleting `HeroPool`'s `~2 GiB` per-slot `CurveGpu`/`Foliage` split and `Mid ↔ Hero` Bayer swaps.
2. `hierarchical-foliage-cluster-lod` (`after: [unified-streaming-forest-detail-arenas]`) — Morton-spatial leaf cluster hierarchy with smooth parent-to-child splitting and continuous `ElementBucket` nested-section vertex geomorphing.
3. `continuous-shadow-and-valley-proof` (`after: [hierarchical-foliage-cluster-lod]`) — Continuous distance-weighted forest shadow LOD (wood + foliage) and full 1,024-tree 1080p60 showcase, browser `landscape.html`, and continuity proof.

## Goal log

- 2026-12-11: Merged PR #176 (`1877f9725`) onto `master`. Owner approved Path B architecture (port trunk fluting into `ForestCurveArena` and delete `HeroPool` wood completely; Morton-spatial cluster hierarchy + `ElementBucket` geomorphing; start immediately on Child 1 `unified-streaming-forest-detail-arenas`).
- 2026-12-11: Built and gate-verified Child 1 (`unified-streaming-forest-detail-arenas`, merged as PR #177 -> `37df24f6d`). Valley 1,024-tree VRAM dropped from `2,634.71 MiB` (4 Heroes) to `979.37 MiB` (16 concurrent full-detail trees with O(1)-slot incremental uploads, `-1.62 GiB` / `-62.8%`), 1,560-frame 1080p60 `--video` ran at `14.85 ms` mean GPU (`67 FPS`), camera-invariant valley CSM shadows eliminated flicker, and `npm run bench:landscape` established the 1,024-tree browser baseline (`55.0 FPS`, `107` skips).
- 2026-12-11: Built Child 2 (`hierarchical-foliage-cluster-lod`): 4-level Morton-spatial leaf cluster hierarchy (`K = 4`, `L0..L3`, 24-byte `ClusterNodeGpu`, exact transformed element-sphere bounding radius, overlap- and Cauchy-normal-driven projected-area scaling preserving exact `4A`/`5A`/`17A` across `L1`/`L2`/`L3` for non-overlapping face-on leaves, monotonic effective screen-error gating, C1-smooth parent→child morphing with interpolated anchor `geom_scale` and hierarchical wind hinge poses, proven conservative 16-bin `eff_err`-chained frame-0 output sizing in shader `f32` space with ULP margin verified against unclamped GPU demand on frustum-straddling and large-coordinate `x = 16,777,217` views, resident-matched Base+Extra `detail_blend`-gated seamless Hero promotion preserving per-limb wind in creek reflections, duplicate-free coprime golden-ratio shadow bijection) + exact section-coherent & disjoint-partner `ElementBucket` vertex geomorphing (`0.35..0.70 px` with next-level upper-edge capping and explicit `band_hi > morph_lo` smoothstep for ultra-close ladders, exact endpoint equality verified across all 8 shipped presets including `NorwaySpruce`). On `b3c7fb880` (with subsequent edge-case depth/morph/fallback fixes verified by unit, integration, and full gate suites): 8-tree continuity beats Child 1 on every `p95`/`max` metric (`calm_prefix_sweep` `-50.5%`, `Mid→Hero` handoff `-14.3% / -21.6%`, windy `approach` `mean -4.1%`, `p95 -2.8%`, `max 14.9729 < 15.0346`, `async_streaming_move_stop` `0.0000`, prewarm `DetailFoliagePage` install `0` pixels for both `30%->100%` and `20%->100%`); 1,024-tree 1080p keyframes ran at `13.91 ms` mean GPU (`71.9 FPS`, `1,198.56 MiB` VRAM); 1,024-tree browser flythrough cut skipped frames by `-79.9%` (`107 -> 25`, `8.12% -> 1.63%`, `58.4 FPS`, `p95 = 16.8 ms`, Wide Aerial `1` skip, Ridge Descent `-82.4%` skips, Creekside `-27.3%` skips, Crane Finale `0` skips). Codex R8 returned `SHIP` on `16303e797` (`by=gpt-6.2-sol`), `scripts/gate.py` is green (`720/720` Rust render/jev + `215/215` node + `package` + `rust-core`/`rust-wasm` receipts), and `npm run test:landscape` passed on `16303e797`; opening PR for Child 2.
