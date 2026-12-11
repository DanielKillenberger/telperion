# 1,024-Tree Browser Flythrough Stutter Benchmark

- **Commit:** `8056c409b` (`unified-streaming-forest-detail-arenas`)
- **Command:** `BENCH_DENSITY=1024 npm run bench:landscape` (`scripts/bench-landscape.mjs` -> `tests/browser/landscape-bench.mjs`)
- **Environment:** Headless Vulkan Chromium (`--headless=new`), `1280×720`, RTX 3080, 1,024 unique trees (`loadWallS = 67.41 s`), full 26 s valley tour (`0` console/page errors).

## Headline Metrics

| Metric | Value | Notes |
|---|---:|---|
| Effective FPS | **55.0 FPS** | 1,210 presented / 1,317 ticks |
| Skipped frames | **107 (8.12%)** | 91/107 occur during Ridge Descent (8–16s) |
| `rafDtMs` (`p50 / p95 / p99 / max`) | `16.7 / 16.7 / 16.8 / 33.4 ms` | Main-thread rAF cadence stays locked |
| `presentedDtMs` (`p50 / p95 / p99 / max`) | `16.7 / 33.3 / 33.4 / 50.1 ms` | 107 hitches `>25 ms`, 13 `>33.4 ms`, 1 `>50 ms` |
| `jsTotalMs` (`p50 / p95 / p99 / max`) | `3.9 / 4.8 / 17.0 / 40.6 ms` | Quiet except Hero decode+build & wind warmup |
| Peak GPU VRAM | **1,084 MB** | 21 streamed Hero uploads |

## Root-Cause Attribution (107 Dropped Frames)

1. **GPU Overload in Ridge Descent — `92 / 107` skips (`86%`):**
   - On skipped frames, main-thread JS averaged `3.5 ms`, while geometry averaged **`68.9M` triangles** and **`2.28M` foliage instances** (peaking at **`77.5M` tris / `2.36M` leaves** in Ridge Descent, dropping effective FPS to `48.5 FPS`).
   - Outside Ridge Descent (`< 58M` tris), presented cadence held **`16.7 ms` (60 FPS)** cleanly for 6+ seconds straight whenever no Hero upload fired.
   - **Primary fix:** Child 2 ([hierarchical-foliage-cluster-lod.md](../../specs/open/hierarchical-foliage-cluster-lod.md)) to collapse distant & mid-ground individual leaves into hierarchical canopy clusters (`72M -> <20M` tris).
2. **Main-Thread Hero Decode + `HeroSlot::build` Spikes — `15 / 107` skips (`14%`):**
   - `decodeOnUpload`: `mean 6.06 ms`, `p95 11.5 ms`, `max 14.0 ms` (`WebForestRenderer::submit_hero_mesh_bytes`).
   - `HeroSlot::build` inside `draw()`: `max 26.8 ms` (`WindSolver::set_tree` + `pack_detail_tree_curve` + `coarse_prefix` + `StaticWood::from_coarse`), peaking together at **`40.6 ms` JS** (`t = 21.96 s`, triggering the `50.1 ms` hitch).
   - **Primary fix:** Pre-pack GPU-ready detail buffers (`points`, `segments`, `leaves`, `leaf_limbs`, `wood_mid_shadow`, limb rig) inside `WebTreeWorker::refineHero` off the main thread so main thread performs only zero-copy `queue.write_buffer` (`< 1.5 ms`).
3. **CPU Wind Steady Cost & Warmup Spikes (`windMs` `p50 = 2.6 ms`, `max = 11.9 ms`, 11 spikes `> 5 ms`):**
   - `FarWindState` steps all 1,024 trees every frame in single-threaded WASM, and newly active/promoted wind solvers run up to 32 warmup substeps (`gpu_table/wind.rs:106`).
   - **Secondary fix:** Skip culled/out-of-near-shadow wind steps and bound warmup substeps (`2.6 ms -> < 0.5 ms`), plus stop blocking ready Hero drains on look-ahead `hasPendingHeroes()` in `harness/landscape.tsx`.

## Chapter Breakdown

| Chapter | FPS | `p50` | `p95` | `p99` | `max` | Skips | Uploads | Mean Tris | Mean Foliage | Peak VRAM |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Wide Aerial (0–8s) | 59.5 | 16.7 | 16.7 | 16.8 | 33.4 | 2 | 1 | 38.9M | 2.18M | 1,082.2 MB |
| **Ridge Descent (8–16s)** | **48.5** | 16.7 | **33.4** | **33.4** | **50.0** | **91** | 9 | **72.2M** | **2.36M** | 1,082.9 MB |
| Creekside (16–24s) | 58.5 | 16.7 | 16.8 | 33.3 | 50.1 | 11 | 8 | 48.9M | 1.95M | 1,084.0 MB |
| Crane Finale (24–26s) | 58.5 | 16.7 | 16.8 | 33.3 | 33.4 | 3 | 3 | 31.9M | 1.71M | 1,083.2 MB |
