---
id: fast-valley-startup-and-lazy-bearer-streaming
title: Fast 1,024-tree valley startup, core grower hot-loop optimization, and 1080p60 showcase verification
after: shared-gpu-curve-arena-forest-wood
---

## Problem

On `integration/view-evaluated-forest` (`ea2a9a8fe`, AMD Ryzen 9 5950X 16c/32t), building the 1,024-unique-tree valley (`forest_flythrough`) takes **`28.9 s`** (`valley_profile`: `29.48 s` total). Profiling pinpointed four concrete bottlenecks:

1. **Uncached `BandShares::of` on the main thread (`6.3 s` / `93.7%` of `add_tree_streaming`):** `ForestTree::pack` recomputes `BandShares::of(&mesh.foliage.element)` (`256` barycentric centroids × `33` bins per triangle) for every placed tree (`1,024×`) even though `FoliageArena::ElementBucket` already deduplicates elements by content hash (`4` unique elements in the valley).
2. **32-tree batch barriers + serialized `add_tree_streaming` (`21.47 s` grow wall + `6.76 s` serial add vs `7.01 s` ideal 32-thread CPU):** `forest_flythrough::build` spawns 32-tree batches with a hard barrier per batch (31 threads idle waiting on the slowest `861 ms` Norway Spruce) and then runs `add_tree_streaming` serially on the main thread while all workers sit idle.
3. **`telperion-core` `solve_sections` + `solve_mechanical_section` (`195.9 ms` / `36.7%` of age-68 Norway Spruce `grow_to`):** Across `398` annual solver probes (`3.40M` mechanical checks, `964K` `fp1` hits), `solve_sections_with_scratch` allocates fresh `t_final`/`s_final` `Vec<f64>`s on every probe and `solve_mechanical_section` invokes software `libm::cbrt` + `sqrt` up to `3×` per `fp1` hit where algebraic `m2 <= cap_coeff * t^3` and `cbrt(m2 * inv_cap_coeff)` avoid redundant transcendentals.
4. **Per-segment `Vec<Vec<Cohort>>` allocations in `run_pass2b_turnover` (`34.7 ms`) and redundant 3×3 work in `sag_into` (`~126 ms`):** `run_pass2b_turnover` allocates `n` separate heap `Vec<Cohort>`s every year (`~250K` alloc/free pairs per mature tree) only to flatten them back into `arena.cohorts`, and `sag_into` recomputes `mat_vec(&r_parent, d_unbent)` and identity `mat_mul` across every segment every year.

## Requirements

- **R1 (`ElementBucket` element-metric caching & `BandShares::of` prefix sum):**
  - Cache `BandShares` and `leaf_radius` inside `FoliageArena::ElementBucket` when an `Element` is first interned so `ForestTree::pack` computes them once per unique element instead of once per tree.
  - Replace the inner `bins[from..].iter_mut()` loop in `BandShares::of` with a single bin increment + 32-step cumulative sum, preserving existing `BandShares` tests and accuracy.
- **R2 (`telperion-core` annual growth hot loops — zero botanical shortcuts):**
  - Reuse `t_final`/`s_final` scratch buffers in `SectionScratch` during solver probes (materializing owned `SectionSolve` buffers only when needed / for the winning scale) and optimize `solve_mechanical_section` algebraically (`m2 <= cap_coeff * t^3` checks, `t_mech` directly from `m2 * inv_cap_coeff`, fast deterministic Newton-refined cube root where exact within tolerance).
  - Replace `Vec<Vec<Cohort>>` in `run_pass2b_turnover` / `deficit` / `engine` / `apply_commit` with flat contiguous cohort storage (`FlatCohorts`) with zero per-segment heap allocations.
  - Eliminate redundant `mat_vec`, identity `mat_mul`, and unnecessary `settle_fall` transcendentals in `sag_into`.
  - Keep all `telperion-core` tests (default and `--no-default-features`), `generation_limit_guard`, carbon/hydraulic/mechanical conservation invariants, and single-tree `drawn` fidelity green; no artificial limits or growth shortcuts.
- **R3 (Work-stealing + pipelined valley build in `forest_flythrough`):**
  - Replace 32-tree barrier batches in `forest_flythrough::build` with a shared dynamic work-stealing pool over all `specs` (preserving exact deterministic `0..specs.len()` tree IDs and `sessions` order) pipelining completed trees directly into `forest.add_tree_streaming` on the main thread with bounded in-flight memory.
- **R4 (Measured startup speedup & 1080p60 showcase verification — Goal G2 & G3):**
  - Achieve **`>= 30%` reduction** in 1,024-tree valley build wall time vs the `28.9 s` baseline (targeting `<= 18.0 s`, expected `< 10 s`) AND measurable single-tree `grow_to(age)` CPU speedup across all 4 valley species (`>= 20%` on age-68 Norway Spruce).
  - Re-record the 26 s `1920×1080@60` showcase MP4 (`demos/telperion-forest-flythrough-1080p60.mp4`) with `--video` on top of the shared GPU `ForestCurveArena` + fast valley startup, verifying `<= 16.6 ms` mean GPU frame time and visually inspecting extracted stills across the flight with zero regressions.
  - Pass `cargo fmt --all -- --check`, `generation_limit_guard`, `compile_size`, Codex review (`<verdict>SHIP</verdict>`), local `scripts/gate.py`, and CI on `integration/view-evaluated-forest`.

## Boundaries

- Does not change botanical growth laws, species presets, or tree placement/seeds/ages in `landscape_specs`.
- Does not introduce impostors, archetype cloning, artificial growth caps, or species/anatomy branches in `telperion-render`.
- Keeps `demos/telperion-forest-flythrough-1080p60.mp4` gitignored on disk (local showcase deliverable, never committed to git).
