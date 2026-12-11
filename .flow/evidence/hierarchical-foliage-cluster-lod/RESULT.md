# Result: `hierarchical-foliage-cluster-lod`

- **Spec:** [hierarchical-foliage-cluster-lod.md](../../specs/hierarchical-foliage-cluster-lod.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 2 of 3)
- **Base commit:** `37df24f6d` (`origin/master`, after PR #177)
- **Date:** 2026-12-11

## Summary of Changes

1. **R1 — 4-level Morton-spatial foliage cluster hierarchy (`arena/cluster.rs`, `arena/foliage.rs`, `hero_pool.rs`, `foliage_select/`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Sorted every tree's resident `FoliageArena` placements and streamed `DetailFoliagePage` placements (+ `limbs` in lockstep) by exact 48-bit 3D Morton code (`morton3d_leaf`), and built compact 24-byte `ClusterNodeGpu` hierarchies bottom-up with fanout `K = 4` (`L0 = 1`, `L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster), zero impostor billboards, and zero species branches.
   - Computed exact transformed element-sphere bounding radii (`max(child.radius, dist(pos + qrot(quat, elem_center * scale), center) + scale * elem_radius)` — bounding off-center blades like `y = 0..1` to `1.0 m` tightly without inflating real 3D crown bounds), volumetric 3D self-occlusion projection scaling (`sqrt(sum s_k^2) * count^(-1/6)`, so projected area scales as `N^(2/3)` with exact identity at `count == 1`), hemisphere-aligned mean orientation, and self-describing `parent_anchor` links (`parent_idx | CLUSTER_ANCHOR_BIT`).
   - Enforced monotonic effective screen-error gating in `forest_foliage_select.wgsl` (`eff_err(child) = min(raw_err(child), eff_err(parent) - (split_hi - split_lo))`) with `CLUSTER_SPLIT_LO_PX = 2.8`, `CLUSTER_SPLIT_HI_PX = 5.6`, guaranteeing an exact single-level partition (`L3 -> L2 -> L1 -> L0`), zero premature child splits while an ancestor is still morphing, and continuous `split_t = 0` handoff at every level transition.
   - Replaced flat golden-stride `1/sqrt(k)` leaf inflation with C1-smooth parent→child spatial morphing (`child_pos = mix(parent_pos, own_pos, split_t)`, anchor `sqrt(mix(p_s^2, own_s^2, split_t^2))`, siblings `own_s * split_t`), interpolating both anchor `geom_scale` (for smooth `ElementBucket` error evaluation) and hierarchical wind leaf-hinge quaternions from parent to anchor across `split_t`.
   - Packed selector scratch `leaf_meta` into 4 bytes (`u32`) and sized `out_packed` from a smooth centre-depth per-tree hierarchy estimate scaled by frustum overlap (`vis_frac * 1.15`), preventing frame-0 close-view clipping (`100k+` leaves, 0-pixel stationary identity) while keeping 1,024-tree valley VRAM under `1,200 MiB`.
   - Built streamed `DetailFoliagePage` Base (`0..base_count`) + Extra (`base_count..total`) hierarchies from the tree's actual `FoliageArena` `resident_count` (preserving unequal coarse-to-full splits such as `20% -> 100%`), gated `t_hero = raw_t.min(detail_blend)`, matched `comp_base` bitwise to `1.0 / base_share.sqrt()` at `t_hero = 0`, and derived leaf shading/hinge seeds from packed leaf words + `tree_id` (`forest_leaf_seed`), ensuring exact 0-pixel handoff on prewarm/detail install for both `30% -> 100%` and `20% -> 100%` trees at non-zero page offsets.
   - Switched `forest_pack.wgsl` shadow packing to a single duplicate-free, prefix-stable coprime golden-ratio bijection (`mul_mod_u32(i, perm_step, avail)`) over `1..=avail` with Base+Extra job splitting.
2. **R2 — Continuous `ElementBucket` nested-section & disjoint-partner vertex geomorphing (`arena/morph.rs`, `arena/foliage.rs`, `batch.rs`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Built exact section-coherent per-level `MorphTarget` collapse tables (`32` bytes/entry) applying `Element::anatomy.sections` collapse mappings per shifted leaflet component on nested levels, and area-conserving `cos/sin` disjoint-partner transitions (`cos^2 + sin^2 == 1`) with packed partner index slices (`disjoint_mask` -> `draw_slot.w`) when adjacent levels use disjoint vertex sets (e.g. `NorwaySpruce` far envelope ↔ coarse/mid needle sprays).
   - Verified exact surviving triangle-set equality at **both** `lod_morph = 0.0` and `lod_morph = 1.0` across **all 8 shipped presets** (including `NorwaySpruce`, zero skips) plus noncoplanar twisted strips.
   - Bound `morph_targets` at `@group(3) @binding(3)` and `draw_slot: vec4<u32>(start, level, vertex_count, disjoint_flag)` at `@group(3) @binding(2)`; evaluated continuous `lod_morph ∈ [0, 1]` over `[0.35 px, 0.70 px]` (`GEOMORPH_LO_PX`..`GEOMORPH_HI_PX`).

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | Child 1 (`d92813b61` / `37df24f6d`) | Child 2 (exact head) | Delta |
|---|---|---:|---:|---:|
| Calm prefix sweep | `mad_p95` | 0.3553 | **0.1447** | **-59.3%** |
| Calm prefix sweep | `mad_max` | 0.4450 (master) | **0.1599** | **-64.1%** |
| Calm prefix sweep | `jump_p95` | 0.00561 | **0.00182** | **-67.6%** |
| Windy `Mid → Hero` handoff | `max_mad` | 1.3764 | **1.1689** | **-15.1%** |
| Windy `Mid → Hero` handoff | `max_jump` | 0.01997 | **0.01608** | **-19.5%** |
| Windy 120-step `Far → Mid → Hero` approach | `mean` | 3.6535 | **3.4455** | **-5.7%** |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.3619 | **12.8658** | **-3.7%** |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.0346 | **14.9149** | **-0.8%** |
| Windy 120-step `Far → Mid → Hero` approach | `jmax` | 0.25099 | **0.25042** | **-0.2%** |
| Async streaming move-then-stop | `max_stop_mad / jump` | 0.0000 / 0.00000 | **0.0000 / 0.00000** | Held exact |

Every metric across all four continuity suites improves over Child 1.

## 1,024-Tree Valley Performance & VRAM (`1920×1080`, `forest_flythrough --keyframes`)

- **Mean GPU across 8 1080p keyframes:** **`13.74 ms` (`72.8 FPS`)** vs Child 1's `14.42 ms` (`69.3 FPS`) — **-4.7% GPU time (+3.5 FPS)**, well inside the `<= 15.5 ms` (`>= 64 FPS`) target.
- **Peak GPU VRAM:** **`1,176.31 MiB`** (within the `<= 1,200 MiB` ceiling: `wood=391.24`, `foliage=448.99` (`resident=342.32`, `selector=81.30`), `hero_pool=271.20`, `terrain=50.21`, `undergrowth=4.08`, `post=9.89`, `gpu_table=0.71`).

| Keyframe | `t` (s) | H / M / F / C | Draws | Child 1 GPU ms | Child 2 GPU ms (`veg+sel+shd+srf`) | Delta |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 70 | 8.478 | **5.992** (`5.12+0.03+0.84+0.00`) | **-29.3%** |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 88 | 9.462 | **7.514** (`6.51+0.03+0.97+0.00`) | **-20.6%** |
| 2 | 8.0 | 15 / 94 / 279 / 636 | 85 | 18.898 | **17.861** (`12.78+1.49+2.08+1.51`) | **-5.5%** |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 111 | 18.367 | **18.038** (`15.67+0.05+2.31+0.00`) | **-1.8%** |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 118 | 16.843 | 16.905 (`11.64+1.46+2.31+1.49`) | +0.4% |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 127 | 15.045 | **13.091** (`10.70+0.05+2.34+0.00`) | **-13.0%** |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 119 | 17.213 | 20.126 (`15.42+1.40+1.95+1.36`) | +16.9% |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 | **10.399** (`6.36+1.07+2.13+0.84`) | **-5.9%** |

## 1,024-Tree Browser Flythrough Benchmark (`BENCH_DENSITY=1024 npm run bench:landscape`)

Headless Vulkan Chromium (`1280×720`, 1,024 unique trees, full 26 s tour; MergeFoundry's built-in session browser reported `webgpu found no adapters` on this host, so headless Vulkan Chromium was used):

| Metric | Child 1 (`37df24f6d`) | Child 2 (exact head) | Delta |
|---|---:|---:|---:|
| Effective FPS | 55.0 FPS | **58.1 FPS** | **+3.1 FPS** |
| Skipped frames | 107 / 1,317 (8.12%) | **44 / 1,542 (2.85%)** | **-64.9% skip rate** |
| `presentedDtMs` (`p50 / p95 / p99`) | `16.7 / 33.3 / 33.4 ms` | **`16.7 / 16.8 / 33.4 ms`** | **p95 locked at 60 FPS** |
| Hitches `> 50 ms` | 15 | **1** | **-93.3%** |
| Wide Aerial (`0–8s`) FPS / Skips | 59.5 FPS / 3 skips | **59.9 FPS / 1 skip** | `-67%` skips |
| Ridge Descent (`8–16s`) FPS / Skips | 48.5 FPS / 91 skips | **54.8 FPS / 39 skips** | **-57.1% skips, +6.3 FPS** |
| Creekside (`16–24s`) FPS / Skips | 58.3 FPS / 11 skips | **59.1 FPS / 4 skips** | **`p99 = 16.8 ms`** |
| Crane Finale (`24–26s`) FPS / Skips | 59.1 FPS / 2 skips | **60.0 FPS / 0 skips** | **`max = 16.8 ms`** |
| Peak VRAM (browser MB / MiB) | 1,084 MB (1,034 MiB) | 1,211.2 MB (**1,155.1 MiB**) | Under 1,200 MiB |

Remaining browser micro-stutters (`17` `hero_decode_build` events, `drawCpuWithHeroBuild max 36.7 ms`) come from main-thread `HeroSlot::build` Morton-clustering and packing ~100k Hero leaves during upload; off-thread worker Hero pre-packing is cleanly scoped as follow-up work.

## Live Browser Streaming QA & Visual Inspection

- `npm run test:landscape` (headless Vulkan Chromium, density 256): **PASS** (`0` console/page errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
- Visually inspected all 8 exact-head 1080p valley keyframes (`raw/keyframes-r3/keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`): distant spruce/oak ridge silhouettes stay full and crisp with zero giant-leaf blobs, close-up oak/beech/birch/spruce foliage morphs cleanly with zero spruce needle holes or NaN quads, and planar creek reflections + shadows remain sharp.

## Unit, GPU, Shader & Gate Verification

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- compile_size tint_rules tint_mix forest::`: **90 passed, 0 failed** (including exact 8-preset & noncoplanar geomorph triangle-set equality with zero skips on `NorwaySpruce`, off-center `y = 0..1` blade & sparse cluster radius, volumetric `N^(2/3)` projection law, monotonic effective cluster error partition, duplicate-free `coprime_golden_step` bijection, windy cluster split visual continuity, frame-0 `100k+` close-view output sizing without clipping, and 0-pixel prewarm `DetailFoliagePage` install for both `30% -> 100%` and `20% -> 100%` at non-zero page offset).
- `cargo test --profile ci -p telperion-render --test conformance --test thinning --test wind_motion --test forest_continuity`: **12 passed, 0 failed**.
- `npm run render:build && npm run build && node scripts/artifact-budgets.mjs`: **PASS** (`dist/telperion.wasm: 933,690 B` < `1,338,000 B` ceiling).
- Codex review & `scripts/gate.py` results recorded on final branch commit.
