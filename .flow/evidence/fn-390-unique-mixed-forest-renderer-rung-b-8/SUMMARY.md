# fn-390 — Unique mixed forest renderer (Rung B: 8-tree proof)

## Summary

Shipped Rung B of the unique-forest ladder on top of `v0.2.1` (`fn-389`): a shared-pass multi-tree `ForestRenderer` that renders genuinely unique seeded trees across species in one world depth buffer and one shared 2048×2048 shadow map, with distance-driven LOD tiering (`Hero`, `Mid`, `Far`, `Culled`), static coarse wood (`StaticWood`), stratified foliage prefixes, and spatial upwind-to-downwind wind waves — reusing 100% of existing `.wgsl` shaders with zero species branches.

### What was built
1. **Static coarse wood draw path (`curve/static_wood.rs`, `curve/draw.rs`)**
   - Packs `telperion_core::surface::CoarseWood` into the exact 40-byte (`10 × u32`) vertex layout matching `wood.wgsl` and `shadow.wgsl` with `run_to_limb` wind binding and `max_buffer_size` / `u32` overflow `RenderError::Oversize` checks.
   - `CurveDraw::draw_static` and `draw_static_shadow` draw `Mid` (`3 cm`) and `Far` (`6 cm`) static wood directly through the existing wood prepass, lit bark, and shadow pipelines with zero curve compute surfacing.
2. **Rigid world placement & distance tiering (`forest/placement.rs`, `forest/tier.rs`)**
   - `TreePlacement { position, yaw_rad }` transforms world `Bounds`, `Camera`, `SunLight`, and `SceneRow` wind azimuth into tree-local space (`M_i^-1`), so all trees render into one shared world depth buffer and shadow map with cross-tree shadows.
   - `TierPolicy` frustum-culls world bounding spheres first and classifies `Hero` (`>= 240 px`), `Mid` (`>= 70 px`, `25%` foliage prefix), and `Far` (`< 70 px`, `6%` foliage prefix).
3. **`ForestRenderer` (`forest/renderer.rs`, `forest/passes.rs`, `forest/tree.rs`)**
   - Compiles shared wood, foliage, and selection pipelines once per `ForestRenderer`.
   - Runs one shared surfacing pass (`Hero` trees only, `Side::Sun` before shadow pass when dirty, `Side::Camera` after shadow pass), one shared selection pass, one shared cached 2048×2048 shadow pass (keyed on per-tree effective caster state + monotonic `wind_revision`), and one shared multisampled vegetation pass (sky + ground drawn once).
   - Spatial wind wave: `set_wind_time` lags each tree's `WindSolver` by its upwind-to-downwind projection along `wind_direction`.

## Measured 1080p RTX 3080 GPU Timings (`forest_grove`, 8 unique mature trees, 380,149 uncapped leaves)

Built and uploaded 8 unique trees (2 oaks, 2 beeches, 2 spruces, 2 birches, seeds `11..88`) in `0.76 s` warm (`1.55 s` cold).

| Mode | H/M/F/C | Draws | Foliage Inst | Veg p50 | Sel p50 | Shd p50 | Surf p50 | Total p50 | Total p95 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `establishing-all-hero` | `8/0/0/0` | `54` | `380,149` | `21.749 ms` | `0.060 ms` | `0.003 ms` | `4.538 ms` | `26.350 ms` | `26.375 ms` |
| `establishing-tiered` | `5/3/0/0` | `48` | `268,161` | `14.275 ms` | `0.057 ms` | `0.003 ms` | `3.039 ms` | `17.376 ms` | `17.413 ms` |
| `wide-all-hero` | `8/0/0/0` | `54` | `377,835` | `20.195 ms` | `0.059 ms` | `0.003 ms` | `3.919 ms` | `24.177 ms` | `24.204 ms` |
| `wide-tiered` | `1/7/0/0` | `40` | `132,065` | `8.539 ms` | `0.052 ms` | `0.002 ms` | `0.553 ms` | **`9.150 ms`** | `9.184 ms` |
| `wide-all-mid` | `0/8/0/0` | `38` | `95,040` | `5.478 ms` | `0.052 ms` | `0.003 ms` | `0.000 ms` | **`5.532 ms`** | `5.551 ms` |
| `wide-all-far` | `0/0/8/0` | `38` | `22,812` | `1.823 ms` | `0.048 ms` | `0.003 ms` | `0.000 ms` | **`1.873 ms`** | `1.904 ms` |

## Verification

- Inspected all `1280×720` stills in `.flow/evidence/fn-390-unique-mixed-forest-renderer-rung-b-8/raw/`: `grove-wide-tiered.png` (`9.15 ms`) and `grove-wide-all-hero.png` (`24.18 ms`) are visually indistinguishable, Hero fine-branch shadows and cross-tree meadow shadows render cleanly, and `grove-establishing-wind.png` sways cleanly under a `0.65` gust.
- Codex review (`gpt-6-astra`): Round 1 (`NEEDS_WORK`, 5 items) -> Round 2 **`SHIP`**.
- Render suites: `tests/forest.rs` 4/4, `--lib` 116/116, `conformance` 5/5, `prefix_lod` 5/5, `shadow` 5/5, `sun_cache` 2/2, `cargo fmt` clean.
