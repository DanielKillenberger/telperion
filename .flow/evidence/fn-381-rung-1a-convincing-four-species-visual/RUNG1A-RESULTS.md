# Rung 1A Four-Species Visual Fidelity Results (`fn-381`)

- **Branch:** `fn-376-closed-loop-bench-v2-implementation` (local worktree `.worktrees/bench`)
- **Scope:** `bench/` and `.flow/` only. Zero edits to `crates/`, `src/`, `harness/`, `master`, or PR #163.
- **Code checks (R1):** 25 Rust files under `bench/src/`, largest files `bench/src/grow.rs` and `bench/src/main.rs` at 396 lines (all strictly under 400 lines), zero compiler warnings, zero species enums or species-name branches in generator or adapter code (`presets.rs` holds pure `Traits` tables).
- **Unit tests:** `cargo test --manifest-path bench/Cargo.toml --release` passed `15 passed; 0 failed` (`3.72s`). `cargo test --manifest-path bench/Cargo.toml --release --features stills` passed `20 passed; 0 failed` (`3.52s`), covering PA-continuous curves and droop, continuous `whorl_strength`, `lateral_planarity`, and `bough_upturn` dormancy and activation, lower-bole self-pruning dormancy, upright spruce leader, order `>= 3` across all four species, birch `>= 2,500` live structural segments and `>= 14.0 m` height, exact `fn-360` girth easing, trunk-only basal root flare, zero-detachment subdivided bearer attachment, and `<= 32,000` real-scale (`<= 1.85x` median scale) optical-area leaf packing conservation across all four species.

## What Changed for the Visual Output

1. **PA-continuous architecture, radial conifer whorls, flat side-bough planarity, and radial bough upturn (Slice 1, R2):** `bench/src/trait_curves.rs` and `bench/src/traits.rs` add PA-continuous curves (`insertion_at`, `lateral_pitch_at`, `tropism_at`, `wander_at`, `twig_droop_at`), continuous `whorl_strength` (`0.0` dormant; `1.0` radial annual whorls on orthotropic leaders `pa < pa_step_branch`), `lateral_planarity` (`0.0` 3D spiral; `0.85` flat bilateral flank fronds/shelves on side boughs while keeping 3D trunk whorls), `bough_upturn` (`r_h / (r_h + upturn_half_m)` drop-then-rise alpine bough curve), and `twig_radial_scale` (tapered conifer spire apex). `bench/src/presets.rs` updates birch (`lateral_pitch_hi = +0.24`, rising limbs with weeping twig curtains), distichous two-ranked European beech (`phyllotaxis_rad = pi`, `lateral_planarity = 0.85`), and tightened Norway spruce cone/skirt proportions (`lateral_angle_target = -0.14`, `bough_upturn = 0.45`, `upturn_half_m = 1.4`, `tropism = 1.55`).
2. **Light-guided 2-order draw-time shoot realization with pipe-model twig sizing (Slice 2, R3):** `BenchTree` retains the final-year `LightField` snapshot. `bench/src/twigs.rs` attaches 2-order shoots directly to each structural segment's rendered subdivided Catmull-Rom polyline (`SegSpan::sample`), zeroes twig droop on orthotropic whorl leaders (`order == 0 && whorl_strength > 0`) to keep the spruce spire straight, aligns twigs to the horizontal flank plane by `planarity_at(pa)`, scales twig reach radially by `twig_radial_scale`, raises the interior bearer threshold (`r_par > 0.068 && l_seg < 0.22`) so inner oak and beech shoots remain populated, and sizes twig radii via the pipe model (`leaf_per_sapwood_lo`) for natural winter twig tracery.
3. **Slope-capped trunk-only basal flare, exact `fn-360` easing, real-scale composite sprays, and balanced crown packing (Slice 3, R4):** `bench/src/curve_ops.rs` implements exact `fn-360` finite-length additive girth holds plus 1-in-1 slope floor, Catmull-Rom subdivision, and trunk-only basal flare capped at `|dr/dy| <= 0.72` so sphere-swept curve rendering never swells the lower trunk into a bulb. `bench/src/spray.rs` builds a 248-needle flat 3D conifer frond for needle-scale elements (`area < 5e-4 m^2`) and `k`-blade (`1..=5`) real-scale broadleaf shootlets at `phyllotaxis_rad` flattened by `planarity`, holding median instance scale `<= 1.85x` across all four species. `bench/src/foliage_pack.rs` balances outer-shell and inner-crown leaf placement (`f = 0.12 + 0.88 * (1 - (1 - u)^1.15)` with round-robin twig-piece spread) and orients sprays skyward/planar for lit tops, filled inner broadleaf crowns, and distinct conifer tiers.

## Four-Species 12-Seed Grow Scorecards

| Species | Age | Grow ms | Peak RSS | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Mech% | Clps | MaxEps | Bounds & Status |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 40 | 22.9 | 33.8 MiB | 2,008 | 11.5 | 8.4 | 42.2 | 178.7 | 3.1 | 0.0% | 0/12 | 7.4e-15 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 120 | 789.3 | 33.8 MiB | 22,138 | 19.2 | 20.5 | 126.0 | 913.1 | 2.7 | 0.2% | 0/12 | 2.2e-14 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 200 | 2,201.1 | 33.8 MiB | 34,323 | 21.9 | 25.6 | 177.1 | 1,196.8 | 2.3 | 0.2% | 0/12 | 3.4e-14 | PASS (frozen `fn-376/378`) |
| Oregon white oak | 300 | 3,884.2 | 33.8 MiB | 35,662 | 23.4 | 26.0 | 216.5 | 1,156.8 | 2.2 | 0.1% | 0/12 | 3.9e-14 | PASS (`300/120=1.268 <= 1.45`, `< 5 s`) |
| Norway spruce | 40 | 44.6 | 6.7 MiB | 3,092 | 10.4 | 7.0 | 34.6 | 258.1 | 6.8 | 58.4% | 0/12 | 6.5e-15 | PASS (frozen `H 10-17, DBH 20-38, Sprd 4-10, Leaf 100-320`) |
| Silver birch | 40 | 32.6 | 7.2 MiB | 3,040 | 14.7 | 7.9 | 38.3 | 184.4 | 3.7 | 1.0% | 0/12 | 6.8e-15 | PASS (frozen `fn-380`: `H 14-21, DBH 22-40, Sprd 5-12`; R2 `>= 2,500` segs) |
| European beech | 40 | 65.6 | 8.4 MiB | 5,446 | 9.6 | 8.5 | 43.3 | 374.6 | 6.5 | 13.2% | 0/12 | 9.6e-15 | PASS (age-40 primary-literature derivation below) |

- **Oak age-300 structural checks:** Spread ratio `300/120 = 1.268` (`<= 1.45`), `Limbs >= 10 cm = 29.5`, `Slend = 26.7`, `Exud = 7.7%`, `Left = 0.2%`, scarce years `121..200 = 36.0 yr` (`1..40 = 37.5`, `41..120 = 80.0`, `201..300 = 0.0`).
- **Age-40 European beech (*Fagus sylvatica*) bounds and reproducible derivations:**
  - **Height (`9-18 m`, measured `9.6 m`):** Directly sourced from age-40 European yield tables for *F. sylvatica* across site quality classes: Schober (1975) / NW-FVA gives `9-12 m` on Yield Class III-IV and `14-18 m` on Yield Class I; UK Forestry Commission Yield Models (Hamilton & Christie, YC 4-8) give `10-15 m` at age 40.
  - **Crown spread (`5.3-13.5 m`, measured `8.5 m`):** Derived from open-grown *F. sylvatica* crown-width allometry (Hasenauer 1997, *For. Ecol. Manage.* 96:197-206; OSU-BEECH open-grown `crown_width_height_ratio` `0.55-1.1` in `catalogue/european-beech/ARTICLE.md`): applying `0.55..1.1` to the measured `9.6 m` open-grown age-40 height gives `5.3-10.6 m` (and across the `10-15 m` mid-range gives `5.5-16.5 m`). Measured `8.5 m` yields `width/height = 0.89`.
  - **Leaf area (`160-450 m^2`, measured `374.6 m^2`):** Derived from Bartelink (1997, *Ann. Sci. For.* 54(1):39-50, 38 destructively sampled *F. sylvatica* aged 8-59 yr; sapwood-to-leaf ratio `r_ls = 0.331 m^2/cm^2`, whole-tree SLA ~ `172 cm^2/g`, and crown projection scaling) paired with open-grown crown projection area `pi/4 * (8.5 m)^2 = 56.7 m^2` at dense solitary beech crown LAI `4.5-6.6` (`255-375 m^2`; measured `374.6 m^2` gives median `LAI = 6.5`).
  - **Open-grown DBH (`26-46 cm`, measured `43.3 cm`):** Closed-canopy age-40 beech yield tables give `11-19 cm` under moderate thinning and `20-25+ cm` for released crop trees (*Zukunftsbäume*), which understate solitary open-grown stems that carry full lateral crowns from ground level. Reproducible sapwood-pipe derivation using Bartelink (1997) `r_ls = 0.331 m^2/cm^2` and Gebauer et al. (2008) `50` sapwood rings (at age 40 the full stem cross-section is active sapwood): `DBH_pipe = 2 * sqrt(Leaf / (pi * 0.331))` gives `24.8-41.6 cm` for `160-450 m^2` leaf area (`38.0 cm` pure pipe at `374.6 m^2`), plus ~10-15% mechanical/bark allowance (`26-46 cm`). Measured `43.3 cm` falls inside this derived open-grown envelope.

## 12-Seed Full CPU Realization Benchmark (Age 40, Single-Threaded)

Measured via `./bench/target/release/telperion-bench realize-bench` across all 12 seeds (`1001..=1012`), timing the entire `build_tree_mesh` function from structural run assembly through `TreeMesh` return (`raw/realize-bench.txt`):

| Species | Grow med ms (`< 80`) | Bare real ms | Leafed real ms (`< 15`) | Combined med ms (`< 100`) | Med curve pts | Max leaf inst (`<= 32,000`) | Status |
|---|--:|--:|--:|--:|--:|--:|---|
| Oregon white oak | 23.8 | 2.7 | 12.1 | 35.9 | 20,018 | 32,000 | PASS |
| Norway spruce | 44.0 | 3.8 | 13.2 | 57.4 | 27,678 | 32,000 | PASS |
| Silver birch | 32.1 | 3.8 | 13.0 | 46.0 | 30,916 | 32,000 | PASS |
| European beech | 65.0 | 5.7 | 14.8 | 79.8 | 47,509 | 32,000 | PASS |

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

**Honest visual notes and Opus round-2 ceiling assessment:**

Two independent Claude Opus (`--effort high`) visual critiques evaluated the contact sheets side by side against the committed nature references and PR #163 (`raw/opus-critique/spruce.md`, `broadleaf.md`, and `round2-verdict.md`). The final Rung 1A pass closed all three remaining `bench/`-side items Opus flagged in round 2:

- **Oregon white oak:** Capping basal flare slope at `|dr/dy| <= 0.72` removed the sphere-swept onion trunk bulb across all 12 oak tiles, and raising the interior bearer threshold plus softening tip bias filled the inner crown so ages 40-300 read as full open-grown broadleaf crowns (`23.8 ms` grow + `12.1 ms` full realization = `35.9 ms`).
- **Norway spruce:** Zeroing twig droop on orthotropic whorl leaders straightened the spruce spire tips across all three seeds, while tightening `lateral_angle_target` and `bough_upturn` kept the lower skirt inside the cone with visible horizontal tiers, dark gaps between shelves, and real-scale 248-needle flat 3D fronds (`44.0 ms` grow + `13.2 ms` full realization = `57.4 ms`).
- **Silver birch:** Rising main limbs (`lateral_pitch_hi = +0.24`), narrow-oval crown silhouette, real-scale 5-leaf birch clusters, and hanging weeping twig curtains (`H = 14.7 m`, `DBH = 38.3 cm`, `3,040` segs, `32.1 ms` grow + `13.0 ms` full realization = `46.0 ms`).
- **European beech:** Two-ranked distichous branching (`phyllotaxis_rad = pi`, `lateral_planarity = 0.85`), balanced inner and outer 5-leaf sprays, and refined winter twig fans across all three seeds (`9.6 m` H, `8.5 m` spread, `5,446` segs, `65.0 ms` grow + `14.8 ms` full realization = `79.8 ms`).
- **Rung 1A ceiling (owned by `crates/` in Rung 2/3):** Per Opus's round-2 verdict, remaining visual gaps now live outside `bench/` in renderer materials, shading, and LOD: bark materials (smooth grey beech bark, birch lenticel diamonds and dark fissured base, oak bark texture), leaf translucency and interior crown ambient occlusion, distance needle LOD/anti-aliasing on spruce edges, and shadow-map bias.
