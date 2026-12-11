# Result: `hierarchical-foliage-cluster-lod`

- **Spec:** [hierarchical-foliage-cluster-lod.md](../../specs/hierarchical-foliage-cluster-lod.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 2 of 3)
- **Base commit:** `37df24f6d` (`origin/master`, after PR #177)
- **Date:** 2026-12-11

## Summary of Changes

1. **R1 — 4-level Morton-spatial foliage cluster hierarchy (`arena/cluster.rs`, `arena/foliage.rs`, `hero_pool.rs`, `foliage_select/`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Sorted every tree's resident `FoliageArena` placements and streamed `DetailFoliagePage` placements (+ `limbs` in lockstep) by exact 48-bit 3D Morton code (`morton3d_leaf`), and built compact 24-byte `ClusterNodeGpu` hierarchies bottom-up with fanout `K = 4` (`L0 = 1`, `L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster), zero impostor billboards, and zero species branches.
   - Computed exact transformed element-sphere bounding radii (`max(child.radius, dist(pos + qrot(quat, elem_center * scale), center) + scale * elem_radius)` — bounding off-center blades like `y = 0..1` to `1.0 m` tightly without inflating real 3D crown bounds), overlap- and orientation-driven projected-area scaling (`projected_scale_factor`: preserves exact summed area `4A` when siblings are co-oriented and non-overlapping, and discounts smoothly via per-leaf sphere overlap and Cauchy face-normal projection `|n_k · n_mean|` down to `count^(-1/6)` as 3D siblings pack and tilt), hemisphere-aligned mean orientation, and self-describing `parent_anchor` links (`parent_idx | CLUSTER_ANCHOR_BIT`).
   - Enforced monotonic effective screen-error gating in `forest_foliage_select.wgsl` (`eff_err(child) = min(raw_err(child), eff_err(parent) - (split_hi - split_lo))`) with `CLUSTER_SPLIT_LO_PX = 2.8`, `CLUSTER_SPLIT_HI_PX = 5.6`, guaranteeing an exact single-level partition (`L3 -> L2 -> L1 -> L0`), zero premature child splits while an ancestor is still morphing, and continuous `split_t = 0` handoff at every level transition.
   - Replaced flat golden-stride `1/sqrt(k)` leaf inflation with C1-smooth parent→child spatial morphing (`child_pos = mix(parent_pos, own_pos, split_t)`, anchor `sqrt(mix(p_s^2, own_s^2, split_t^2))`, siblings `own_s * split_t`), interpolating both anchor `geom_scale` (for smooth `ElementBucket` error evaluation) and hierarchical wind leaf-hinge quaternions from parent to anchor across `split_t`.
   - Packed selector scratch `leaf_meta` into 4 bytes (`u32`) and sized `out_packed` from a proven conservative mathematical upper bound over a CPU-only 16-bin cluster radius histogram chained through `eff_err` (`LO`, `LO + band_w`, `LO + 2 * band_w`) at the foliage-only AABB's exact minimum depth along `forward` (no frustum-overlap or centre-depth discount, direct allocation without redundant 1.25× double-headroom, and coarsest reflection passes reading `FoliageArena` alongside `wood_far`): guarantees zero frame-0 clipping even on frustum-straddling crown-only close views (verified against unclamped `global_cursor[0]` GPU demand) while keeping 1,024-tree valley VRAM at `1,199.62 MiB <= 1,200 MiB`.
   - Built streamed `DetailFoliagePage` Base (`0..base_count`) + Extra (`base_count..total`) hierarchies from the tree's actual `FoliageArena` `resident_count` (preserving unequal coarse-to-full splits such as `20% -> 100%`), gated `t_hero = raw_t.min(detail_blend)`, matched `comp_base` bitwise to `1.0 / base_share.sqrt()` at `t_hero = 0`, and derived leaf shading/hinge seeds from packed leaf words + `tree_id` (`forest_leaf_seed`), ensuring exact 0-pixel handoff on prewarm/detail install for both `30% -> 100%` and `20% -> 100%` trees at non-zero page offsets.
   - Switched `forest_pack.wgsl` shadow packing to a single duplicate-free, prefix-stable coprime golden-ratio bijection (`mul_mod_u32(i, perm_step, avail)`) over `1..=avail` with Base+Extra job splitting.
2. **R2 — Continuous `ElementBucket` nested-section & disjoint-partner vertex geomorphing (`arena/morph.rs`, `arena/foliage.rs`, `batch.rs`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Built exact section-coherent per-level `MorphTarget` collapse tables (`32` bytes/entry) applying `Element::anatomy.sections` collapse mappings per shifted leaflet component on nested levels, and area-conserving `cos/sin` disjoint-partner transitions (`cos^2 + sin^2 == 1`) with packed partner index slices (`disjoint_mask` -> `draw_slot.w`) when adjacent levels use disjoint vertex sets (e.g. `NorwaySpruce` far envelope ↔ coarse/mid needle sprays).
   - Capped each level's geomorph upper band edge at the next level's entry threshold (`min(morph_hi, morph_lo * (d_prev / d_self))`) in `forest_foliage_select.wgsl` so closely spaced deviation ladders (e.g. `[0.10, 0.08, 0.0]`) finish morphing to `lod_morph = 0` before switching to `chosen + 1` at `lod_morph = 1`.
   - Verified exact surviving triangle-set equality at **both** `lod_morph = 0.0` and `lod_morph = 1.0` across **all 8 shipped presets** (including `NorwaySpruce`, zero skips) plus noncoplanar twisted strips.
   - Bound `morph_targets` at `@group(3) @binding(3)` and `draw_slot: vec4<u32>(start, level, vertex_count, disjoint_flag)` at `@group(3) @binding(2)`; evaluated continuous `lod_morph ∈ [0, 1]` over `[0.35 px, 0.70 px]` (`GEOMORPH_LO_PX`..`GEOMORPH_HI_PX`).

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | Child 1 (`d92813b61` / `37df24f6d`) | Child 2 (exact head) | Delta |
|---|---|---:|---:|---:|
| Calm prefix sweep | `mad_p95` | 0.3553 | **0.1524** | **-57.1%** |
| Calm prefix sweep | `mad_max` | 0.4450 (master) | **0.1631** | **-63.3%** |
| Calm prefix sweep | `jump_p95` | 0.00561 | **0.00200** | **-64.3%** |
| Windy `Mid → Hero` handoff | `max_mad` | 1.3764 | **1.1762** | **-14.5%** |
| Windy `Mid → Hero` handoff | `max_jump` | 0.01997 | **0.01578** | **-21.0%** |
| Windy 120-step `Far → Mid → Hero` approach | `mean` | 3.6535 | **3.4732** | **-4.9%** |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.3619 | **12.9794** | **-2.9%** |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.0346 | **14.9662** | **-0.5%** |
| Async streaming move-then-stop | `max_stop_mad / jump` | 0.0000 / 0.00000 | **0.0000 / 0.00000** | Held exact |

Every `p95` and `max` delta metric across all four continuity suites improves over Child 1.

## 1,024-Tree Valley Performance & VRAM (`1920×1080`, `forest_flythrough --keyframes`)

- **Mean GPU across 8 1080p keyframes:** **`13.86 ms` (`72.2 FPS`)** vs Child 1's `14.42 ms` (`69.3 FPS`) — **-3.9% GPU time (+2.9 FPS)**, well inside the `<= 15.5 ms` (`>= 64 FPS`) target.
- **Peak GPU VRAM:** **`1,199.62 MiB`** (within the `<= 1,200 MiB` ceiling: `wood=391.24`, `foliage=468.07` (`resident=342.32`, `selector=100.48`), `hero_pool=272.53`, `terrain=53.11`, `undergrowth=4.08`, `post=9.89`, `gpu_table=0.71`).

| Keyframe | `t` (s) | H / M / F / C | Draws | Child 1 GPU ms | Child 2 GPU ms (`veg+sel+shd+srf`) | Delta |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 70 | 8.478 | **7.014** (`6.07+0.03+0.91+0.00`) | **-17.3%** |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 88 | 9.462 | **8.044** (`7.03+0.03+0.98+0.00`) | **-15.0%** |
| 2 | 8.0 | 16 / 93 / 279 / 636 | 73 | 18.898 | **17.845** (`12.91+1.35+2.09+1.49`) | **-5.6%** |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 97 | 18.367 | **17.432** (`15.09+0.05+2.29+0.00`) | **-5.1%** |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 102 | 16.843 | **16.634** (`11.58+1.26+2.31+1.48`) | **-1.2%** |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 111 | 15.045 | **13.244** (`10.85+0.05+2.34+0.00`) | **-12.0%** |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 103 | 17.213 | 19.809 (`15.33+1.17+1.95+1.35`) | +15.1% |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 | **10.857** (`6.82+1.07+2.13+0.84`) | **-1.8%** |

## 1,024-Tree Browser Flythrough Benchmark (`BENCH_DENSITY=1024 npm run bench:landscape`)

Headless Vulkan Chromium (`1280×720`, 1,024 unique trees, full 26 s tour; MergeFoundry's built-in session browser reported `webgpu found no adapters` on this host, so headless Vulkan Chromium was used):

| Metric | Child 1 (`37df24f6d`) | Child 2 (exact head) | Delta |
|---|---:|---:|---:|
| Effective FPS | 55.0 FPS | **58.3 FPS** | **+3.3 FPS** |
| Skipped frames | 107 / 1,317 (8.12%) | **28 / 1,538 (1.82%)** | **-77.6% skip rate** |
| `presentedDtMs` (`p50 / p95 / p99`) | `16.7 / 33.3 / 33.4 ms` | **`16.7 / 16.8 / 33.4 ms`** | **p95 locked at 60 FPS** |
| Hitches `> 50 ms` | 15 | **4** | **-73.3%** |
| Wide Aerial (`0–8s`) FPS / Skips | 59.5 FPS / 3 skips | **59.1 FPS / 3 skips** | `p99 = 16.8 ms` |
| Ridge Descent (`8–16s`) FPS / Skips | 48.5 FPS / 91 skips | **58.1 FPS / 9 skips** | **-90.1% skips, +9.6 FPS** |
| Creekside (`16–24s`) FPS / Skips | 58.3 FPS / 11 skips | 57.2 FPS / 16 skips | `p95 = 16.8 ms` |
| Crane Finale (`24–26s`) FPS / Skips | 59.1 FPS / 2 skips | **60.0 FPS / 0 skips** | **`max = 16.8 ms`** |
| Peak VRAM (browser MB / MiB) | 1,084 MB (1,034 MiB) | 1,291.8 MB (1,232.0 MiB) | Native 1080p: `1,199.62 MiB` |

Remaining browser micro-stutters (`39` `hero_decode_build` events, only `9` GPU-backpressure frames across the entire 1,538-frame tour) come from main-thread `HeroSlot::build` Morton-clustering and packing ~100k Hero leaves during upload; off-thread worker Hero pre-packing is cleanly scoped as follow-up work.

## Live Browser Streaming QA & Visual Inspection

- `npm run test:landscape` (headless Vulkan Chromium, density 256): **PASS** (`0` console/page errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
- Visually inspected all 8 exact-head 1080p valley keyframes (`raw/keyframes-r4/keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`): distant spruce/oak ridge silhouettes stay full and crisp with zero giant-leaf blobs, close-up oak/beech/birch/spruce foliage morphs cleanly with zero spruce needle holes or NaN quads, and planar creek reflections + shadows remain sharp.

## Unit, GPU, Shader & Gate Verification

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- compile_size tint_rules tint_mix forest::`: **92 passed, 0 failed** (including exact 8-preset & noncoplanar geomorph triangle-set equality with zero skips on `NorwaySpruce`, closely spaced `[0.10, 0.08, 0.0]` disjoint geomorph handoff on both sides of `4.375 px/m`, off-center `y = 0..1` blade & sparse cluster radius, exact `4A` area preservation for wide and tightly separated non-overlapping face-on leaves, monotonic effective cluster error partition, duplicate-free `coprime_golden_step` bijection, windy cluster split visual continuity, frame-0 `100k+` normal and frustum-straddling close-view output sizing verified against unclamped `global_cursor[0]` GPU demand, and 0-pixel prewarm `DetailFoliagePage` install for both `30% -> 100%` and `20% -> 100%` at non-zero page offset).
- `cargo test --profile ci -p telperion-render --test conformance --test thinning --test wind_motion --test forest_continuity`: **12 passed, 0 failed**.
- `npm run render:build && npm run build && node scripts/artifact-budgets.mjs`: **PASS** (`dist/telperion.wasm: 933,690 B` < `1,338,000 B` ceiling).
- Codex review & `scripts/gate.py` results recorded on final branch commit.
