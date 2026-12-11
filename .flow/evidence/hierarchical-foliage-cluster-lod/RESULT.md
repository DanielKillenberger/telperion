# Result: `hierarchical-foliage-cluster-lod`

- **Spec:** [hierarchical-foliage-cluster-lod.md](../../specs/hierarchical-foliage-cluster-lod.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 2 of 3)
- **Base commit:** `37df24f6d` (`origin/master`, after PR #177)
- **Date:** 2026-12-11

## Summary of Changes

1. **R1 — 4-level Morton-spatial foliage cluster hierarchy (`arena/cluster.rs`, `arena/foliage.rs`, `hero_pool.rs`, `foliage_select/`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Sorted every tree's resident `FoliageArena` placements and streamed `DetailFoliagePage` placements (+ `limbs` in lockstep) by exact 48-bit 3D Morton code (`morton3d_leaf`), and built compact 24-byte `ClusterNodeGpu` hierarchies bottom-up with fanout `K = 4` (`L0 = 1`, `L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster), zero impostor billboards, and zero species branches.
   - Computed exact transformed element-sphere bounding radii (`max(child.radius, dist(pos + qrot(quat, elem_center * scale), center) + scale * elem_radius)` — bounding off-center blades like `y = 0..1` to `1.0 m` tightly without inflating real 3D crown bounds), overlap- and orientation-driven projected-area scaling (`projected_scale_factor` at `L1` and `projected_parent_scale_factor` across constituent cross-child leaves at `L2`/`L3`: preserves exact summed area `4A`/`5A`/`17A` when constituent leaves are co-oriented and non-overlapping even if enclosing child spheres touch, and discounts smoothly via leaf-sphere overlap and Cauchy face-normal projection `|n_k · n_mean|` down to `count^(-1/6)` as 3D siblings pack and tilt), hemisphere-aligned mean orientation, and self-describing `parent_anchor` links (`parent_idx | CLUSTER_ANCHOR_BIT`).
   - Enforced monotonic effective screen-error gating in `forest_foliage_select.wgsl` (`eff_err(child) = min(raw_err(child), eff_err(parent) - (split_hi - split_lo))`) with `CLUSTER_SPLIT_LO_PX = 2.8`, `CLUSTER_SPLIT_HI_PX = 5.6`, guaranteeing an exact single-level partition (`L3 -> L2 -> L1 -> L0`), zero premature child splits while an ancestor is still morphing, and continuous `split_t = 0` handoff at every level transition.
   - Replaced flat golden-stride `1/sqrt(k)` leaf inflation with C1-smooth parent→child spatial morphing (`child_pos = mix(parent_pos, own_pos, split_t)`, anchor `sqrt(mix(p_s^2, own_s^2, split_t^2))`, siblings `own_s * split_t`), interpolating both anchor `geom_scale` (for smooth `ElementBucket` error evaluation) and hierarchical wind leaf-hinge quaternions from parent to anchor across `split_t`.
   - Packed selector scratch `leaf_meta` into 4 bytes (`u32`) and sized `out_packed` from a proven conservative mathematical upper bound over a CPU-only 16-bin cluster radius histogram chained through `eff_err` (`LO`, `LO + band_w`, `LO + 2 * band_w`) at the selected page's foliage AABB (`meta.reference` for `DetailFoliagePage`, `tree.leaf_reference` for `FoliageArena`) exact minimum depth along `forward` computed in the shader's `f32` world coordinate representation (`tree_pos_f32`, `base_cfg.eye`, `base_cfg.forward`) minus an `f32` ULP margin (`max_coord * f32::EPSILON * 4.0`) — zero frustum-overlap or centre-depth discount, direct allocation without redundant 1.25× double-headroom, and coarsest reflection passes (`force_coarsest == true`) staying on `DetailFoliagePage` with `t_hero = 0.0` so reflected Hero trees draw area-conserved `Base (30%)` with exact per-limb wind IDs without expanding `Extra (70%)` into mirror VRAM. Guarantees zero frame-0 clipping even on frustum-straddling crown-only close views, large world coordinates (`x = 16,777,217`), and streamed detail crowns extending closer than base bounds (verified against unclamped `global_cursor[0]` GPU demand) while keeping 1,024-tree valley VRAM at `1,198.56 MiB <= 1,200 MiB`.
   - Built streamed `DetailFoliagePage` Base (`0..base_count`) + Extra (`base_count..total`) hierarchies from the tree's actual `FoliageArena` `resident_count` (preserving unequal coarse-to-full splits such as `20% -> 100%`), gated `t_hero = if force_coarsest { 0.0 } else { raw_t.min(detail_blend) }`, matched `comp_base` bitwise to `1.0 / base_share.sqrt()` at `t_hero = 0`, and derived leaf shading/hinge seeds from packed leaf words + `tree_id` (`forest_leaf_seed`), ensuring exact 0-pixel handoff on prewarm/detail install for both `30% -> 100%` and `20% -> 100%` trees at non-zero page offsets.
   - Switched `forest_pack.wgsl` shadow packing to a single duplicate-free, prefix-stable coprime golden-ratio bijection (`mul_mod_u32(i, perm_step, avail)`) over `1..=avail` with Base+Extra job splitting.
2. **R2 — Continuous `ElementBucket` nested-section & disjoint-partner vertex geomorphing (`arena/morph.rs`, `arena/foliage.rs`, `batch.rs`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Built exact section-coherent per-level `MorphTarget` collapse tables (`32` bytes/entry) applying `Element::anatomy.sections` collapse mappings per shifted leaflet component on nested levels, and area-conserving `cos/sin` disjoint-partner transitions (`cos^2 + sin^2 == 1`) with packed partner index slices (`disjoint_mask` -> `draw_slot.w`) when adjacent levels use disjoint vertex sets (e.g. `NorwaySpruce` far envelope ↔ coarse/mid needle sprays).
   - Capped each level's geomorph upper band edge at the next level's entry threshold independently of draw-level pruning (`total_levels` in `counts_c.z`, full `deviations` array uploaded) for every positive `d_self > 0` (`ratio = d_prev / d_self < morph_hi / morph_lo`) with explicit `band_hi > morph_lo` smoothstep interpolation in `forest_foliage_select.wgsl`, so exposing the next draw level never snaps an instance on `chosen` and even ultra-close (`[0.1000001, 0.10, 0.0]`) or sub-`1e-6` (`[9e-7, 8e-7, 0.0]`) ladders morph cleanly to `lod_morph = 0` before switching to `chosen + 1` at `lod_morph = 1`.
   - Verified exact surviving triangle-set equality at **both** `lod_morph = 0.0` and `lod_morph = 1.0` across **all 8 shipped presets** (including `NorwaySpruce`, zero skips) plus noncoplanar twisted strips.
   - Bound `morph_targets` at `@group(3) @binding(3)` and `draw_slot: vec4<u32>(start, level, vertex_count, disjoint_flag)` at `@group(3) @binding(2)`; evaluated continuous `lod_morph ∈ [0, 1]` over `[0.35 px, 0.70 px]` (`GEOMORPH_LO_PX`..`GEOMORPH_HI_PX`).

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | Child 1 (`d92813b61` / `37df24f6d`) | Child 2 (`b3c7fb880`) | Delta |
|---|---|---:|---:|---:|
| Calm prefix sweep | `mad_p95` | 0.3553 | **0.1757** | **-50.5%** |
| Calm prefix sweep | `mad_max` | 0.4450 (master) | **0.1835** | **-58.8%** |
| Calm prefix sweep | `jump_p95` | 0.00561 | **0.00240** | **-57.2%** |
| Windy `Mid → Hero` handoff | `max_mad` | 1.3764 | **1.1790** | **-14.3%** |
| Windy `Mid → Hero` handoff | `max_jump` | 0.01997 | **0.01566** | **-21.6%** |
| Windy 120-step `Far → Mid → Hero` approach | `mean` | 3.6535 | **3.5042** | **-4.1%** |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.3619 | **12.9932** | **-2.8%** |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.0346 | **14.9729** | **-0.4%** |
| Async streaming move-then-stop | `max_stop_mad / jump` | 0.0000 / 0.00000 | **0.0000 / 0.00000** | Held exact |

Every `p95` and `max` delta metric across all four continuity suites improves over Child 1.

## 1,024-Tree Valley Performance & VRAM (`1920×1080`, `forest_flythrough --keyframes`, measured on `b3c7fb880`)

- **Mean GPU across 8 1080p keyframes:** **`13.91 ms` (`71.9 FPS`)** vs Child 1's `14.42 ms` (`69.3 FPS`) — **-3.5% GPU time (+2.6 FPS)**, well inside the `<= 15.5 ms` (`>= 64 FPS`) target.
- **Peak GPU VRAM:** **`1,198.56 MiB`** (within the `<= 1,200 MiB` ceiling: `wood=391.24`, `foliage=468.17` (`resident=342.32`, `selector=100.49`), `hero_pool=271.20`, `terrain=53.26`, `undergrowth=4.08`, `post=9.89`, `gpu_table=0.71`).

| Keyframe | `t` (s) | H / M / F / C | Draws | Child 1 GPU ms | Child 2 GPU ms (`veg+sel+shd+srf`) | Delta |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 70 | 8.478 | **6.969** (`5.83+0.04+1.10+0.00`) | **-17.8%** |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 88 | 9.462 | **7.853** (`6.66+0.03+1.16+0.00`) | **-17.0%** |
| 2 | 8.0 | 16 / 94 / 279 / 636 | 85 | 18.898 | **17.956** (`12.59+1.46+2.38+1.53`) | **-5.0%** |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 111 | 18.367 | **17.555** (`14.89+0.05+2.61+0.00`) | **-4.4%** |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 118 | 16.843 | **16.955** (`11.43+1.42+2.60+1.51`) | +0.7% |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 127 | 15.045 | **13.180** (`10.53+0.05+2.59+0.00`) | **-12.4%** |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 119 | 17.213 | 19.851 (`15.01+1.30+2.18+1.35`) | +15.3% |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 | **10.978** (`6.54+1.07+2.50+0.86`) | **-0.7%** |

## 1,024-Tree Browser Flythrough Benchmark (`BENCH_DENSITY=1024 npm run bench:landscape`, measured on `b3c7fb880`)

Headless Vulkan Chromium (`1280×720`, 1,024 unique trees, full 26 s tour; MergeFoundry's built-in session browser reported `webgpu found no adapters` on this host, so headless Vulkan Chromium was used):

| Metric | Child 1 (`37df24f6d`) | Child 2 (`b3c7fb880`) | Delta |
|---|---:|---:|---:|
| Effective FPS | 55.0 FPS | **58.4 FPS** | **+3.4 FPS** |
| Skipped frames | 107 / 1,317 (8.12%) | **25 / 1,537 (1.63%)** | **-79.9% skip rate** |
| `presentedDtMs` (`p50 / p95 / p99`) | `16.7 / 33.3 / 33.4 ms` | **`16.7 / 16.8 / 33.3 ms`** | **p95 locked at 60 FPS** |
| Hitches `> 50 ms` | 15 | **4** | **-73.3%** |
| Wide Aerial (`0–8s`) FPS / Skips | 59.5 FPS / 3 skips | **59.9 FPS / 1 skip** | `p99 = 16.8 ms` |
| Ridge Descent (`8–16s`) FPS / Skips | 48.5 FPS / 91 skips | **57.6 FPS / 16 skips** | **-82.4% skips, +9.1 FPS** |
| Creekside (`16–24s`) FPS / Skips | 58.3 FPS / 11 skips | **57.3 FPS / 8 skips** | **-27.3% skips, `p95 = 16.8 ms`** |
| Crane Finale (`24–26s`) FPS / Skips | 59.1 FPS / 2 skips | **60.0 FPS / 0 skips** | **`max = 16.8 ms`** |
| Peak VRAM (browser MB / MiB) | 1,084 MB (1,034 MiB) | 1,285.6 MB (1,226.0 MiB) | Native 1080p: `1,198.56 MiB` |

Remaining browser micro-stutters (`18` `hero_decode_build` events, `16` `gpu_backpressure` frames across the 1,537-frame tour) come from main-thread `HeroSlot::build` Morton-clustering and packing ~100k Hero leaves during upload; off-thread worker Hero pre-packing is cleanly scoped as follow-up work.

## Live Browser Streaming QA & Visual Inspection

- `npm run test:landscape` (headless Vulkan Chromium, density 256): **PASS** (`0` console/page errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
- Visually inspected all 8 1080p valley keyframes captured on `b3c7fb880` (`raw/keyframes-r5/keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`; subsequent commits only updated edge-case `meta.reference` depth bounds, `total_levels` morph-band capping, `f32` draw-level reachability, and pre-readback `reported_fallback` count): distant spruce/oak ridge silhouettes stay full and crisp with zero giant-leaf blobs, close-up oak/beech/birch/spruce foliage morphs cleanly with zero spruce needle holes or NaN quads, and planar creek reflections + shadows remain sharp.

## Unit, GPU, Shader & Gate Verification

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- compile_size tint_rules tint_mix forest::`: **95 passed, 0 failed** (including exact 8-preset & noncoplanar geomorph triangle-set equality with zero skips on `NorwaySpruce`, closely spaced `[0.10, 0.08, 0.0]`, ultra-close `[0.1000001, 0.10, 0.0]`, sub-`1e-6` `[9e-7, 8e-7, 0.0]`, and draw-pruned `n_levels=2 -> 3` invariant disjoint geomorph handoffs, off-center `y = 0..1` blade & sparse cluster radius, exact summed area preservation across `L1` (`4A`), `L2` (`5A`), and `L3` (`17A`) for separated non-overlapping face-on leaves plus `4^(2/3)A` for coincident leaves, monotonic effective cluster error partition, duplicate-free `coprime_golden_step` bijection, windy cluster split visual continuity, frame-0 `100k+` normal / frustum-straddling / large-coordinate (`x = 16,777,217`) / closer-detail-page (`meta.reference`) output sizing verified against unclamped `global_cursor[0]` GPU demand, reflected Hero per-limb wind preservation under `force_coarsest`, and 0-pixel prewarm `DetailFoliagePage` install for both `30% -> 100%` and `20% -> 100%` at non-zero page offset).
- `cargo test --profile ci -p telperion-render --test conformance --test thinning --test wind_motion --test forest_continuity`: **12 passed, 0 failed**.
- `npm run render:build && npm run build && node scripts/artifact-budgets.mjs`: **PASS** (`dist/telperion.wasm: 933,690 B` < `1,338,000 B` ceiling).
- **Codex review:** `<verdict>SHIP</verdict>` on `16303e797c11dc7611bcdb9fdb9240e4d5fa3d0f` (`by=gpt-6.2-sol`); all blockers `S1`–`S10`, `S13`, `S14` closed (`S11`/`S12` non-blocking nits; `S15` table label fixed in this `.flow/`-only commit).
- **Local gate (`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`):** **`gate: green`** on `16303e797` (`720/720` Rust tests in `rust-render` + `rust-jev` in `109 s` vs `1,560 s` budget; `rust-core` + `rust-wasm` green receipts; `27/27` node test files / `215/215` tests + `tsc --noEmit`; `package` ceilings green).
- **Live browser QA (`npm run test:landscape` on `16303e797`):** **PASS** (`0` errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
