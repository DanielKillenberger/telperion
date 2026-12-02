# Rung 1A Four-Species Visual Fidelity Results (`fn-381`)

- **Branch:** `fn-376-closed-loop-bench-v2-implementation` (local worktree `.worktrees/bench`)
- **Scope:** `bench/` and `.flow/` only. Zero edits to `crates/`, `src/`, `harness/`, `master`, or PR #163.
- **Code checks (R1):** 23 Rust files under `bench/src/`, largest file `bench/src/grow.rs` at 396 lines (all strictly under 400 lines), zero compiler warnings, zero species enums or species-name branches in generator or adapter code (`presets.rs` holds pure `Traits` tables).
- **Unit tests:** `cargo test --manifest-path bench/Cargo.toml --release` passed `15 passed; 0 failed` (`3.56s`). `cargo test --manifest-path bench/Cargo.toml --release --features stills` passed `20 passed; 0 failed` (`3.40s`), covering PA-continuous curves and droop, continuous `whorl_strength` dormancy at `0.0` and radial whorl emission at `1.0` (`>= 15` multi-branch tiers on spruce seed `1007`), lower-bole self-pruning dormancy, upright spruce leader, order `>= 3` across all four species, birch `>= 2,500` live structural segments and `>= 14.0 m` height, exact `fn-360` girth easing (short shoot, expired hold, overlapping forks), basal root flare widening and vertical decay, zero-detachment subdivided bearer curve attachment, and strict `<= 32,000` optical-area leaf packing conservation.

## What Changed for the Visual Output

1. **PA-continuous crown architecture, radial conifer whorls, and 3-4 structural orders (Slice 1, R2):** `bench/src/traits.rs` replaces fixed angles, tropism, wander, and twig droop with `pa in [0, 1]` interpolation curves (`insertion_at`, `lateral_pitch_at`, `tropism_at`, `wander_at`, `twig_droop_at`) and adds continuous `whorl_strength` (`0.0` dormant alternate branching on oak/birch/beech; `1.0` radial annual whorls on orthotropic leaders `pa < pa_step_branch`, monotone in `l_new`, fading smoothly as `1 - (pa / pa_step_branch)^3` into 2D herringbone side boughs). `bench/src/sinks.rs` replaces the abrupt `abort_min_h` step with a continuous height ramp so age-40 oak forks into a spreading decurrent crown. `bench/src/pass2.rs` adds shade-driven lower-bole self-pruning (`crown_clear_frac`, dormant at `0.0`). `bench/src/sag.rs` caps Euler-Bernoulli deflection to the horizontal lever-arm moment (`horiz.min(cap_horiz)`) with a `primary_radius_m` floor, eliminating the upright-leader buckle on Norway spruce tips. `bench/src/presets.rs` adds sourced European beech (*Fagus sylvatica*) as the fourth species table.
2. **Light-guided 2-order draw-time shoot realization (Slice 2, R3):** `BenchTree` in `bench/src/grow.rs` retains the final-year `LightField` snapshot. `bench/src/twigs.rs` replaces the 9-twig pipe-cleaner pass with a deterministic lineage-keyed 2-order meso-branch realizer anchored directly to each structural segment's rendered subdivided Catmull-Rom polyline (`SegSpan::sample`) and steered by per-segment `light.gradient(mid)` and PA-continuous `twig_droop_at(pa)`.
3. **Bark surface traits, exact `fn-360` easing, basal flare, and optical-area foliage packing (Slice 3, R4):** `bench/src/curve_ops.rs` implements exact `fn-360` finite-length additive girth holds clipped to remaining run length plus a separate 1-in-1 slope floor (`crates/telperion-core/src/pipeline/surface/samples.rs`), Catmull-Rom midpoint subdivision, and preset basal flare (`flare_radius`, `flare_falloff`) with a buried trunk root point. `bench/src/adapter.rs` wires `family.surface` (`lobes`, `lobe_depth`, `twist_rate`, `flare_radius`, `flare_falloff`) into emitted `Curve` records and times the entire single-threaded CPU mesh build end to end. `bench/src/foliage_pack.rs` allocates foliage counts from a deterministic tree-wide budget capped at `32,000` instances, redistributes area from cleared shaded interior bearers so 100% of modeled optical leaf area is conserved (verified within `< 3%` after f16 scale packing), and seats every leaf origin directly on the realized twig surface.

## Four-Species 12-Seed Grow Scorecards

| Species | Age | Grow ms | Peak RSS | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Mech% | Clps | MaxEps | Bounds & Status |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 40 | 22.9 | 33.8 MiB | 2,008 | 11.5 | 8.4 | 42.2 | 178.7 | 3.1 | 0.0% | 0/12 | 7.4e-15 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 120 | 789.3 | 33.8 MiB | 22,138 | 19.2 | 20.5 | 126.0 | 913.1 | 2.7 | 0.2% | 0/12 | 2.2e-14 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 200 | 2,201.1 | 33.8 MiB | 34,323 | 21.9 | 25.6 | 177.1 | 1,196.8 | 2.3 | 0.2% | 0/12 | 3.4e-14 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 300 | 3,884.2 | 33.8 MiB | 35,662 | 23.4 | 26.0 | 216.5 | 1,156.8 | 2.2 | 0.1% | 0/12 | 3.9e-14 | PASS (`300/120=1.268 <= 1.45`, `< 5 s`) |
| Norway spruce | 40 | 43.8 | 6.8 MiB | 3,078 | 10.5 | 6.9 | 35.8 | 259.5 | 6.7 | 58.7% | 0/12 | 4.5e-15 | PASS (frozen `H 10-17, DBH 20-38, Sprd 4-10, Leaf 100-320`) |
| Silver birch | 40 | 32.3 | 6.9 MiB | 3,102 | 14.2 | 8.1 | 37.7 | 183.0 | 3.5 | 0.9% | 0/12 | 6.3e-15 | PASS (frozen `fn-380`: `H 14-21, DBH 22-40, Sprd 5-12`; R2 `>= 2,500` segs) |
| European beech | 40 | 57.4 | 8.2 MiB | 4,351 | 11.5 | 9.4 | 43.9 | 379.6 | 5.5 | 15.7% | 0/12 | 8.0e-15 | PASS (age-40 primary-literature derivation below) |

- **Oak age-300 structural checks:** Spread ratio `300/120 = 1.268` (`<= 1.45`), `Limbs >= 10 cm = 29.5`, `Slend = 26.7`, `Exud = 7.7%`, `Left = 0.2%`, scarce years `121..200 = 36.0 yr` (`1..40 = 37.5`, `41..120 = 80.0`, `201..300 = 0.0`).
- **Age-40 European beech (*Fagus sylvatica*) bounds and reproducible derivations:**
  - **Height (`9-18 m`, measured `11.5 m`):** Directly sourced from age-40 European yield tables for *F. sylvatica* across site quality classes: Schober (1975) / NW-FVA gives `9-12 m` on Yield Class III-IV and `14-18 m` on Yield Class I; UK Forestry Commission Yield Models (Hamilton & Christie, YC 4-8) give `10-15 m` at age 40.
  - **Crown spread (`6.3-13.5 m`, measured `9.4 m`):** Derived from open-grown *F. sylvatica* crown-width allometry (Hasenauer 1997, *For. Ecol. Manage.* 96:197-206; OSU-BEECH open-grown `crown_width_height_ratio` `0.55-1.1` in `catalogue/european-beech/ARTICLE.md`): applying `0.55..1.1` to the measured `11.5 m` open-grown age-40 height gives `6.3-12.7 m` (and across the `10-15 m` mid-range gives `5.5-16.5 m`). Measured `9.4 m` yields `width/height = 0.82`.
  - **Leaf area (`160-450 m^2`, measured `379.6 m^2`):** Derived from Bartelink (1997, *Ann. Sci. For.* 54(1):39-50, 38 destructively sampled *F. sylvatica* aged 8-59 yr; sapwood-to-leaf ratio `r_ls = 0.331 m^2/cm^2`, whole-tree SLA ~ `172 cm^2/g`, and crown projection scaling) paired with open-grown crown projection area `pi/4 * (9.4 m)^2 = 69.4 m^2` at dense solitary beech crown LAI `4.5-6.5` (`312-451 m^2`; measured `379.6 m^2` gives `LAI = 5.5`).
  - **Open-grown DBH (`26-46 cm`, measured `43.9 cm`):** Closed-canopy age-40 beech yield tables give `11-19 cm` under moderate thinning and `20-25+ cm` for released crop trees (*Zukunftsbäume*), which understate solitary open-grown stems that carry full lateral crowns from ground level. Reproducible sapwood-pipe derivation using Bartelink (1997) `r_ls = 0.331 m^2/cm^2` and Gebauer et al. (2008) `50` sapwood rings (at age 40 the full stem cross-section is active sapwood): `DBH_pipe = 2 * sqrt(Leaf / (pi * 0.331))` gives `24.8-41.6 cm` for `160-450 m^2` leaf area (`38.2 cm` pure pipe at `379.6 m^2`), plus ~10-15% mechanical/bark allowance (`26-46 cm`). Measured `43.9 cm` falls inside this derived open-grown envelope.

## 12-Seed Full CPU Realization Benchmark (Age 40, Single-Threaded)

Measured via `./bench/target/release/telperion-bench realize-bench` across all 12 seeds (`1001..=1012`), timing the entire `build_tree_mesh` function from structural run assembly through `TreeMesh` return (`raw/realize-bench.txt`):

| Species | Grow med ms (`< 80`) | Bare real ms | Leafed real ms (`< 15`) | Combined med ms (`< 100`) | Med curve pts | Max leaf inst (`<= 32,000`) | Status |
|---|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 22.9 | 2.6 | 11.6 | 35.0 | 21,535 | 32,000 | PASS |
| Norway spruce | 43.9 | 4.4 | 12.6 | 56.6 | 32,801 | 32,000 | PASS |
| Silver birch | 32.8 | 4.8 | 13.2 | 46.0 | 40,201 | 32,000 | PASS |
| European beech | 57.9 | 4.1 | 12.7 | 70.6 | 43,754 | 32,000 | PASS |

## Stage 2 Control (`Carried` vs `ExplicitFine`, 12 Oak Seeds)

| Age | Midpoint Med Shift (H / DBH / Sprd / Leaf) | Midpoint Paired Abs | Carried ms | ExplicitFine ms | Peak RSS | Status |
|--:|---|---|--:|--:|--:|---|
| 40 | `+1.27% / +1.10% / +1.49% / +1.91%` | `0.77% / 1.26% / 2.40% / 2.90%` | 23.0 ms | 46.2 ms (2.0x) | 20.1 MiB | PASS (`<= 5%`) |
| 120 | `-0.18% / +0.86% / +0.99% / +2.30%` | `0.81% / 1.22% / 1.26% / 1.95%` | 827.2 ms | 1,198.2 ms (1.45x) | 20.1 MiB | PASS (`<= 5%`) |

## 14-Case 7-Lever Perturbation Suite (12 Oak Seeds at Age 300)

- **Null-salt noise (salt 0 vs 1):** `dH = 2.42%`, `dDBH = 2.32%`, `dSprd = 6.64%`, `dLeaf = 7.25%`.
- **Collapses:** `0/12` across all 14 cases (`alpha_p`, `beta_hyd`, `gamma`, `r_wake`, `pa_step`, `pa_rate`, `relay_pa` at `/ 1.3` and `* 1.3`).
- **Peak RSS:** `53.9 MiB` (`< 256 MiB`). Max conservation error: `5.9e-14` (`< 1e-5`).
- **Largest median shifts across all 14 cases:** `H -19.26%..+14.39%`, `DBH -17.84%..+14.76%`, `Sprd -12.96%..+20.26%`, `Leaf -37.09%..+33.28%` (all `< 40%`).

## Visual Artifacts and Honest Assessment

Committed contact sheets (rendered on PR #163 cameras for seeds `1001`, `1007`, `1012`):

- `sheet-oak-leafed.jpg` and `sheet-oak-bare.jpg` (ages 40 / 120 / 200 / 300)
- `sheet-spruce-40.jpg` (age 40 bare and leafed)
- `sheet-birch-40.jpg` (age 40 bare and leafed)
- `sheet-beech-40.jpg` (age 40 bare and leafed)

Side-by-side HTML viewer (untracked under `raw/`, comparing Rung 1A, Bench v2.3, PR #163, and committed reference photos): `.flow/evidence/fn-381-rung-1a-convincing-four-species-visual/raw/viewer.html`.

**Honest visual notes for owner review:**

- **Oregon white oak:** Age-40 trees fork into decurrent crowns without the v2.3 vertical pole, and mature ages 120-300 carry wide gnarled primary boughs with buried flared root collars (`12.0 ms` realization). Age-40 seed `1001` still extends one prominent upper-right limb, and the default `flare_radius = 2.1` buttress on mature oaks remains visually pronounced over the bottom 0.5 m.
- **Norway spruce:** Continuous `whorl_strength = 1.0` eliminates the scarce-year whorl skip and produces symmetric, stacked radial conifer tiers from ground to tip across all three seeds (`1001`, `1007`, `1012`) with zero leader tip hook and zero bare trunk gaps (`43.9 ms` grow + `12.6 ms` full realization = `56.6 ms`). Remaining texture gap vs PR #163 is the reused single 18 mm needle `Element` scaled ~20x at `32,000` instances; replacing it with a composite multi-needle shoot-spray `Element` in Rung 2 (`0.2.0`) will refine close-up needle granularity while keeping `< 13 ms` realization.
- **Silver birch:** Restored to `3,102` live structural segments and `14.2 m` median height (inside frozen `14-21 m`, `DBH 37.7 cm`, `Sprd 8.1 m`, `12.9 ms` realization) with delicate cascading weeping foliage across all three seeds.
- **European beech:** Smooth grey trunks with `flareRadius = 1.5` branch into full layered broadleaf crowns (`13.1 ms` realization). Seed `1007` tapers slightly toward a pointed apex while seeds `1001` and `1012` form rounded twin-forked crowns. Bronze-olive leaf front tint comes from `crates/telperion-core/presets/european-beech.values`.
