# Silver Birch (Betula pendula) Third-Species Check and Unified Stills (fn-380)

Child 3 (`af822a853`, branch `fn-376-closed-loop-bench-v2-implementation`, `.worktrees/bench/bench/`) tests a third contrasting species, Silver birch (*Betula pendula*), on the exact same zero-branch continuous engine validated in `fn-378` and `fn-379`, and refreshes all bare and leafed PR #163 stills from one committed SHA for the owner morning viewer.

## 1. Zero-Branch Preset Table and Sourced vs Calibrated Inputs

To keep every `.rs` source file strictly under 400 lines (20 files, largest `light.rs` at 394 lines), the three species value tables (`Traits::oak`, `Traits::spruce`, `Traits::birch`) moved verbatim into `bench/src/presets.rs` (`163` lines; `traits.rs` dropped to `282` lines). Zero code branches, species enums, or engine changes were introduced for birch; `oak` and `spruce` rows are byte-identical to `fn-379` (`b487f3f0a`).

### Sourced *Betula pendula* Physical Constants (`crates/telperion-core/presets/silver-birch.values`)

| Trait | Value | Source |
|---|--:|---|
| `rho_green` | `930.0 kg/m^3` | Lavers 1983 via Niklas & Spatz 2010 (`silver-birch.values:433`) |
| `moe_gpa` | `9.9 GPa` | Lavers 1983 via Niklas & Spatz 2010; Hamilton 1975 (`silver-birch.values:433`) |
| `rho_dry` / `working_stress_mpa` | `510.0 kg/m^3` / `10.5 MPa` | Basic density & green working stress (~MOR/6), Lavers 1983 / Repola 2008 |
| `leaf_per_sapwood_lo/hi` | `0.217 m^2/cm^2` | Reciprocal of `4.6 cm^2/m^2` (Repola 2008 / Holtta et al. 2013 / Lintunen et al. 2011, `silver-birch.values:424-431`) |
| `sapwood_rings_lo/hi` | `40.0` | Diffuse-porous sapwood estimate (Gebauer et al. 2008, `silver-birch.values:428-432`) |
| `lma_c` | `0.0354 kg C/m^2` | SLA `13.55 m^2/kg` (Lintunen et al. 2011) at `0.48` carbon fraction |
| `leaf_years` | `1.0` | Deciduous (Dox et al. 2020, `silver-birch.values:390-392`) |
| `height_scale` | `30.0 m` | Potential height `30 m` (Beck et al. European Atlas, `silver-birch.values:413-416`) |
| `phyllotaxis_rad` | `2.51327412 rad` | 2/5 phyllotactic divergence (`silver-birch.values:401`) |

### Bench-Calibrated Architectural and Physiological Rates (`presets.rs:138-161`)

`p_max = 0.57`, `light_half = 0.17` (shade-intolerant pioneer), `leaf_wet_kg_m2 = 0.16`, `shoot_max_m = 0.74`, `apical_control = 0.66`, `branch_readiness = 3.3`, `pa_step_branch = 0.24`, `pa_aging_rate = 0.008`, `insertion_rad = 0.68`, `lateral_angle_target = 0.55`, `tropism = 0.72`, `phototropism = 0.18`, `wander_rad_per_m = 0.34`, `sympodial_abort = 0.08`, `bud_stock_per_m = 20.0`, `bud_decay_rate = 0.04`, `fine_shoot_len_m = 0.085`, `fine_shoot_leaf_m2 = 0.036`, and `twig_droop = 2.20` are bench-calibrated rather than directly literature-measured.

## 2. Post-Commit Verification (`af822a853`)

All logs below were generated post-commit from `af822a853` inside `telperion-heavy 8 --threads 4` (CPU suites) and `telperion-heavy 12 --gpu 2 --threads 4` (GPU stills) and saved verbatim in `.flow/evidence/fn-380-silver-birch-3rd-species-check-and/raw/` (`unit-tests.txt`, `birch-12seed.txt`, `stills-v23-all3.log`).

### 2.1 Unit Tests (`raw/unit-tests.txt`)

`cargo test --release` passes `10/10` tests in `3.96 s` with `0` warnings on `cargo check --release --all-targets --all-features`. The new test `birch_age40_alive_and_conserves_carbon` verifies Silver birch seed 1001 stays alive to age 40 with `max_eps_flow < 1e-6` and `max_eps_stock < 1e-6`.

### 2.2 Silver Birch 12-Seed Suite (`1001..=1012`, `raw/birch-12seed.txt`)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 20 | 3.0 | 0.5 | 2.5 | 0.1 | 162 | 398 | 8.5 | 3.1 | 17.3 | 41.7 | 5.7 | 0.0 | 0.0 | 1.02 | 0.0% | 100.0% | 1.0% | 3.1% | 0.6%/1.4% | 1.6 | 3.1e-15 |
| 40 | 28.6 | 5.0 | 23.6 | 0.4 | 325 | 1,936 | 14.4 | 7.9 | 33.7 | 139.8 | 3.0 | 1.0 | 46.6 | 1.07 | 0.0% | 100.0% | 1.2% | 7.1% | 0.8%/2.1% | 3.6 | 5.8e-15 |

- Age-40 collapsed count is `0/12`, peak RSS is `5.3 MiB`.
- Every G5 / C2 target passes: `28.6 ms < 50 ms`, `MaxEps 5.8e-15 < 1e-5`, `H 14.4 m` in `14-21 m` (PR #163 age-40 birch is `16.7 m`, age-20 is `9.3 m` vs bench `8.5 m`), `DBH 33.7 cm` in `22-40 cm`, `Sprd 7.9 m` in `5-12 m`, `RSS 5.3 MiB < 64 MiB`.

## 3. Unified Three-Species Stills Inspection (`af822a853`)

All 36 bare and leafed PNG stills were rendered post-commit on `af822a853` (`raw/stills-v23-all3.log`, peak RSS `403.2 MiB`), stitched into four committed contact sheets (`sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`, `sheet-spruce-40.jpg`, `sheet-birch-40.jpg`), and inspected directly:

- `sheet-birch-40.jpg` (`±10 x 20 m` frame so tall 14-17 m birches do not clip; `12,838` to `13,792` curve points, `108,209` to `115,578` leaf instances): Displays a slender chalk-white trunk (`silver-birch` material), ascending primary limbs, and bright yellow-green foliage along drooping carried twigs. Honestly, the primary limbs still read as 3-5 open ascending V-boughs with visible gaps, and the 2-segment `twigs.rs` realization produces short drooping twigs rather than PR #163's multi-meter hanging pendulous curtain (`pendulousLength = 3.0 m`).
- `sheet-oak-bare.jpg` and `sheet-oak-leafed.jpg` (`±8 x 14 m`, `±20 x 30 m`, `±32 x 40 m` PR #163 frames; `70,530` to `97,341` curve points and `160,506` to `198,684` leaf instances at age 300): Post-`fn-379` cell-centered lattice renders match `fn-378`'s qualitative character, with age-40 seed 1007 still showing a dominant central leader and ages 120-300 showing leaf-coated radial boughs with interior scaffold visible.
- `sheet-spruce-40.jpg` (`±8 x 14 m` PR #163 frame; `27,298` to `32,462` curve points, `449,040` to `451,556` needle instances): Straight excurrent leader, tiered whorls with order-2 herringbone twigs, and dense conical foliage fitting cleanly inside the `14 m` frame.

## 4. Refreshed Side-by-Side Owner Viewer

All four `af822a853` Bench v2.3 contact sheets and PR #163's reference sheets (`oregon-white-oak.jpg`, `candidate/oak.jpg`, `norway-spruce.jpg`, `silver-birch.jpg`) are staged in gitignored `.flow/evidence/fn-376-closed-loop-bench-v2-implementation/raw/` and served live at `http://127.0.0.1:8766/raw/viewer.html` for the owner's morning visual verdict.

## 5. Honest Limitations

- `adapter.rs` frames age-40 birch at `±10 x 20 m` (`age40_frame` parameter) rather than oak/spruce's `±8 x 14 m` because age-40 silver birch reaches `14-17 m` height (`fn-351/age-sheets/silver-birch.jpg` is `16.7 m` at age 40).
- `twigs.rs` does not simulate multi-meter hanging pendulous birch curtains (`pendulousLength = 3.0 m` in `silver-birch.values`); weeping length is driven solely by `fine_shoot_len_m` and `twig_droop`.
- `birch` was measured at ages 20 and 40 (matching G5 and `silver-birch.values` `/age = 40.0`); older birch senescence ages and birch Stage 2 explicit-fine controls were not run in this child.
