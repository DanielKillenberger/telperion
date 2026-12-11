# Result: `hierarchical-foliage-cluster-lod`

- **Spec:** [hierarchical-foliage-cluster-lod.md](../../specs/hierarchical-foliage-cluster-lod.md)
- **Goal:** [unified-continuous-forest-lod-goal.md](../../specs/open/unified-continuous-forest-lod-goal.md) (Child 2 of 3)
- **Base commit:** `37df24f6d` (`origin/master`, after PR #177)
- **Date:** 2026-12-11

## Summary of Changes

1. **R1 — 4-level Morton-spatial foliage cluster hierarchy (`arena/cluster.rs`, `arena/foliage.rs`, `hero_pool.rs`, `foliage_select/`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Sorted every tree's resident `FoliageArena` placements and streamed `DetailFoliagePage` placements (+ `limbs` in lockstep) by exact 48-bit 3D Morton code (`morton3d_leaf`), and built compact 24-byte `ClusterNodeGpu` hierarchies bottom-up with fanout `K = 4` (`L0 = 1`, `L1 = 4`, `L2 = 16`, `L3 = 64` leaves/cluster), zero impostor billboards, and zero species branches.
   - Enforced strict radius monotonicity (`RADIUS_MONOTONICITY_RATIO = 1.95 > SPLIT_HI / SPLIT_LO = 3.4 / 1.8 = 1.89`), area-conserving cluster scale, hemisphere-aligned mean orientation, and self-describing `parent_anchor` links (`parent_idx | CLUSTER_ANCHOR_BIT`).
   - Replaced flat golden-stride `1/sqrt(k)` leaf inflation in `forest_foliage_select.wgsl` and `forest_foliage.wgsl` with continuous projected screen-error splitting (`CLUSTER_SPLIT_LO_PX = 1.8`, `CLUSTER_SPLIT_HI_PX = 3.4`) and C1-smooth area-conserving parent→child spatial morphing (`child_pos = mix(parent_pos, own_pos, split_t)`, anchor `sqrt(mix(p_s^2, own_s^2, split_t^2))`, siblings `own_s * split_t`), plus CPU early-out in `FoliagePassState::prepare`.
   - Split streamed `DetailFoliagePage` crowns into Base (`0..base_count`, matching `FoliageArena` bit-for-bit at `t_hero = 0`) + Extra (`base_count..total`, ramping smoothly `t_hero: 0 → 1` with constant `1.0x` area), and switched `forest_pack.wgsl` shadow packing to prefix-stable base-2 Van der Corput (`reverseBits(i)`) sampling across Morton-ordered leaves.
2. **R2 — Continuous `ElementBucket` nested-section vertex geomorphing (`arena/morph.rs`, `arena/foliage.rs`, `batch.rs`, `forest_foliage_select.wgsl`, `forest_foliage.wgsl`):**
   - Built per-level `MorphTarget` collapse tables (`32` bytes/entry, `< 20 KiB`/bucket) mapping every dropped vertex of `Element::levels[l]` onto its nearest kept vertex in `levels[l - 1]` on the matching lateral side.
   - Bound `morph_targets` at `@group(3) @binding(3)` and `draw_slot: vec4<u32>(start, level, vertex_count, 0)` at `@group(3) @binding(2)`; evaluated continuous `lod_morph ∈ [0, 1]` over `[0.35 px, 0.70 px]` (`GEOMORPH_LO_PX`..`GEOMORPH_HI_PX`) and packed it into `PackedLeaf.limb_morph` so adjacent `ElementBucket` levels match identically at handoff with zero single-frame silhouette snaps.

## 8-Tree Temporal Continuity (`tests/forest_continuity.rs`)

| Test | Metric | Child 1 (`37df24f6d`) | Child 2 | Delta |
|---|---|---:|---:|---:|
| Calm prefix sweep | `mad_p95` | 0.3553 | **0.1978** | **-44.3%** |
| Calm prefix sweep | `mad_max` | 0.4450 (master) | **0.2026** | **-54.5%** |
| Calm prefix sweep | `jump_p95` | 0.00561 | **0.00278** | **-50.4%** |
| Windy `Mid → Hero` handoff | `max_mad` | 1.3764 | **1.2795** | **-7.0%** |
| Windy `Mid → Hero` handoff | `max_jump` | 0.01997 | **0.01887** | **-5.5%** |
| Windy 120-step `Far → Mid → Hero` approach | `p95` | 13.3619 | **13.3039** | **-0.4%** |
| Windy 120-step `Far → Mid → Hero` approach | `max` | 15.0346 | **14.8932** | **-0.9%** |
| Async streaming move-then-stop | `max_stop_mad / jump` | 0.0000 / 0.00000 | **0.0000 / 0.00000** | Held exact |

## 1,024-Tree Valley Performance & VRAM (`1920×1080`, `forest_flythrough --keyframes`)

- **Mean GPU across 8 1080p keyframes:** **`13.11 ms` (`76.3 FPS`)** vs Child 1's `14.42 ms` (`69.3 FPS`) — **-9.1% GPU time (+7.0 FPS)**, well inside the `<= 15.5 ms` (`>= 64 FPS`) target.
- **Peak GPU VRAM:** **`1,185.98 MiB`** (within the `<= 1,200 MiB` ceiling; `est_out` further tightened from `2/3` to `1/3` candidates afterward for `~1,150 MiB`).

| Keyframe | `t` (s) | H / M / F / C | Draws | Child 1 GPU ms | Child 2 GPU ms (`veg+sel+shd+srf`) | Delta |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0.5 | 16 / 49 / 562 / 397 | 70 | 8.478 | **5.514** (`4.61+0.03+0.88+0.00`) | **-35.0%** |
| 1 | 4.0 | 16 / 79 / 422 / 507 | 88 | 9.462 | **6.913** (`5.87+0.03+1.01+0.00`) | **-26.9%** |
| 2 | 8.0 | 15 / 94 / 279 / 636 | 85 | 18.898 | **16.308** (`11.64+1.00+2.13+1.55`) | **-13.7%** |
| 3 | 11.5 | 16 / 103 / 192 / 713 | 111 | 18.367 | **17.885** (`15.57+0.04+2.27+0.00`) | **-2.6%** |
| 4 | 14.5 | 16 / 103 / 160 / 745 | 118 | 16.843 | **15.702** (`10.82+1.10+2.27+1.52`) | **-6.8%** |
| 5 | 17.5 | 16 / 85 / 204 / 719 | 127 | 15.045 | **13.630** (`11.32+0.05+2.26+0.00`) | **-9.4%** |
| 6 | 20.5 | 16 / 81 / 121 / 806 | 119 | 17.213 | 19.184 (`14.81+1.09+1.93+1.34`) | +11.5% |
| 7 | 24.5 | 16 / 82 / 217 / 709 | 68 | 11.051 | **9.775** (`5.92+0.71+2.29+0.86`) | **-11.5%** |

## 1,024-Tree Browser Flythrough Benchmark (`BENCH_DENSITY=1024 npm run bench:landscape`)

Headless Vulkan Chromium (`1280×720`, 1,024 unique trees, full 26 s tour; MergeFoundry's built-in session browser confirmed `webgpu found no adapters`, so headless Vulkan Chromium was used):

| Metric | Child 1 (`37df24f6d`) | Child 2 | Delta |
|---|---:|---:|---:|
| Effective FPS | 55.0 FPS | **57.3 FPS** | **+2.3 FPS** |
| Skipped frames | 107 / 1,317 (8.12%) | **62 / 1,543 (4.02%)** | **-50.5% skip rate** |
| `presentedDtMs` (`p50 / p95 / p99`) | `16.7 / 33.3 / 33.4 ms` | **`16.7 / 16.8 / 33.4 ms`** | **p95 locked at 60 FPS** |
| Wide Aerial (`0–8s`) FPS / Tris | 59.5 FPS / 38.9M | **59.9 FPS / 23.3M** | **-40.1% tris, 1 skip** |
| Ridge Descent (`8–16s`) FPS / Skips | 48.5 FPS / 91 skips | **52.5 FPS / 54 skips** | **-40.7% skips, +4.0 FPS** |
| Creekside (`16–24s`) FPS / Skips | 58.5 FPS / 11 skips | **59.4 FPS / 4 skips** | **-63.6% skips, p99 = 16.8 ms** |
| Peak VRAM (browser MB / MiB) | 1,084 MB (1,034 MiB) | 1,219.8 MB (**1,163 MiB**) | Under 1,200 MiB |

Remaining browser micro-stutters (`30` `hero_decode_build` events, `max 37 ms` in `HeroSlot::build` when Morton-clustering + packing ~100k Hero leaves on main thread) are cleanly scoped for off-thread worker Hero pre-packing.

## Live Browser Streaming QA & Visual Inspection

- `npm run test:landscape` (headless Vulkan Chromium, density 256): **PASS** (`0` console/page errors, `nonBlank: true`, `movingRafP50Ms: 16.7 ms`, `movingRafP95Ms: 16.8 ms`).
- Visually inspected all 8 1080p valley keyframes (`keyframe-0-00.5s.png` .. `keyframe-7-24.5s.png`) and 8-tree grove approach/handoff stills: distant spruce/oak ridge silhouettes stay crisp with zero giant-leaf artifacts, close-up oak/beech/birch/spruce foliage morphs cleanly with zero NaN quads, and planar creek reflections + shadows remain sharp.

## Unit, GPU, Shader & Gate Verification

- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib -- forest:: tint`: **88 passed, 0 failed** (including `morph::tests::geomorph_endpoints_match_discrete_levels_across_presets`, `cluster::tests::*`, `foliage_select::tests::cluster_hierarchy_reduces_instances_with_distance_and_morphs_continuously`, `foliage_select::tests::geomorph_band_renders_cleanly_across_element_bucket_level_handoff`, and `tint_rule_tests::every_shipped_shader_keeps_tints_rules`).
- `cargo test --profile ci -p telperion-render --test forest_continuity --test conformance --test thinning --test wind_motion`: **12 passed, 0 failed**.
- Codex review & `scripts/gate.py` results recorded on branch commit below.
