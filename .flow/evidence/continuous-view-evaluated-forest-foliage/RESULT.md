# Result — `continuous-view-evaluated-forest-foliage`

## Summary

Replaced the blind `Mid`/`Far` foliage index copy (`pack_foliage`) and binary leaf snapping (`rank >= kept`) with a shared GPU view-evaluated foliage compute selector (`ForestFoliageSelector`), continuous area-preserving leaf emergence (`0 -> scale_inv`), wind-aligned `Mid <-> Hero` handoffs (camera wood, foliage, and cast shadows), and tuned Hero streaming prewarm concurrency.

- **1,024-tree valley 1080p60 showcase (`--video`, 1,560 frames):** **`14.02 ms` mean GPU (`71.3 FPS`)**, `p50 13.65 ms`, `p95 21.15 ms`, `max 23.46 ms` — **`-1.0 ms` faster** than `fast-valley-startup` (`15.01 ms` / `66.6 FPS`) and well within the `<= 15.5 ms` (`>= 64 FPS`) budget, streaming `148` Hero meshes smoothly.
- **1,024-tree valley keyframes (`--keyframes`, `ea555f0f5`):** **`13.17 ms` mean GPU (`75.9 FPS`)**, total GPU VRAM **`2,634.71 MiB <= 2,635 MiB`** (`foliage_resident = 206.27 MiB`, `foliage_selector = 31.19 MiB`).
- **8-tree temporal continuity (`tests/forest_continuity.rs`):**
  - Windy 120-step `Far -> Mid -> Hero` approach (all 8 Far start, Mid, Hero promotion, `3` real Hero pool evictions): `mean 3.8611` (vs `master` `3.8757`), `p95 13.9595` (vs `master` `14.0135`), `max 15.5700` (vs `master` `15.6630`), `jump_max 0.25573` (vs `master` `0.25938`).
  - Wind-aligned `Mid -> Hero` handoff (`wind_strength = 0.70`, `gust = 0.55`): peak frame delta reduced **`-36%`** (`2.2404 -> 1.4360`) and jump pixel fraction reduced **`-47%`** (`0.04026 -> 0.02120`).
  - Calm prefix emergence sweep (`0.04 -> 0.30`): `mad_p95` reduced **`-8.0%`** (`0.3867 -> 0.3557`), `jump_p95` reduced **`-8.3%`** (`0.00615 -> 0.00564`).

## Changes

- **R1 (Shared GPU view-evaluated forest foliage selector):**
  - Added `crates/telperion-render/src/shaders/forest_foliage_select.wgsl` (`classify`, `prefix`, `finalize`, `scatter`) and `crates/telperion-render/src/forest/foliage_select.rs` (`pass.rs`, `slot.rs`, `pipeline.rs`, `feedback.rs`, `tests.rs`).
  - Performs per-leaf 6-plane frustum culling (conservatively padded for cantilever wind sway and enlarged leaf sphere), continuous screen-space `dist_keep` / `kept`, multi-level `ElementBucket` LOD selection (`level_deviation(l) * scale * pixels < 0.5`), compacted 12-byte `PackedLeaf` output shared per pass via `global_cursor`, WebGPU-portable dynamic-offset `starts` uniform (`first_instance = 0`), `atomicMin` capacity clamping, blocking/async capacity feedback growth, exact emitted instance & triangle HUD counts (`global_cursor[0..2]`), and named `RenderError::Oversize` refusal.
  - Exposed `BucketLevel`, `levels`, `sphere`, and `FoliageSpan::max_leaf_scale` on `FoliageArena` (`arena/foliage.rs`); wired steady, fading, and planar reflection (`PlanarReflection`) passes with independent mirrored wood-pack tracking and blocking mirror readback/retry.
- **R2 (Pop-free continuous leaf emergence):**
  - Added `leaf_emerge_scale_n` (O(1) cancellation-free closed-form discrete midpoint-rank normalization preserving `1.000x` projected area from 1-leaf saplings to dense canopies) and `leaf_emerge_ratio_scale` (parameterized by continuous `band_coeff`: `0.0` dormant for standalone `Renderer`, `0.45` for forest Hero crowns) in `shaders/leaf.wgsl`, wired into `forest_foliage_select.wgsl`, `select.wgsl`, and `foliage.wgsl`.
  - Fixed `organ_prefix` propagation in `scene.rs` / `scene/frame.rs` / `forest/tree.rs` so floret selection and vertex scaling stay aligned.
- **R3 (Wind-aligned `Mid <-> Hero` handoff & prewarm concurrency):**
  - Added `blend_far_wind` in `shaders/wind.wgsl` wired into `wood.wgsl`, `foliage.wgsl`, and `shadow.wgsl`; decoupled `hero_wind_blend` on `ForestTree` so Bayer 4×4 crossfades complete at full 16-level smoothness locked to `FarWindState` (`wind_blend = 0`), then ease into full hierarchical `WindSolver` (`0 -> 1`), skipping wind-retirement hold in calm air and tracking quantized `wind_blend` in `shadow_pack.rs` / `near_pack.rs`.
  - Lowered `PREWARM_UPLOAD` / `enableSmoothTransitions` `prewarm` to `0.62`, raised `PREWARM_LEAD` to `3`, and scaled `harness/landscape.tsx` in-flight worker concurrency to `Math.max(2, pool.size)`.

## Measured Results

### 1,024-Tree Valley Performance & VRAM (`1920×1080`)

| Metric | Baseline (`fast-valley-startup`) | This PR | Budget |
| --- | ---: | ---: | ---: |
| `--video` mean GPU (1,560 frames @ 1080p60) | `15.01 ms` (`66.6 FPS`) | **`14.02 ms` (`71.3 FPS`)** | `<= 15.5 ms` (`>= 64 FPS`) |
| `--video` p50 / p95 / max GPU | `14.87 / 21.87 / 23.47 ms` | **`13.65 / 21.15 / 23.46 ms`** | — |
| `--keyframes` mean GPU (`ea555f0f5`, 8 shots) | — | **`13.17 ms` (`75.9 FPS`)** | `<= 15.5 ms` |
| Total GPU VRAM (`gpu_bytes().total`) | `2,634.52 MiB` | **`2,634.71 MiB`** | `<= 2,635 MiB` |
| Foliage VRAM breakdown | `245.5 MiB` | **`245.73 MiB`** (`resident 206.27`, `selector 31.19`) | — |
| Streamed Hero meshes (26 s flight) | `112` | **`148`** | — |

### Visual Inspection

- Inspected 8-tree grove approach stills (`approach-48.png`, `approach-56.png`) and `Mid -> Hero` windy crossfade stills (`xfade-00-mid.png`, `xfade-05.png`, `xfade-13.png`, `xfade-25.png`, `xfade-36.png`): trunks, branches, leaves, and ground shadows overlap cleanly with zero double-vision wind ghosting.
- Inspected all 8 1,024-tree valley keyframes (`keyframe-0-00.5s.png` through `keyframe-7-24.5s.png`): continuous foliage fill-in across ridge panoramas and close creek runs, crisp planar water reflections, intact shadows, and zero missing foliage or seams. Raw stills remain in gitignored `raw/`.

## Verification & Reviews

- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` on `be6f99345`: **`gate: green`** (`package` 3 s, Rust nextest 343 s / 1560 s budget, `telperion-core --no-default-features`, `node` 27/27 test files / 215/215 tests, `npm run render:build` 0 warnings, `tsc --noEmit` 0 errors).
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --lib foliage_select`: **6 passed, 0 failed**.
- `cargo test --profile ci -p telperion-render --test forest --test forest_continuity --test thinning --test wind_motion --test conformance`: **21 passed, 0 failed**.
- Codex review (`codex/gpt-6.2-sol`, different family): **`<verdict>SHIP</verdict>`** on `be6f99345` after 6 rounds.
