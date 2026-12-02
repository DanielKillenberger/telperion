# Rung 1B Results: Date Palm and Fixed-Seed Continuous Walks (`fn-382`)

- **Branch:** `fn-376-closed-loop-bench-v2-implementation` (local worktree `.worktrees/bench`)
- **Scope:** `bench/` and `.flow/` only. Zero edits to `crates/`, `src/`, `harness/`, `master`, or PR #163.
- **Code rules (R1):** 28 Rust files under `bench/src/`, largest file `bench/src/main.rs` at 397 lines (every file strictly under 400 lines), zero compiler warnings, zero species enums or species-name branches.
- **Unit tests:** `cargo test --manifest-path bench/Cargo.toml --release --features stills` passed `25 passed; 0 failed` (`3.32s`), covering all 20 Rung 1A tests plus age-40 12-seed date palm empirical bounds, Rung 1A woody-species dormancy under the new monocot fields, palm rosette and diamond leaf-base realization, hybrid `oak->palm` and `oak->spruce` mesh realization, and fixed-seed endpoint convergence (`t = 1e-6` and `1 - 1e-6` within `<= 2%`) plus 9-step interior survival across all four pairs.

## What Changed

1. **Continuous monocot / Corner's model physics (`fn-382.1`, R2):** Added three continuous, dormant-at-default fields to `Traits` (`secondary_growth = 1.0`, `cauline_frac = 1.0`, `rosette_leaf_cap = 0.0`). On woody species (`oak`, `spruce`, `birch`, `beech`), all three fields are dormant and `grow()` stays unchanged. On `Traits::palm()` (*Phoenix dactylifera*, sourced from `fn-196/SOURCES.md` and `date-palm.values`), `secondary_growth = 0.0` holds a columnar `primary_radius_m = 0.297 m` stem (`DBH = 59.4 cm`) with zero secondary thickening, `cauline_frac = 0.0` removes side shoots, and `rosette_leaf_cap = 118.0 m^2` transfers living apical fronds cleanly up the moving main-stem apex in `solver.rs` with `max_eps <= 3.7e-16`.
2. **Continuous rosette and diamond leaf-base realization (`fn-382.2`, R3):** `bench/src/rosette.rs` converts the living main stem (`mark_main_stem`) into a `telperion_core::tree::Tree` and delegates apical pinnate fronds, rachises, acanthophylls, withered skirt, and 256 diamond leaf-base boots to `telperion_core::pipeline::executor::expand` (`cauline = 0.0`, `shell_depth = 1.0`), dormant when `rosette_fronds == 0 && leaf_bases == 0`.
3. **Fixed-seed continuous walks and continuity fixes (`fn-382.3`, R4-R5):** `bench/src/walk.rs` implements `Traits::lerp` (using log-scale geometric blending on multi-decade scale traits `fine_shoot_leaf_m2`, `primary_radius_m`, `fine_shoot_len_m`) and smooth family blending (`blend_visual_family`). Fixed five concrete continuity cliffs exposed during testing and Opus review:
   - Cohort aging in `pass2.rs` now scales surviving `shoot_count` and `wood_vol` continuously with `surv = (leaf_years - age_c).clamp(0, 1)`, eliminating the `t = 0+` slot-blocking jump when `leaf_years` leaves `1.0`.
   - `trait_curves.rs` drops `.round()` on `ring_n`, and `spray.rs` scales composite conifer fronds continuously with `target_area / base_area` instead of a hard `5e-4` cutoff.
   - `explicit.rs` spreads rosette leaf area across a continuous crown dome whose radius approaches `0` smoothly as `a_ros -> 0`, preventing single-voxel self-shading black holes without shifting woody `t = 0+` endpoints.
   - `propose.rs` retains smooth orthotropic heading on low-PA relay forks for excurrent/monocot hybrids (`0.0` dormant on all five endpoints), eliminating the `oak->spruce` `t = 0.75` flat shrub collapse and `oak->palm` stem kink / height jump.
   - `adapter.rs` now keys `family.skeleton.seed = *seed as u32` per seed so palm seeds `1001`, `1007`, and `1012` generate distinct crowns.

## Five-Species 12-Seed Realization Benchmark (Age 40, Single-Threaded CPU)

Measured via `./bench/target/release/telperion-bench realize-bench` (`raw/realize-bench.txt`):

| Species | Grow med ms (`< 80`) | Bare real ms | Leafed real ms (`< 15`) | Total med ms (`< 100`) | Med curve pts | Max leaf inst | Status |
|---|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 24.4 | 2.6 | 12.1 | 36.5 | 20,018 | 32,000 | PASS |
| Norway spruce | 45.3 | 4.0 | 13.5 | 59.3 | 27,678 | 32,000 | PASS |
| Silver birch | 33.0 | 4.0 | 12.8 | 46.3 | 30,916 | 32,000 | PASS |
| European beech | 66.6 | 5.7 | 15.0 | 81.7 | 47,509 | 32,000 | PASS |
| Date palm (*P. dactylifera*) | 3.5 | 11.9 | 11.8 | 15.4 | 7,626 | 6,554 | PASS |

- **Date palm 12-seed grow scorecard (`raw/palm-12seed.txt`):**
  - Age 20: `1.4 ms`, `21` segs, `H = 8.4 m`, `DBH = 59.4 cm`, `Leaf = 118.0 m^2`, `MaxEps = 3.5e-16`, `0/12` collapses.
  - Age 40: `3.1 ms`, `41` segs, `H = 16.3 m` (sourced A1 `12-18 m`), `DBH = 59.4 cm` (sourced P7 `52-65 cm`), `Leaf = 118.0 m^2` (Zaid & de Wet 2002 `80-150 m^2`), `0` laterals, `4.8 MiB` RSS, `MaxEps = 3.5e-16`, `0/12` collapses.

## Fixed-Seed Continuous Walk Summary (Seed 1001, Age 40)

All 44 measured rows across the four pairs (`t = 0, 1e-5, 0.125, ..., 1 - 1e-5, 1.0`, `raw/walk-numeric.txt` and `raw/walk-stills.txt`) stay alive (`0` collapses), conserve carbon (`max_eps <= 7.9e-15`), and satisfy `<= 2%` endpoint convergence at `1e-6` and `1 - 1e-6`:

| Walk pair | H across `0.00 -> 0.25 -> 0.50 -> 0.75 -> 1.00` (m) | Leaf area across strip (m^2) | Total time across strip (ms) | Visual sheet |
|---|---|---|---|---|
| Oak -> Spruce | `12.1 -> 14.5 -> 13.2 -> 11.2 -> 10.4` | `184 -> 375 -> 436 -> 346 -> 261` | `40.3 -> 65.9 -> 75.0 -> 71.5 -> 56.8` | `walk-oak-spruce.jpg` |
| Oak -> Birch | `12.1 -> 12.6 -> 13.4 -> 14.3 -> 14.5` | `184 -> 194 -> 203 -> 205 -> 163` | `38.1 -> 41.1 -> 44.3 -> 46.1 -> 41.1` | `walk-oak-birch.jpg` |
| Beech -> Spruce | `9.5 -> 10.3 -> 10.9 -> 11.0 -> 10.4` | `389 -> 517 -> 462 -> 351 -> 261` | `82.5 -> 101.9 -> 101.8 -> 71.6 -> 60.2` | `walk-beech-spruce.jpg` |
| Oak -> Date Palm | `12.1 -> 15.4 -> 16.0 -> 15.9 -> 16.3` | `184 -> 245 -> 154 -> 111 -> 118` | `38.3 -> 33.2 -> 19.8 -> 17.7 -> 15.2` | `walk-oak-palm.jpg` |

## Visual Evaluation and Known Rung 2 (`crates/`) Handoff Items

Two rounds of Claude Opus (`--effort high`) evaluation ran against the committed palm references and PR #163 (`raw/opus-r1b.md`, `raw/opus-r1b-round2.md`), followed by the final round-2 polish pass:

- **Date palm (`sheet-palm-40.jpg`):** Opus confirmed it meets and beats PR #163 on frond arch/dome silhouette, gentle trunk curve, and clear diamond leaf-base lattice, at `15.4 ms` total age-40 time.
- **Walk strips (`walk-*.jpg`):** `oak->birch` passed cleanly in both rounds; `oak->spruce` eliminated the `t = 0.75` shrub collapse (now upright `11.2 m`); `oak->palm` eliminated the `t = 0.50/0.75` stem kink, height jump (`12.1 -> 15.4 -> 16.0 -> 15.9 -> 16.3 m`), and frond shell-culling.
- **Known material/rendering items carried to Rung 2 (`crates/`):**
  - `beech->spruce` mid-walk (`t = 0.25..0.75`) keeps a cool blue-grey sky sheen on flat horizontal leaves where `european-beech.values`'s dark albedo interacts with `norway-spruce.values`'s high thickness and `telperion-render`'s sky reflection.
  - Palm trunk bark colour (`date-palm.values` pinkish-tan vs dark grey-brown reference), smoother root-base collar blend, and dark palm leaflet backfaces live in `crates/telperion-core/presets/date-palm.values` and `crates/telperion-render`.
  - Palm per-seed height and frond-count variance is currently subtle because `rosette_fronds = 42` in `date-palm.values` is fixed per preset rather than coupled to `BenchTree` apical vigor.
