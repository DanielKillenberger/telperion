---
id: fn-391-thousand-tree-unique-mixed-forest
title: Thousand-tree unique mixed forest renderer (Rung C)
---

# fn-391 — Thousand-tree unique mixed forest renderer (Rung C: 1,024 seeded trees in ≤ 4 ms GPU)

## Goal & Context

Rung B (`fn-390`) proved a shared-pass `ForestRenderer` for 8 unique mature trees at **4.91 ms (204 FPS)** calm and **6.65 ms (150 FPS)** in live wind at 1080p on RTX 3080, plus a live browser grove viewer (`grove.html`). Scaling directly from 8 trees to **1,024 genuinely unique seeded trees** hits four walls that Rung B intentionally deferred:
1. Per-tree `CurveGpu` + 100% foliage `Select` buffers would require `> 20 GB` VRAM across 1,024 trees.
2. Per-tree draw calls, bind-group switches, and uniform uploads would exceed 6,000 draws/frame.
3. Composite shoots (`build_shoot` in `crates/telperion-core/src/pipeline/grow/spray.rs`) currently stop simplifying at `1,192` triangles (`deviation = 0.45 mm`), costing hundreds of millions of triangles across hundreds of distant trees.
4. A single `2048×2048` shadow map spanning a `500 m × 500 m` forest has `~25 cm` texels, blurring near-camera Hero shadows unless paired with a tight near cascade.

Rung C removes all four walls without cloning trees, without prebaking offline assets, without artificial shoot/leaf caps, and without any species branch in the renderer or `.wgsl` shaders.

## Architecture Overview

1. **Shoot-level geometric LOD in `telperion-core` (`crates/telperion-core/src/pipeline/grow/spray.rs`):**
   - Extend `build_shoot` to prepend two coarser geometric levels to `Element::levels` (using existing `level_indices` / `deviation` screen-error contract):
     - **Level 0 (far shoot envelope, `8` triangles):** two crossed area-conserving quads spanning the shoot's bounding length and width with `deviation = half_width` (~`0.014 m`), selected automatically by `select.wgsl` only beyond ~35 m (`< 0.5 px` error).
     - **Level 1 (mid shoot, ~`120–180` triangles):** strided 1-in-4 needles widened by `√4 = 2×` to preserve optical cover with `deviation = 0.004 m`, selected at ~10–35 m.
     - **Levels 2–3:** unchanged 1,192-tri coarse and 2,336-tri fine shoots for close-up inspection.
   - Verify no visual regression up close and `≤ 12` coarsest triangles on all shipped temperate presets.

2. **Shared GPU Forest Arenas & LRU `HeroPool` (`crates/telperion-render/src/forest/`):**
   - **Resident tiered representation for all `N` unique trees (e.g., `N = 1,024`):**
     - `WoodArena`: packed 40-byte static coarse wood vertices (`wood_mid` at `0.04 m / 0.025 m` and `wood_far` at `0.08 m / 0.045 m`, carrying `(tree_id << 12) | (limb & 0xFFFu)` in word 9) and `u32` indices stored in paged shared GPU buffers (paged cleanly under `limits.max_buffer_size`, zero artificial tree cap, refusing oversized buffers via `RenderError::Oversize`).
     - `FoliageArena`: deduplicates identical `Element` geometries by content hash into `K` buckets (`K = 4` for a 4-species mixed forest); packs each tree's unique Morton+golden-ratio stratified resident prefix (`resident_prefix = 0.20` default, covering `Mid` `0.20`, `Far` `0.06`, `Horizon` `0.02`) into paged shared `placements: array<u32>` storage buffers (`3 × u32 = 12 B`/instance → ~`90–110 MB` for 1,024 unique mature trees, fitting inside WebGPU's `128 MB` `max_storage_buffer_binding_size`).
     - `ForestGpuTable`: flat storage buffers for per-tree transforms, bounds, prefixes, 1-cantilever trunk sway pose (`TreesGpu`, `128 B/tree`), and deduplicated material parameters (`MaterialsGpu`, `< 8 KB`).
     - `HeroPool` (LRU cache, default `8` slots): stores full live `CurveGpu` + 100% uncapped `Foliage` + `Organ` + full 384-limb `WindSolver` ONLY for the closest Hero trees! Supports both `add_tree(mesh, family, placement)` and low-RAM `add_tree_recipe(params, placement)` (retains only the ~1 KB `Parameters` recipe after extracting `Mid`/`Far` arenas, regenerating full `TreeMesh` lazily on Hero promotion).
   - **Tiering (`TierPolicy`):**
     - Add `horizon_px` (default `40.0` norm px) and `horizon_prefix` (default `0.02`) plus `max_heroes` (default `8`) so distant trees (> 250 m) render 2% area-conserved 3D crowns while preserving exact unique silhouettes.

3. **Batched Forest Shaders & Compute Packing (`crates/telperion-render/src/shaders/forest_*.wgsl`):**
   - Reuse existing `common.wgsl`, `wind.wgsl`, `transmission.wgsl`, `canopy.wgsl`, `leaf.wgsl` includes — zero duplicated lighting/atmospheric/shadow math and zero anatomy words (`conformance.rs` clean; `compile_size` under ceiling).
   - **`forest_pack.wgsl` (compute, ~0.02 ms):**
     - Packs visible non-Hero trees' foliage `(placement_idx, tree_id)` per `Element` bucket using 1 workgroup per visible tree (zero atomics, deterministic order).
     - Packs visible non-Hero trees' `WoodArena` indices (offset by `base_vertex`) into 1–2 contiguous visible index buffers (plain vs smooth bark).
   - **Batched vegetation & shadow draws (`~12–40` total draw calls for 1,024 trees):**
     - Non-Hero wood: 1–2 depth + 1–2 lit indexed draws (plain + smooth bark) across ALL visible Mid/Far/Horizon trees!
     - Non-Hero foliage: `K` depth + `K` lit indexed draws (e.g., 4 + 4 draws) across ALL visible Mid/Far/Horizon trees!
     - Hero trees (up to `max_heroes` closest): existing `CurveGpu` + full `Foliage` + `Organ` path.
   - **2-Cascade Shadow Map (or tight near + cached wide shadow map):**
     - Crisp `2048×2048` near cascade (~80 m around camera) for Hero/Mid detail + cached `2048×2048` wide forest cascade covering all 1,024 trees with batched `wood_far` + strided batched foliage (`~0.00 ms` calm, `< 0.6 ms` wind).
   - **1-cantilever far wind:**
     - Non-Hero trees advance a single trunk spring-damper ODE per tree (`~0.04 ms` CPU for 1,024 trees!) with spatial upwind-to-downwind gust phase lag; Hero trees keep full 384-limb hierarchical wind.

4. **1,024-Tree Benchmark, Verification Suite & Live Browser Scale Selector:**
   - Native example `crates/telperion-render/examples/forest_thousand.rs`: builds **1,024 genuinely unique seeded mature trees** (parallelized via Rayon across all 4 temperate presets with distinct seeds, ages/sizes, positions, and yaws), measures 1080p RTX 3080 `draw_timed` timings (establishing vista, wide overview, close Hero fly-in, live wind), prints VRAM breakdown, and renders `1280×720` verification stills inspected directly by the host.
   - Integration tests in `crates/telperion-render/tests/forest.rs`: verify arena batching, LRU Hero promotion/eviction, multi-cascade/wide shadows, 100+ unique tree smoke render, and `RenderError::Oversize` limit handling.
   - Browser `WebForestRenderer` + `grove.html`: add tree-count selector (`8 / 64 / 256 / 1024`) with progressive chunked generation so Daniel can interactively fly through 64–1,024 unique trees in the browser!

## Acceptance Criteria

- **R1:** `build_shoot` in `spray.rs` produces coarsest `Level` with `≤ 12` triangles and preserves close-up visual/deviation parity (`< 0.5 px` switch); all existing `telperion-core` and `telperion-render` tests pass.
- **R2:** `ForestRenderer` renders **1,024 genuinely unique seeded trees** (zero cloned meshes/seeds) using shared paged `WoodArena` + `FoliageArena`, batched GPU packing/drawing (`≤ 64` total draw calls across 1,024 trees), and an LRU `HeroPool` that promotes/evicts closest trees seamlessly as the camera moves.
- **R3:** Measured 1080p RTX 3080 GPU frame time (`draw_timed` p50) on **1,024 unique mature trees** is **`≤ 4.0 ms`** (`≥ 250 FPS`) in calm establishing/wide vistas and **`≤ 6.0 ms`** in live wind, with resident non-Hero GPU arena VRAM **`≤ 250 MB`** (`≤ 250 KB/tree`).
- **R4:** Host inspects all rendered 1,024-tree stills (`establishing`, `wide`, `hero-closeup`, `wind`) via `read_file` with clean silhouettes, coherent two-cascade/wide shadows, smooth tier transitions, and zero missing canopies or shading seams.
- **R5:** `WebForestRenderer` + `grove.html` support scalable unique forest counts (`8 / 64 / 256 / 1024`) within artifact size budgets (`dist/telperion-render.wasm` ≤ 3.70 MB, `dist/module.js` ≤ 63 KB).
- **R6:** Zero anatomy words in `.wgsl` (`conformance`), `compile_size` under ceiling, `generation_limit_guard` clean, Codex review `SHIP`, and `scripts/gate.py` `gate: green`.
