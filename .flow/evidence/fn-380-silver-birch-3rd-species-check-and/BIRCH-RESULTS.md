# Silver Birch (Betula pendula) Third-Species Check and Unified Stills (fn-380)

Child 3 (`95c163b8b`, branch `fn-376-closed-loop-bench-v2-implementation`, `.worktrees/bench/bench/`) tests a third contrasting species, Silver birch (*Betula pendula*), on the exact same zero-branch continuous engine validated in `fn-378` and `fn-379`, and refreshes all bare and leafed PR #163 stills from one committed SHA for the owner morning viewer.

## 1. Zero-Branch Preset Table and Exhaustive 44-Field Provenance Partition

To keep every `.rs` source file strictly under 400 lines (20 files, largest `light.rs` at 394 lines), the three species value tables (`Traits::oak`, `Traits::spruce`, `Traits::birch`) moved verbatim into `bench/src/presets.rs` (`164` lines; `traits.rs` dropped to `282` lines). Zero code branches, species enums, or engine changes were introduced for birch; `oak` and `spruce` rows are byte-identical to `fn-379` (`b487f3f0a`).

Every one of the 44 fields in `Traits::birch()` (`presets.rs:117-162`) falls into exactly one of three groups (`11 + 12 + 21 = 44`):

### 1.1 Sourced from Repo Literature (`11` fields: `silver-birch.values` and `fn-373/BENCH-SOURCES.md`)

| Trait | Value | Source |
|---|--:|---|
| `rho_green` | `930.0 kg/m^3` | Lavers 1983 via Niklas & Spatz 2010 (`silver-birch.values:433`) |
| `moe_gpa` | `9.9 GPa` | Lavers 1983 via Niklas & Spatz 2010; Hamilton 1975 (`silver-birch.values:433`) |
| `carbon_fraction` | `0.472` | Angiosperm wood carbon fraction, Martin et al. 2021 (`fn-373/BENCH-SOURCES.md:23`) |
| `leaf_per_sapwood_lo`, `leaf_per_sapwood_hi` | `0.217 m^2/cm^2` | Reciprocal of `4.6 cm^2/m^2`, Repola 2008 / Holtta et al. 2013 / Lintunen et al. 2011 (`silver-birch.values:424-431`) |
| `sapwood_rings_lo`, `sapwood_rings_hi` | `40.0` | Diffuse-porous sapwood estimate, Gebauer et al. 2008 (`silver-birch.values:428-432`) |
| `lma_c` | `0.0348 kg C/m^2` | Derived as `0.472 / 13.55 m^2/kg` (wood carbon fraction proxy for leaf C divided by Lintunen et al. 2011 SLA at `silver-birch.values:427`; oak's measured `47.1%` leaf C at `BENCH-SOURCES.md:46` gives the same `0.0348`) |
| `leaf_years` | `1.0` | Deciduous, Dox et al. 2020 (`silver-birch.values:390-392`) |
| `height_scale` | `30.0 m` | Potential height `30 m`, Beck et al. European Atlas (`silver-birch.values:413-416`) |
| `phyllotaxis_rad` | `2.51327412 rad` | 2/5 phyllotactic divergence (`silver-birch.values:401`) |

### 1.2 Inherited Bench and Angiosperm Defaults Identical to `Traits::oak()` (`12` fields)

- Shared physiology and allocation defaults (`6`): `growth_resp = 0.25`, `sapwood_resp = 0.022`, `nsc_cap_frac = 0.08`, `extinction_k = 0.50`, `fine_root_ratio = 1.0`, `coarse_root_ratio = 0.30`.
- Angiosperm leaf and fine-root maintenance rates inherited from oak without separate birch measurements (`2`): `leaf_dark_resp_rate = 1.00`, `froot_maint_rate = 0.95`.
- Dormant interpolation endpoints (`4`): `r_ls_h_lo = 10.0`, `r_ls_h_hi = 25.0` (dormant because `leaf_per_sapwood_lo == hi`), `n_sap_y_lo = 40.0`, `n_sap_y_hi = 250.0` (dormant because `sapwood_rings_lo == hi`).

### 1.3 Bench-Calibrated and Unverified Estimates (`21` fields)

- Unverified mechanical/wood estimates not present in `silver-birch.values` (`2`): `rho_dry = 510.0 kg/m^3` (basic-density estimate), `working_stress_mpa = 14.0 MPa` (following the bench `green MOR / 4.5` rule from `fn-373/BENCH-SOURCES.md:22` assuming ~63 MPa green MOR, matching oak and spruce's `4.5` safety factor).
- Bench-calibrated physiological and architectural rates (`19`): `leaf_wet_kg_m2 = 0.16`, `p_max = 0.57`, `light_half = 0.17`, `shoot_max_m = 0.74`, `apical_control = 0.66`, `branch_readiness = 3.3`, `pa_step_branch = 0.24`, `pa_aging_rate = 0.008`, `insertion_rad = 0.68`, `lateral_angle_target = 0.55`, `tropism = 0.72`, `phototropism = 0.18`, `wander_rad_per_m = 0.34`, `sympodial_abort = 0.08`, `bud_stock_per_m = 20.0`, `bud_decay_rate = 0.04`, `fine_shoot_len_m = 0.085`, `fine_shoot_leaf_m2 = 0.036`, `twig_droop = 2.20`.

## 2. Post-Commit Verification (`95c163b8b`)

All logs below were generated post-commit from `95c163b8b` (the subsequent commit fixes only the `Martin et al. 2021` doc-comment citation in `bench/src/presets.rs` with zero code or constant changes) with `telperion-heavy` banners recorded directly in `.flow/evidence/fn-380-silver-birch-3rd-species-check-and/raw/` (`unit-tests.txt`, `birch-12seed.txt`, `stills-v23-all3.log`).

### 2.1 Unit Tests (`raw/unit-tests.txt`)

`telperion-heavy 8 --threads 4 -- cargo test --release` passes `10/10` tests in `4.01 s` with `0` warnings on `cargo check --release --all-targets --all-features`. `birch_age40_alive_and_conserves_carbon` verifies Silver birch seed 1001 stays alive to age 40 with `max_eps_flow < 1e-6` and `max_eps_stock < 1e-6`.

### 2.2 Silver Birch 12-Seed Suite (`1001..=1012`, `raw/birch-12seed.txt`)

| Age | Tot ms | Lgt ms | Arn ms | Sag ms | Solves | Segs | H (m) | Sprd (m) | DBH (cm) | Leaf (m^2) | LAI | Limbs | Slend | P/H | Exud% | Scarce% | Left% | Mech% | Sag dM p50/p90 | MaxMPa | MaxEps |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 20 | 3.4 | 0.6 | 2.8 | 0.1 | 166 | 436 | 8.8 | 3.3 | 18.1 | 48.5 | 5.6 | 0.0 | 0.0 | 1.02 | 0.0% | 100.0% | 1.1% | 0.0% | 0.5%/1.8% | 2.5 | 3.4e-15 |
| 40 | 31.0 | 5.6 | 24.6 | 0.4 | 330 | 2,150 | 14.8 | 8.1 | 35.5 | 159.0 | 3.0 | 1.0 | 46.3 | 1.07 | 0.0% | 100.0% | 1.2% | 0.3% | 0.9%/2.0% | 4.8 | 5.6e-15 |

- Age-40 collapsed count is `0/12`, peak RSS is `5.1 MiB`.
- Every G5 / C2 target passes: `31.0 ms < 50 ms`, `MaxEps 5.6e-15 < 1e-5`, `H 14.8 m` in `14-21 m` (PR #163 age-40 birch is `16.7 m`, age-20 is `9.3 m` vs bench `8.8 m`), `DBH 35.5 cm` in `22-40 cm`, `Sprd 8.1 m` in `5-12 m`, `RSS 5.1 MiB < 64 MiB`.

## 3. Unified Three-Species Stills Inspection (`95c163b8b`)

All 36 bare and leafed PNG stills were rendered post-commit on `95c163b8b` (`raw/stills-v23-all3.log`, peak RSS `400.4 MiB`), stitched into four committed contact sheets (`sheet-oak-bare.jpg`, `sheet-oak-leafed.jpg`, `sheet-spruce-40.jpg`, `sheet-birch-40.jpg`), and inspected directly:

- `sheet-birch-40.jpg` (`±10 x 20 m` frame so 14-17 m birches do not clip; `14,452` to `17,226` curve points, `121,872` to `144,847` leaf instances): Displays chalk-white stems with noticeable stem lean and sweep (seed 1012 arcs roughly 30 degrees off vertical and seed 1001 leans), 3-5 open ascending boughs with visible gaps, and bright yellow-green foliage along feathery ascending fine sprays rather than drooping multi-meter pendulous curtains (`pendulousLength = 3.0 m` in `silver-birch.values`).
- `sheet-oak-bare.jpg` and `sheet-oak-leafed.jpg` (`±8 x 14 m`, `±20 x 30 m`, `±32 x 40 m` PR #163 frames; `70,530` to `97,341` curve points and `160,506` to `198,684` leaf instances at age 300): Post-`fn-379` cell-centered lattice renders match `fn-378`'s qualitative character, with age-40 seed 1007 carrying a straight dominant leader reaching the top edge of the 14 m frame and ages 120-300 showing leaf-coated radial boughs with interior scaffold visible.
- `sheet-spruce-40.jpg` (`±8 x 14 m` PR #163 frame; `27,298` to `32,462` curve points, `449,040` to `451,556` needle instances): Conical silhouette with tiered whorls and visible order-2 herringbone twigs fitting inside the `14 m` frame; all three upper leaders end in slight hooked tips (seed 1001 bends in its upper third), and the upper crown shows separated foliage tiers with the trunk visible between whorls.

## 4. Refreshed Side-by-Side Owner Viewer

All four `95c163b8b` Bench v2.3 contact sheets and PR #163's reference sheets (`oregon-white-oak.jpg`, `candidate/oak.jpg`, `norway-spruce.jpg`, `silver-birch.jpg`) are staged in gitignored `.flow/evidence/fn-376-closed-loop-bench-v2-implementation/raw/` and served live at `http://127.0.0.1:8766/raw/viewer.html` for the owner's morning visual verdict.

## 5. Honest Limitations

- `adapter.rs` frames age-40 birch at `±10 x 20 m` (`age40_frame` parameter) rather than oak/spruce's `±8 x 14 m` because age-40 silver birch reaches `14-17 m` height (`fn-351/age-sheets/silver-birch.jpg` is `16.7 m` at age 40).
- `twigs.rs` does not simulate multi-meter hanging pendulous birch curtains; fine twigs still read as short ascending feathery sprays at the viewer distance.
- `birch` was measured at ages 20 and 40 (matching G5 and `silver-birch.values` `/age = 40.0`); older birch senescence ages and birch Stage 2 explicit-fine controls were not run in this child.
