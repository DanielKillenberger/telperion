# fn-390 — Unique mixed forest renderer (Rung B: 8-tree proof)

## Summary

Shipped Rung B of the unique-forest ladder on top of `v0.2.1` (`fn-389`): a shared-pass multi-tree `ForestRenderer`, live browser WebGPU grove viewer (`WebForestRenderer` + `grove.html`), resolution-independent tiering, cached Hero curve surfacing & selection, wide-grove shadow optimizations, thresholded opaque foliage depth prepass, and multi-level simplification for broadleaf composite sprays (`spray.rs`).

### What was built
1. **Static coarse wood draw path (`curve/static_wood.rs`, `curve/draw.rs`)**
   - Packs `telperion_core::surface::CoarseWood` into the exact 40-byte (`10 × u32`) vertex layout matching `wood.wgsl` and `shadow.wgsl` with `run_to_limb` wind binding and `max_buffer_size` / `u32` overflow `RenderError::Oversize` checks.
2. **Rigid world placement & viewport-normalized tiering (`forest/placement.rs`, `forest/tier.rs`)**
   - `TreePlacement { position, yaw_rad }` transforms world `Bounds`, `Camera`, `SunLight`, and `SceneRow` wind azimuth into tree-local space (`M_i^-1`), so all trees render into one shared world depth buffer and shadow map with cross-tree shadows.
   - `TierPolicy` frustum-culls world bounding spheres first and classifies using 1080p-normalized projected height (`hero_px: 460`, `mid_px: 150`, invariant across 720p/1080p/1440p/4K HiDPI).
3. **`ForestRenderer` & live `WebForestRenderer` (`forest/{renderer,passes,tree}.rs`, `web/forest.rs`, `grove.html`, `harness/grove*`)**
   - Compiles shared wood, foliage, and selection pipelines once; sorts visible trees front-to-back; uses texel-aware Hero wood shadows (`wood_mid` when `texel_size >= 0.02 m`, `Side::Sun` when tight), skips redundant `Side::Camera` curve surfacing and selection on stationary/wind frames, uses `3×3` PCF for `Mid`/`Far`, and applies area-conserved wide-grove foliage shadow stride (`4×` Hero / `2×` Mid).
   - Thresholded lossless opaque foliage depth prepass (`coarsest_tris <= 64`, `@invariant clip` + `depth_only` in `foliage.wgsl`).
   - Replicated `base.levels` across all `k` copies in broadleaf `build_composite_spray` (`spray.rs`), dropping Silver Birch coarsest sprays `700 → 20` tris (`35×`) and European Beech `132 → 12` tris (`11×`) at `< 0.5 px` screen error.
   - Browser `WebForestRenderer` with `on_submitted_work_done` inflight guard and interactive 8-tree grove viewer (`grove.html`).

## Measured 1080p RTX 3080 GPU Timings (`forest_grove`, 8 unique mature trees, 380,149 uncapped leaves)

| Mode | H/M/F/C | Foliage Inst | Veg p50 | Shd p50 | Total p50 | FPS |
|---|---:|---:|---:|---:|---:|---:|
| `establishing-all-hero` | `8/0/0/0` | `380,149` | `15.136 ms` | `0.003 ms` | `15.139 ms` | `66 FPS` |
| **`establishing-tiered`** | `2/6/0/0` | `152,688` | `4.908 ms` | `0.003 ms` | **`4.911 ms`** | **`204 FPS`** |
| **`establishing-tiered-wind`** (live wind every frame) | `2/6/0/0` | `152,688` | `4.994 ms` | `1.653 ms` | **`6.649 ms`** | **`150 FPS`** |
| **`wide-tiered`** | `0/5/3/0` | `66,669` | `2.466 ms` | `0.002 ms` | **`2.469 ms`** | **`405 FPS`** |
| `wide-all-mid` | `0/8/0/0` | `95,040` | `3.630 ms` | `0.002 ms` | `3.632 ms` | `275 FPS` |
| `wide-all-far` | `0/0/8/0` | `22,812` | `1.294 ms` | `0.002 ms` | `1.297 ms` | `771 FPS` |
| `close-hero-oak` (~11 m) | `2/5/0/1` | `141,698` | `2.207 ms` | `0.002 ms` | `2.209 ms` | `453 FPS` |
| `close-hero-birch` (~12 m) | `2/5/0/1` | `158,158` | `7.556 ms` | `0.002 ms` | `7.558 ms` | `132 FPS` |
| `close-hero-spruce` (~14 m) | `3/2/0/3` | `180,880` | `5.661 ms` | `0.002 ms` | `5.663 ms` | `177 FPS` |

## Verification

- Inspected rendered `1280×720` grove stills (`grove-establishing-tiered.png`, `grove-wide-tiered.png`, `grove-wide-all-hero.png`, `grove-establishing-wind.png`): clean silhouettes, indistinguishable wide parity, crisp dappled shadows, zero artifacts.
- `dist/telperion-render.wasm` `~1.91 MB` (ceiling `3.70 MB`), `dist/module.js` `~57.5 KB` (ceiling `63 KB`).
- Codex review (`gpt-6-astra`): `SHIP`; full `scripts/gate.py` `gate: green`.
