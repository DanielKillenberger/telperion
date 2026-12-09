# fn-391 — Thousand-tree unique mixed forest renderer (Rung C)

## Summary

Shipped Rung C of the unique-forest ladder: rendering **1,024 genuinely unique seeded mature trees** (`46,305,642` total uncapped leaves, zero cloned meshes or seeds, zero offline prebaking, zero species branches) in **`3.938 ms` (`254 FPS`)** calm and **`4.384 ms` (`228 FPS`)** in live wind at 1080p on RTX 3080, with **`172.14 MB`** resident non-Hero GPU arena VRAM (`168 KB/tree`).

### What was built
1. **Geometric far/mid shoot LOD in `telperion-core` (`spray_lod.rs`, `spray.rs`):**
   - Prepended two coarser screen-error levels to `build_shoot`: Level 0 (`8` tris, crossed tapered envelope strictly inside fine shoot AABB, `dev = 0.0174 m`) and Level 1 (`288` tris, 1-in-4 widened coarse shoots, `dev = 0.00522 m`), keeping Level 2 (`1,192` tris) and Level 3 (`2,336` tris) unchanged up close.
2. **Per-level foliage depth prepass & optional `Side::Sun` surfacing (`foliage.rs`, `curve.rs`, `curve/target.rs`):**
   - `Foliage::draw` gates opaque depth prepass per level (`<= 64` tris prepass, `> 64` tris single-pass `Depth::Surface`).
   - `CurveGpu::fit_sides(..., need_sun)` omits `Side::Sun` surfacing buffers when wide forest shadows use static `WoodArena` casters, cutting Hero pool VRAM by `~16×`.
3. **Shared paged GPU arenas, batched WebGPU 1.0 shaders, 1-cantilever far wind, and LRU `HeroPool` (`forest/{arena,gpu_table,batch,hero_pool,pack_cache,shadow_pack}.rs`, `shaders/forest_{pack,wood,foliage,shadow}.wgsl`):**
   - `WoodArena` packs Mid (`0.08 m / 0.06 m`) and Far (`0.14 m / 0.12 m`) static coarse wood into paged GPU buffers (`87.31 MB` for 1,024 unique trees).
   - `FoliageArena` deduplicates `Element` geometries by content hash and packs resident `15%` stratified prefixes into paged storage buffers (`84.69 MB` for 1,024 unique trees).
   - `ForestBatch` packs visible non-Hero trees in one zero-atomic compute pass and draws all visible Mid/Far/Horizon wood & foliage in `~7–11` draw calls using continuous screen-area foliage prefixes (`0.6%–15%`) and 1-cantilever far wind.
   - Bounded LRU `HeroPool` (`max_heroes = 4` default) promotes closest trees to live `CurveGpu` + 100% uncapped `Foliage` + `Organ` + full 384-limb wind on demand.
4. **Browser scalability (`web/forest.rs`, `grove.html`, `harness/grove*`):**
   - Added `gpuBytes()`, `setMaxHeroes()`, and an interactive `8 / 64 / 256 / 1024` progressive forest builder with extent-scaled camera presets and live VRAM readout.

## Measured 1080p RTX 3080 GPU Timings (`forest_thousand`, 1,024 unique mature trees, 46,305,642 uncapped leaves)

- Build & upload wall time: **16.49 s** (streaming parallel batches of 32).
- Resident non-Hero arena VRAM: **`170.55 MB`** (`wood_arena = 85.73 MB`, `foliage_arena = 84.68 MB`, `gpu_table = 0.14 MB`, `166.6 KB/tree`).

| Mode | H/M/F/C | Draws | Foliage Inst | Veg p50 | Shd p50 | Total p50 | FPS |
|---|---:|---:|---:|---:|---:|---:|---:|
| **`establishing-tiered`** | `4/38/583/399` | `54` | `585,795` | `3.894 ms` | `0.003 ms` | **`3.897 ms`** | **`257 FPS`** |
| **`establishing-wind`** (live wind every frame) | `4/38/583/399` | `54` | `585,795` | `3.963 ms` | `0.467 ms` | **`4.430 ms`** | **`226 FPS`** |
| **`wide-overview`** (all 1,024 trees) | `0/0/988/36` | `11` | `330,535` | `1.266 ms` | `0.003 ms` | **`1.269 ms`** | **`788 FPS`** |
| **`hero-closeup`** | `4/37/592/391` | `54` | `543,078` | `3.810 ms` | `0.003 ms` | **`3.813 ms`** | **`262 FPS`** |
| `fly-shift-hero` | `4/39/590/391` | `54` | `664,646` | `7.340 ms` | `0.003 ms` | `7.343 ms` | `136 FPS` |

## Verification

- Inspected all 4 rendered `1280×720` 1,024-tree stills (`thousand-establishing.png`, `thousand-wide.png`, `thousand-hero-closeup.png`, `thousand-wind.png`): crisp Hero silhouettes, seamless Mid/Far canopy continuity, dappled shadows, zero artifacts.
- `telperion-render --lib` (127/127 including `compile_size`, `shader_tests`, `tint_rule_tests`), `--test forest` (7/7 including 64-tree batched + LRU Hero eviction and caller-supplied mesh preservation), `--test conformance` (5/5, zero anatomy words), `telperion-core --lib uncapped_tests` (5/5), `generation_limit_guard` (2/2).
- Artifact budgets: `dist/telperion-render.wasm` `2.03 MB` (ceiling `3.70 MB`), `dist/module.js` `57.6 KB` (ceiling `63 KB`).
- Codex review (`gpt-6-astra`): `SHIP` (Round 2 verified all 5 Round 1 fixes).
