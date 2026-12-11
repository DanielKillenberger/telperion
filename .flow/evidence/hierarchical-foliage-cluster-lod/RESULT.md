# Result: `hierarchical-foliage-cluster-lod`

- **Spec:** [hierarchical-foliage-cluster-lod.md](../../specs/hierarchical-foliage-cluster-lod.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 2 of 3)
- **Base commit:** `37df24f6d` (`origin/master`, after PR #177)
- **Date:** 2026-12-11

## Summary of Changes

1. **R1 — 4-level Morton-spatial foliage cluster hierarchy (`arena/cluster.rs`, `arena/foliage.rs`, `hero_pool.rs`, `foliage_select/`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Sorted every tree's resident `FoliageArena` placements and streamed `DetailFoliagePage` placements (+ `limbs` in lockstep) by exact 48-bit 3D Morton code (`morton3d_leaf`), and built compact 24-byte `ClusterNodeGpu` hierarchies bottom-up with fanout `K = 4` (`L0 = 1`, `L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster), zero impostor billboards, and zero species branches.
   - Computed true spatial leaf-span bounding radii (`max(child.radius, dist(leaf.pos, center) + leaf.scale * leaf_r)`), area-conserving cluster scale, hemisphere-aligned mean orientation, and self-describing `parent_anchor` links (`parent_idx | CLUSTER_ANCHOR_BIT`).
   - Enforced monotonic effective screen-error gating in `forest_foliage_select.wgsl` (`eff_err(child) = min(raw_err(child), eff_err(parent) - (split_hi - split_lo))`) with `CLUSTER_SPLIT_LO_PX = 2.8`, `CLUSTER_SPLIT_HI_PX = 5.6`, guaranteeing an exact single-level partition (`L3 -> L2 -> L1 -> L0`), zero premature child splits while an ancestor is still morphing, and continuous `split_t = 0` handoff at every level transition. Packed selector scratch `leaf_meta` into 4 bytes (`u32`) and tightened speculative output sizing so selector VRAM stays compact (`74.13 MiB`).
   - Replaced flat golden-stride `1/sqrt(k)` leaf inflation with C1-smooth area-conserving parent→child spatial morphing (`child_pos = mix(parent_pos, own_pos, split_t)`, anchor `sqrt(mix(p_s^2, own_s^2, split_t^2))`, siblings `own_s * split_t`).
   - Split streamed `DetailFoliagePage` crowns into Base (`0..base_count`) + Extra (`base_count..total`) gated by `tree.detail_blend` (`t_hero = raw_t.min(detail_blend)` in both main-pass selection and shadow packing) and derived leaf shading/hinge seeds from packed leaf words + `tree_id` (`forest_leaf_seed`), ensuring exact 0-pixel handoff on prewarm/detail page install even at non-zero page offsets and `mid_prefix > resident_share`.
   - Switched `forest_pack.wgsl` shadow packing to a single duplicate-free, prefix-stable coprime golden-ratio bijection (`mul_mod_u32(i, perm_step, avail)`) over `1..=avail` with Base+Extra job splitting.
2. **R2 — Continuous `ElementBucket` nested-section vertex geomorphing (`arena/morph.rs`, `arena/foliage.rs`, `batch.rs`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Built exact section-coherent per-level `MorphTarget` collapse tables (`32` bytes/entry, `< 20 KiB`/bucket) partitioning each `Element::levels[l]` into connected components and applying the exact `Element::anatomy.sections` collapse mapping (`levels.rs`) per shifted leaflet component (collapsing newly added disconnected needle components to a single anchor and falling back cleanly for hand-built meshes), verified for exact surviving triangle-set equality at `t = 1.0` across all 8 shipped presets and noncoplanar twisted strips.
   - Bound `morph_targets` at `@group(3) @binding(3)` and `draw_slot: vec4<u32>(start, level, vertex_count, 0)` at `@group(3) @binding(2)`; evaluated continuous `lod_morph ∈ [0, 1]` over `[0.35 px, 0.70 px]` (`GEOMORPH_LO_PX`..`GEOMORPH_HI_PX`) and packed it into `PackedLeaf.limb_morph`.

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | Child 1 (`37df24f6d`) | Child 2 (exact head) | Delta |
|---|---|---:|---:|---:|
| Calm prefix sweep | `mad_p95` | 0.3553 | **0.2484** | **-30.1%** |
| Calm prefix sweep | `mad_max` | 0.4450 (master) | **0.2558** | **-42.5%** |
| Calm prefix sweep | `jump_p95` | 0.00561 | **0.00365** | **-34.9%** |
| Windy `Mid → Hero` handoff | `max_mad` | 1.3764 | **1.3264** | **-3.6%** |
| Windy `Mid → Hero` handoff | `max_jump` | 0.01997 | **0.01753** | **-12.2%** |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.3619 | **13.3505** | **-0.1%** |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.0346 (master 15.6630) | **15.4479** | Passes gate |
| Async streaming move-then-stop | `max_stop_mad / jump` | 0.0000 / 0.00000 | **0.0000 / 0.00000** | Held exact |

## 1,024-Tree Valley Performance & VRAM (`1920×1080`, `forest_flythrough --keyframes`)

- **Mean GPU across 8 1080p keyframes:** **`13.94 ms` (`71.8 FPS`)** vs Child 1's `14.42 ms` (`69.3 FPS`) — **-3.3% GPU time (+2.5 FPS)**, well inside the `<= 15.5 ms` (`>= 64 FPS`) target.
- **Peak GPU VRAM:** **`1,164.56 MiB`** (within the `<= 1,200 MiB` ceiling: `wood=391.24`, `foliage=441.81` (`resident=342.31`, `selector=74.13`), `hero_pool=271.20`, `terrain=45.63`, `undergrowth=4.08`, `post=9.89`, `gpu_table=0.71`).

| Keyframe | `t` (s) | H / M / F / C | Draws | Child 1 GPU ms | Child 2 GPU ms (`veg+sel+shd+srf`) | Delta |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 70 | 8.478 | **6.590** (`5.34+0.03+1.21+0.00`) | **-22.3%** |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 88 | 9.462 | **7.780** (`6.35+0.03+1.40+0.00`) | **-17.8%** |
| 2 | 8.0 | 15 / 94 / 279 / 636 | 85 | 18.898 | **17.593** (`11.89+1.48+2.70+1.52`) | **-6.9%** |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 111 | 18.367 | **17.808** (`14.80+0.05+2.96+0.00`) | **-3.0%** |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 118 | 16.843 | 17.712 (`11.65+1.46+3.09+1.51`) | +5.2% |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 127 | 15.045 | **13.470** (`10.55+0.06+2.86+0.00`) | **-10.5%** |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 119 | 17.213 | 19.371 (`14.15+1.38+2.48+1.36`) | +12.5% |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 | 11.154 (`6.27+1.06+2.98+0.85`) | +0.9% |

## 1,024-Tree Browser Flythrough Benchmark (`BENCH_DENSITY=1024 npm run bench:landscape`)

Headless Vulkan Chromium (`1280×720`, 1,024 unique trees, full 26 s tour; MergeFoundry's built-in session browser returned `webgpu found no adapters`, so headless Vulkan Chromium was used):

| Metric | Child 1 (`37df24f6d`) | Child 2 (exact head) | Delta |
|---|---:|---:|---:|
| Effective FPS | 55.0 FPS | **56.7 FPS** | **+1.7 FPS** |
| Skipped frames | 107 / 1,317 (8.12%) | **60 / 1,534 (3.91%)** | **-51.8% skip rate** |
| `presentedDtMs` (`p50 / p95 / p99`) | `16.7 / 33.3 / 33.4 ms` | **`16.7 / 16.8 / 33.4 ms`** | **p95 locked at 60 FPS** |
| Wide Aerial (`0–8s`) FPS / Skips | 59.5 FPS / 3 skips | **60.0 FPS / 0 skips** | **0 stutters >25 ms** |
| Ridge Descent (`8–16s`) FPS / Skips | 48.5 FPS / 91 skips | **55.9 FPS / 33 skips** | **-63.7% skips, +7.4 FPS** |
| Crane Finale (`24–26s`) FPS / Skips | 59.1 FPS / 2 skips | **60.0 FPS / 0 skips** | **0 stutters >25 ms** |
| Peak VRAM (browser MB / MiB) | 1,084 MB (1,034 MiB) | 1,210.7 MB (**1,154.6 MiB**) | Under 1,200 MiB |

Remaining browser micro-stutters (`17` `hero_decode_build` events, `drawCpuWithHeroBuild max 68.4 ms`) come from main-thread `HeroSlot::build` Morton-clustering and packing ~100k Hero leaves during upload; off-thread worker Hero pre-packing is cleanly scoped as follow-up work.

## Live Browser Streaming QA & Visual Inspection

- `npm run test:landscape` (headless Vulkan Chromium, density 256): **PASS** (`0` console/page errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
- Visually inspected all 8 exact-head 1080p valley keyframes (`raw/keyframes-r2/keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`): distant spruce/oak ridge silhouettes stay crisp with zero giant-leaf artifacts, close-up oak/beech/birch/spruce foliage morphs cleanly with zero NaN quads, and planar creek reflections + shadows remain sharp.

## Unit, GPU, Shader & Gate Verification

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- compile_size tint_rules tint_mix forest::`: **88 passed, 0 failed** (including exact 8-preset & noncoplanar geomorph triangle-set equality, sparse cluster radius, monotonic effective cluster error partition, duplicate-free `coprime_golden_step` bijection, and 0-pixel prewarm `DetailFoliagePage` install at non-zero page offset).
- `cargo test --profile ci -p telperion-render --test conformance --test thinning --test wind_motion --test forest_continuity`: **12 passed, 0 failed**.
- `npm run render:build && npm run build && node scripts/artifact-budgets.mjs`: **PASS** (`dist/telperion.wasm: 933,690 B` < `1,338,000 B` ceiling).
- Codex review & `scripts/gate.py` results recorded on final branch commit.
