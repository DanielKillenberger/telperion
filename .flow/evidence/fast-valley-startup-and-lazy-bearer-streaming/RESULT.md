# Result — `fast-valley-startup-and-lazy-bearer-streaming`

## Summary

Accelerated 1,024-unique-tree valley startup from **`28.9 s`** to **`13.6 s`** (**`-52.9%` / `2.13×` faster**, beating both `>= 30%` and `<= 18.0 s` targets), cut peak valley RSS from **`8,413 MB`** to **`4,710 MB`** (`-44.0%`), sped up single-tree age-68 Norway Spruce `grow_to` by **`-24.8%`** (`534.1 ms → 401.5 ms`), and re-recorded the 26 s `1920×1080@60` showcase fly-through (`demos/telperion-forest-flythrough-1080p60.mp4`, **`15.01 ms` mean GPU / `67 FPS`**) on top of the shared GPU `ForestCurveArena`.

## Changes

- **R1 (`ElementBucket` caching & `BandShares::of` prefix sum):**
  - Cached `BandShares` and `leaf_radius` inside `FoliageArena::ElementBucket` when an `Element` is first interned (`crates/telperion-render/src/forest/arena/foliage.rs`, `forest/tree.rs`), reducing 1,024 valley `BandShares::of` evaluations (`~6.3 s` serial main-thread CPU) to 4 (`~20 ms`).
  - Replaced the inner `bins[from..]` loop in `BandShares::of` (`crates/telperion-render/src/scene/band.rs`) with a single increment + 32-step cumulative sum.
  - Gated native-only blocking feedback helpers (`has_pending_growth`, `read_blocking`, `read_drawn_triangles_blocking`) with `#[cfg(not(target_arch = "wasm32"))]` so `npm run render:build` compiles with zero warnings.
- **R2 (`telperion-core` annual growth hot loops — zero botanical shortcuts):**
  - `mechanics.rs` & `solver.rs`: Reused `t_final`/`s_final` + `best_t`/`best_s` in `SectionScratch` via O(1) swap across all solver probes (zero per-probe Vec allocations; also reused for `base_full`), pre-packed sequential `BaseGeom` in `AnnualSnapshot`, split `extras`/`base` backward loops, and replaced redundant `sqrt`/`libm::cbrt` checks in `solve_mechanical_section` with exact algebraic `m2 <= cap_coeff * t^3` checks and deterministic 2-step Halley `fast_cbrt_pos`.
  - `arena.rs`, `pass2.rs`, `deficit.rs`, `solver.rs`, `engine.rs`: Replaced `Vec<Vec<Cohort>>` (`~250K` heap alloc/free pairs per mature tree) with flat contiguous `FlatCohorts` + `Arena::commit_flat_cohorts`, and reused `summer.is_main` in `run_pass2b_turnover`.
  - `sag.rs` & `light.rs`: Replaced `atan2`/`sin`/`cos` in `sag_into` with the exact half-angle `delta_el` identity, deterministic small-angle Taylor `sin/cos/exp/atan` (`< 1e-14`), `fast_hypot`, `d_turned` reuse, and identity `mat_mul` skip; added an interior branchless fast path in `LightField::sample_field`.
  - `engine.rs` & `mesh.rs`: Added `GrowthSession::release_growth_scratch()` called automatically when `committed() == horizon`, freeing ~3.7 GB of dead stepping scratch across 1,024 grown sessions.
  - Updated `docs/generation-limits-inventory.json` for the classified numeric/bounds sites.
- **R3 (Work-stealing & physical-core sizing in `forest_flythrough.rs`):**
  - Replaced 32-tree barrier batches with a dynamic `AtomicUsize` work-stealing pool sized to `physical_cores()` (eliminating SMT L2/L3 cache thrashing on 16c/32t hardware: `21.1 s → 13.6 s`), pipelining completed trees directly into `forest.add_tree_streaming` in deterministic `0..1024` order.

## Measured Results (AMD Ryzen 9 5950X 16c/32t)

### 1,024-Tree Valley Startup & Peak Memory

| Metric | Baseline (`ea2a9a8fe`) | After Track 3B | Delta |
| --- | ---: | ---: | ---: |
| 1,024-tree valley build (`--keyframes`) | `28.9 s` | **`13.6 s`** | **`-52.9%` (`2.13×` faster)** |
| 1,024-tree valley build (`--video` run) | `28.9 s` | **`14.8 s`** | **`-48.8%`** |
| Peak process RSS (`maxrss`) | `8,413 MB` | **`4,710 MB`** | **`-44.0%` (`-3.7 GB`)** |
| Wood VRAM (`gpu_bytes().wood_arena`) | `245.73 MiB` | `245.73 MiB` | unchanged (`-55.4%` vs `master`) |

### Single-Thread `GrowthSession::grow_to(68)` (`ci` profile, seed 1042)

| Species (age 68) | Baseline | After R2 | Delta |
| --- | ---: | ---: | ---: |
| `NorwaySpruce` (`30,561` segs) | `534.1 ms` | **`401.5 ms`** | **`-24.8%`** (`solve 241.3→146.0`, `creep 126.8→95.4`) |
| `EuropeanBeech` (`25,631` segs) | `348.7 ms` | **`291.8 ms`** | **`-16.3%`** |
| `SilverBirch` (`11,870` segs) | `184.7 ms` | **`166.1 ms`** | **`-10.1%`** |
| `OregonWhiteOak` (`7,863` segs) | `114.9 ms` | **`104.8 ms`** | **`-8.8%`** |

### Re-Recorded 1080p60 Showcase Video (`demos/telperion-forest-flythrough-1080p60.mp4`)

- `1,560` frames at `1920×1080@60` (`26 s`, `333 MB`, gitignored on disk), `112` Hero meshes streamed smoothly.
- **GPU frame time:** `mean 15.01 ms` (**`66.6 FPS`**, target `<= 16.6 ms`), `p50 14.87 ms`, `p95 21.87 ms`, `max 23.47 ms`, capture wall `38.8 s`.
- **Visual inspection:** Reviewed extracted stills `t1s.png`, `t8s.png`, `t15s.png`, and `t24s.png` — layered misty mountain horizon, crisp GPU-tessellated trunks and limbs down to `14 mm`, clean creek reflections, dense undergrowth, and zero missing wood or seams.

## Checks & Test Counts

- `cargo fmt --all -- --check`: passed
- `cargo test --profile ci -p telperion-core --test generation_limit_guard`: **2 passed, 0 failed, 1 ignored**
- `cargo test --profile ci -p telperion-render --lib compile_size`: **2 passed, 0 failed, 1 ignored**
- `cargo test --profile ci -p telperion-core --no-default-features --lib`: **129 passed, 0 failed, 3 ignored**
- `cargo test --profile ci -p telperion-core --lib`: **467 passed, 0 failed, 34 ignored**
- `cargo test --profile ci -p telperion-render --lib`: **166 passed, 0 failed, 3 ignored**
- `cargo test --profile ci -p telperion-render --test forest --test conformance --test wind_motion`: **16 passed, 0 failed, 1 ignored**
- `cargo test --profile ci -p telperion-render --example forest_flythrough`: **4 passed, 0 failed**
- `npm run render:build`: passed with **0 warnings**
