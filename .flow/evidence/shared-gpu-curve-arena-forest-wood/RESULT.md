# Track 3A Result — Shared GPU `ForestCurveArena` for Forest Wood

**Spec:** [.flow/specs/shared-gpu-curve-arena-forest-wood.md](../../specs/shared-gpu-curve-arena-forest-wood.md)  
**Branch:** `shared-gpu-curve-arena-forest-wood` (from `origin/integration/view-evaluated-forest`, `374ffb303`)

## Architecture Summary

- **Resident `ForestCurveArena` (`crates/telperion-render/src/forest/curve_arena.rs`, `pack.rs`, `pipeline.rs`, `tessellate.rs`, `feedback.rs`):**
  - Replaced static CPU-baked `wood_mid` meshes in `WoodArena` and `ForestTree` with simplified resident `CurvePoint` (`32 B`) and `CurveSegmentGpu` (`16 B`) storage pages, retaining structural limbs down to `WOOD_CURVE_MIN_RADIUS = 0.014` m (`14 mm`) at `<= 4 mm` geometric/radial error (falling back to all runs for saplings).
  - Storage paging respects `maxStorageBufferBindingSize` / `maxBufferSize` and refuses single-tree overflows by name (`RenderError::Oversize`), with zero artificial tree or segment caps.
  - `WoodArena` retains only compact static `wood_far` (`WOOD_FAR_MIN_RADIUS = 0.085`, `WOOD_FAR_ERROR_M = 0.11`) for cached shadow maps and planar water reflections; `HeroPool` continues using full `CurveGpu` and `HERO_SHADOW_MIN_RADIUS = 0.045` m shadow meshes for Hero trees.
- **View-Evaluated GPU Tessellation (`crates/telperion-render/src/shaders/forest_curve.wgsl`):**
  - Five-pass compute pipeline (`count_segments`, `scan_local`, `scan_blocks_pass`, `scan_add`, `emit_segments`) evaluates all active `Mid`/`Far` segments against camera eye, 6 frustum planes (padded by `2.5 m` for wind sway), and `pixels_per_metre`.
  - Continuous screen-space LOD via `r_px = max(r0, r1) * ppm / max(d, near)`: frustum-culled or `!is_root && r_px < 0.28` -> culled (`0` verts/indices); `r_px < 1.15` (or root `< 0.28`) -> 2-sided camera-facing tapered ribbon (`4` verts, `6` indices); `r_px >= 1.15` -> tapered tube ring pair with `sides = clamp(u32(round(2.6 * sqrt(r_px))), 4u, 12u)` (`2 * sides` verts, `6 * sides` indices) and continuous endpoint orthonormal frames along runs.
  - Emits local-space `VERTEX_FLOATS = 10` vertices and `u32` indices into shared transient buffers with `atomicMin` overflow protection and async `CurveFeedback` capacity growth.
  - Steady wood renders via ONE `draw_indexed_indirect` per page on the zero-`discard` Early-Z pipeline (`wood_plain`), and fading trees render in a separate indirect pass (`wood_plain_fade`) only when `!fading.is_empty()`.

## 1,024-Tree Valley Benchmark (`forest_flythrough --keyframes`)

Run at `1920×1080` across the 8 valley keyframes on the branch (`shared-gpu-curve-arena-forest-wood`) vs `origin/integration/view-evaluated-forest` (`374ffb303`):

### Wood & Total GPU Memory

| Metric | Baseline (`374ffb303`) | Track 3A (`ForestCurveArena`) | Delta |
| --- | ---: | ---: | ---: |
| `gpu_bytes().wood_arena` | `551.57 MiB` | `245.73 MiB` | **`-305.84 MiB` (`-55.4%`)** |
| `gpu_bytes().terrain` (incl. planar mirror `wood_packs`) | `63.09 MiB` | `38.11 MiB` | `-24.98 MiB` |
| `gpu_bytes().total` | `2965.35 MiB` | `2634.52 MiB` | **`-330.83 MiB`** |

Wood sub-component breakdown measured at identical output heuristic before removing the temporary debug helper: `far = 37.57 MiB`, `curve_res = 84.02 MiB`, `curve_trans = 102.12 MiB` (`out_vertices = 49.7 MiB`, `out_indices = 9.5 MiB`), `shd = 17.20 MiB`, `near_shd = 4.82 MiB`. Peak steady capacity demand across all 8 keyframes was `cap_v = 783,365`, `cap_i = 1,398,300` (zero overflows).

### Per-Keyframe GPU Timings (`1920×1080`, ms = `veg+sel+shd+srf`)

| Keyframe | `t_s` | `H/M/F/C` | Baseline Draws / ms | Track 3A Draws / ms | Delta |
| --- | ---: | --- | ---: | ---: | ---: |
| 0 | `0.5` | `1/64/562/397` | `40` / `8.132` | `36` / `7.728` | `-0.404 ms` |
| 1 | `4.0` | `4/91/422/507` | `78` / `9.363` | `72` / `8.888` | `-0.475 ms` |
| 2 | `8.0` | `4/105/279/636` | `84` / `13.735` | `78` / `13.283` | `-0.452 ms` |
| 3 | `11.5` | `3/116/192/713` | `75` / `18.664` | `69` / `18.236` | `-0.428 ms` |
| 4 | `14.5` | `4/115/160/745` | `93` / `15.060` | `87` / `14.646` | `-0.414 ms` |
| 5 | `17.5` | `4/97/204/719` | `93` / `12.136` | `85` / `11.938` | `-0.198 ms` |
| 6 | `20.5` | `4/93/121/806` | `96` / `11.522` | `88` / `11.414` | `-0.108 ms` |
| 7 | `24.5` | `3/95/217/709` | `75` / `9.200` | `69` / `8.874` | `-0.326 ms` |
| **Mean** | — | — | **`12.227 ms`** | **`11.876 ms` (`84.2 FPS`)** | **`-0.351 ms` (`-2.9%`)** |

## Visual Verification

Inspected `keyframe-0-00.5s.png`, `keyframe-2-08.0s.png`, `keyframe-3-11.5s.png`, `keyframe-5-17.5s.png`, and `keyframe-7-24.5s.png` under `.flow/evidence/shared-gpu-curve-arena-forest-wood/raw/keyframes/`: continuous trunks, limbs, and fine branches down to `14 mm` across Mid/Far trees, clean creek planar reflections, zero missing wood, zero exploded vertices, and zero dark seams.

## Checks & Test Counts

All commands ran with `CARGO_TARGET_DIR=/home/daniel/Projects/telperion/target-track3a` after the final code edit:

- `cargo test --profile ci -p telperion-render --lib`: **159 passed, 0 failed, 3 ignored** (includes `shader_tests`, `tint_rule_tests`, `compile_size`, `forest::curve_arena::tests`, `forest::arena::tests`)
- `cargo test --profile ci -p telperion-render --test forest`: **10 passed, 0 failed**
- `cargo test --profile ci -p telperion-render --test conformance`: **5 passed, 0 failed, 1 ignored**
- `cargo test --profile ci -p telperion-render --test wind_motion`: **1 passed, 0 failed**
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed, 1 ignored**
- `cargo test --profile ci -p telperion-render --example forest_flythrough`: **2 passed, 0 failed**
- `cargo check --profile ci -p telperion-render --examples`: passed cleanly
- `cargo fmt --all -- --check`: passed cleanly
