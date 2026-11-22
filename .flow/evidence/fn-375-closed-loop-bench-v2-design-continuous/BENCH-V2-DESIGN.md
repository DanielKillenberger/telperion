# Closed-Loop Growth-Unit Bench v2: Design, Paper Arithmetic, and Zero-Deviation Contract, 22 Nov 2026

Spec: `fn-375-closed-loop-bench-v2-design-continuous`. Follows Stage 0 (`fn-373/BENCH-SOURCES.md`, `fn-373/BENCH-DESIGN.md`) and Stage 1 (`fn-374/STAGE1-RESULTS.md`, `fn-374/FABLE-REVIEW.md`), revised to close all findings from Fable 5.2 R1 (`FABLE-REVIEW.md`) and R2 (`FABLE-REVIEW-2.md`). Incorporates the owner's 22 Nov 2026 direction to continue pushing the closed-loop bench without a timebox. No bench Rust code is modified in this spec.

## 1. Why Bench v2 Changes Exactly Four Mechanisms

Stage 1 demonstrated flat-arena speed (`12.0 ms` at age 40, `1.56 s` at age 300, `14.4 MiB` RSS at `5,752` segments, arena stock error `< 2e-14`), and exposed four missing mechanisms in the Stage 0 equations:

1. **Unbounded outer-axis branching and elongation.** Stage 0 spawned `2.5` (oak) or `4.0` (spruce) explicit structural axes on every flush at every order, producing a `3.5^y` branching explosion, and Iteration 1's ad-hoc `fork_light` gate turned unbranched outer tips into 20 m straight quills. Bench v2 adds continuous **physiological age** `pa` in `[0, 1]` (Barthélémy & Caraglio 2007, `PMC2802949`) with unified apical vigor $v(pa, \lambda) = (1 - pa)^{\lambda / (1 - \lambda)}$, so higher-PA outer axes smoothly taper into determinate carried fine-twig sprays without order caps or binary switches.
2. **Horizontal hydraulic free ride.** Stage 0's `q = (z + 0.5 * L_path) / H_0` penalized horizontal reach at one-third of vertical reach. Bench v2 normalizes Darcy conductance to $q = (z_+ + \alpha_p L_{\text{path}}) / ((1 + \alpha_p)\,\beta_{\text{hyd}}\,H_0)$ with $\alpha_p = 2.0$ (viscous xylem friction exceeding gravity; Ryan & Yoder 1997, Koch et al. 2004).
3. **Absent leaf dark respiration and fine-root maintenance respiration.** Stage 0 charged only wood maintenance respiration, contributing to `41.8%` carbon exudation in Run 1 (`gamma` unexercised). Bench v2 adds `leaf_dark_resp_rate` (anchored to `PMC6980561`) and `froot_maint_rate` (anchored to `PMC7888599`) in both Pass 2 maintenance and `break_even_c`.
4. **Pipe-only break-even ignoring load sapwood and hard bark switch.** Stage 0 priced only ideal pipe sapwood in `break_even_c`, ignoring extra mechanical load sapwood built by `SolveSections`; Stage 1 also added an undeclared `6 cm` binary bark switch. Bench v2 accumulates actual ancestor sapwood burden in Pass 2 and replaces the binary bark switch with a single unified stochastic bearer capacity with smooth exponential attenuation $\exp(-d_i / d_{\text{bark}})$.

---

## 2. Complete Delta Log vs `fn-373/BENCH-SOURCES.md` and `fn-373/BENCH-DESIGN.md`

All unmodified wood, pipe, leaf LMA, root ratio, bud stock, and empirical validation targets from `fn-373/BENCH-SOURCES.md` stand unchanged. Every added or changed trait and model constant vs Stage 0 is listed here with old value, new value, provenance, and reason:

| Field | Stage 0 | Bench v2 (Oak / Spruce) | Provenance & Reason |
|---|---|---|---|
| `leaf_dark_resp_rate` (kg C / kg C / yr) | absent | **1.00 / 0.35** | Oak: `[full text + arithmetic]` Visakorpi et al. 2020 `PMC6980561` Table 1 (*Q. robur* $R_d = 0.46\text{ }\mu\text{mol CO}_2\text{ m}^{-2}\text{ s}^{-1}$ at 20 C, scaled by $Q_{10}=2.0$ to 15 C summer night -> `0.325 umol` x 175 nights x 12 h = `0.0298 kg C/m^2/yr` / `0.0298` LMA = `1.00`; note raw `PMC6980561` PDF is not archived in `raw/`). Spruce: `[estimate]` evergreen needle per-mass dark resp (`~0.0315 kg C/m^2/yr` at LMA `0.090`). |
| `froot_maint_rate` (kg C / kg C / yr) | absent | **0.95 / 0.69** | Oak: `[full text + arithmetic]` BIOME-BGC `PMC7888599` Table 1 fine-root N maintenance (`0.218 kg C / kg N / day`, deciduous fine-root `C:N = 42`, scaled by $Q_{10}=2.0$ from 20 C to 10 C -> `0.95`; note raw `PMC7888599` PDF is not archived in `raw/`). Spruce: `[estimate + arithmetic]` BIOME-BGC ENF higher fine-root `C:N` (`~58` vs `42` -> `0.95 * 42 / 58 = 0.69`). |
| `pa_step_branch` (`[0, 1]`) | absent | **0.28 / 0.32** | `[estimate]` continuous physiological-age step on subordinate lateral forks (Barthélémy & Caraglio 2007 `PMC2802949` `[full text]`, `fn-351/RENEWAL-SOURCES.md`). |
| `pa_aging_rate` (per flush) | absent | **0.008 / 0.005** | `[estimate]` continuous meristem drift per committed growth flush (Barthélémy & Caraglio 2007; White 1998 oak 80 to 120 yr crown plateau). |
| `fine_shoot_len_m` ($\ell_f$, m) | `0.08 / 0.048` | **0.08 / 0.048** (unchanged) | Kept identical to Stage 0 (`[estimate]` oak; Bellan 2019 `[full text]` spruce) because a carried spray is parallel current-year shoots of length $\ell_f$, so $v_f / a_f = \ell_f / (R_{LS}\cdot 10^4)$ stays uninflated. |
| `fine_shoot_leaf_m2` ($a_f$, m^2 / spray) | `0.0090 / 0.00134` | **0.045 / 0.024** | `[estimate]` parallel carried spray: oak ~5 short shoots x `0.0090 m^2`; spruce ~18 Bellan 2019 current-year shootlets x `0.00134 m^2`. Reduces structural segment count ~5x vs Stage 0; actual 3D pipe-sized leaf area (including epicormic renewal after age 120) is measured in Bench v2 Stage 1. |
| `shoot_max_m` (m/yr) | `0.30 / 0.40` | **0.34 / 0.44** | `[estimate, calibrated height]` raised +13% / +10% to compensate for `pa` aging on the leader (`v(pa) < 1` after year 1); both remain explicitly tagged calibrated height inputs (not independent height validation). |
| `apical_control` ($\lambda$) | `0.50 / 0.75` | **0.50 / 0.72** | `[estimate]` spruce shifted from `0.75` ($\alpha = 3.0$) to `0.72` ($\alpha = 2.57$) so order-1 spruce branches reach `4.69 m` at age 40 under `pa_step_branch = 0.32`. |
| `branch_readiness` (buds / full flush) | `2.5 / 4.0` | **1.4 / 6.0** | `[estimate]` multiplied by `(l_flush / L_shoot_max) * v_lat` in v2: oak lowered to keep unshaded age-40 segments at `6,716` (`< 50 ms` target); spruce raised because `v_lat = 0.37` at `pa = 0.32` gives `6.0 * 0.37 = 2.2` branches/whorl-unit and `224 m^2` unshaded leaf at age 40. |
| `phototropism` (rad/m) | `0.35 / 0.15` | **0.22 / 0.12** | `[estimate]` reduced with saturated gradient `g_perp / (||g_perp|| + g_light_half)` to avoid vertical broom curling. |
| `wander_rad_per_m` (rad/m) | `0.22 / 0.08` | **0.28 / 0.08** | `[estimate]` modest oak sinuosity increase alongside sympodial relay elbows. |
| `sympodial_abort` (`[0, 1]`) | `0.12 / 0.0` | **0.08 / 0.0** | `[estimate]` paired with dominant-continuation relay fork (`relay_pa_frac = 0.25`). |
| `alpha_p` (model constant) | `0.50` | **2.0** | `[estimate]` Darcy viscous-to-gravity xylem drop ratio (`0.02 vs 0.01 MPa/m`; Koch et al. 2004, Ryan & Yoder 1997). Primary 1.3x perturbation. |
| `beta_hyd` (model constant) | absent (`1.0 / 1.5`) | **0.75** | `[estimate]` half-conductance hydraulic length fraction of $H_0$. Added to 1.3x perturbation set. |
| `abort_min_h` (model constant) | `1.5 m` | **2.0 m** | Guard raised slightly above breast height to preserve a clear lower bole before crown break. |
| `seed_init_shoots` (model constant) | `5` | **3** | Scaled for larger spray unit (`3 * 0.045 = 0.135 m^2` oak, `3 * 0.024 = 0.072 m^2` spruce). |

---

## 3. Complete `Traits` and `ModelConstants` Tables (Zero Hidden Constants)

No species enum, name, or conditional branch appears anywhere in shared code. Every numeric constant in code appears in §3.1 or §3.2 (zero inline magic numbers in equations).

### 3.1 Continuous Species `Traits`

| Group | Field | Units | Oak | Spruce | Basis |
|---|---|---|--:|--:|---|
| Wood | `rho_dry` | kg/m^3 | 600.0 | 351.4 | `BENCH-SOURCES.md` §1 `[full text]` |
| Wood | `rho_green` | kg/m^3 | 1000.0 | 960.0 | `BENCH-SOURCES.md` §1 `[full text]` / `[secondary]` |
| Wood | `moe_gpa` | GPa | 8.6 | 6.2 | `BENCH-SOURCES.md` §1 `[full text]` / `[secondary]` |
| Wood | `working_stress_mpa` | MPa | 12.7 | 9.0 | `BENCH-SOURCES.md` §1 `[arithmetic]` |
| Wood | `carbon_fraction` ($f_C$) | kg C / kg | 0.472 | 0.492 | `BENCH-SOURCES.md` §1 `[full text]` |
| Wood | `growth_resp` ($r_g$) | kg C / kg C | 0.25 | 0.25 | `BENCH-SOURCES.md` §1 `[full text]` / `[estimate]` |
| Wood | `sapwood_resp` ($r_m$) | kg C / kg C / yr | 0.022 | 0.022 | `BENCH-SOURCES.md` §2 `[full text]` |
| Storage | `nsc_cap_frac` | kg C / kg C sap | 0.08 | 0.08 | `BENCH-SOURCES.md` §2 `[estimate]` |
| Pipe | `leaf_per_sapwood_lo` / `hi` | m^2 / cm^2 | 0.23 / 0.37 | 0.36 / 0.36 | `BENCH-SOURCES.md` §2 `[full text]` |
| Pipe | `r_ls_h_lo` / `r_ls_h_hi` | m | 10.0 / 25.0 | 10.0 / 25.0 | `BENCH-SOURCES.md` §2 `[full text]` |
| Pipe | `sapwood_rings_lo` / `hi` | yr | 16.0 / 26.0 | 30.0 / 30.0 | `BENCH-SOURCES.md` §2 `[secondary]` / `[estimate]` |
| Pipe | `n_sap_y_lo` / `n_sap_y_hi` | yr | 40.0 / 250.0 | 40.0 / 250.0 | `BENCH-SOURCES.md` §2 `[secondary]` |
| Leaf | `lma_c` | kg C / m^2 | 0.0298 | 0.090 | `BENCH-SOURCES.md` §3 `[full text]` |
| Leaf | `leaf_wet_kg_m2` | kg wet / m^2 | 0.18 | 0.40 | `BENCH-SOURCES.md` §3 `[estimate]` |
| Leaf | `leaf_dark_resp_rate` | kg C / kg C / yr | 1.00 | 0.35 | §2 `[full text + arithmetic]` / `[estimate]` |
| Leaf | `froot_maint_rate` | kg C / kg C / yr | 0.95 | 0.69 | §2 `[full text + arithmetic]` / `[estimate + arithmetic]` |
| Leaf | `leaf_years` | yr | 1.0 | 6.0 | `BENCH-SOURCES.md` §3 `[full text]` / `[abstract]` |
| Leaf | `p_max` | kg C / m^2 / yr | 0.90 | 0.45 | `BENCH-SOURCES.md` §3 `[arithmetic/estimate]` |
| Leaf | `light_half` ($L_{1/2}$) | dimless | 0.13 | 0.12 | `BENCH-SOURCES.md` §3 `[full text]` / `[estimate]` |
| Leaf | `extinction_k` | dimless | 0.50 | 0.50 | `BENCH-SOURCES.md` §3 `[full text]` |
| Roots | `fine_root_ratio` ($r_{\text{froot}}$) | C / leaf C | 1.0 | 1.0 | `BENCH-SOURCES.md` §3 `[full text]` |
| Roots | `coarse_root_ratio` ($r_{\text{croot}}$) | C / stem C | 0.30 | 0.30 | `BENCH-SOURCES.md` §3 `[full text]` |
| Hydraulics | `height_scale` ($H_0$) | m | 34.8 | 61.0 | `BENCH-SOURCES.md` §2 `[record, calibrated height]` |
| Geometry | `shoot_max_m` ($L_{\text{shoot,max}}$) | m/yr | 0.34 | 0.44 | §2 `[estimate, calibrated height]` |
| Geometry | `apical_control` ($\lambda$) | `(0, 1)` | 0.50 | 0.72 | §2 `[estimate]` |
| Geometry | `branch_readiness` | buds / full flush | 1.4 | 6.0 | §2 `[estimate]` |
| Geometry | `pa_step_branch` | `[0, 1]` | 0.28 | 0.32 | §2 `[estimate]` |
| Geometry | `pa_aging_rate` | per flush | 0.008 | 0.005 | §2 `[estimate]` |
| Geometry | `insertion_rad` | rad | 0.85 | 1.15 | `BENCH-SOURCES.md` §4 `[estimate]` |
| Geometry | `lateral_angle_target` | rad | +0.45 | -0.05 | `BENCH-SOURCES.md` §4 `[estimate]` |
| Geometry | `tropism` | rad/m | 0.25 | 0.45 | `BENCH-SOURCES.md` §4 `[estimate]` |
| Geometry | `phototropism` | rad/m | 0.22 | 0.12 | §2 `[estimate]` |
| Geometry | `wander_rad_per_m` | rad/m | 0.28 | 0.08 | §2 `[estimate]` |
| Geometry | `sympodial_abort` | `[0, 1]` | 0.08 | 0.0 | §2 `[estimate]` |
| Geometry | `phyllotaxis_rad` | rad | 2.39996 | 1.25664 | `BENCH-SOURCES.md` §4 `[full text/geometry]` |
| Renewal | `bud_stock_per_m` | buds/m | 60.0 | 10.0 | `BENCH-SOURCES.md` §4 `[full text]` / `[estimate]` |
| Renewal | `bud_decay_rate` | yr^-1 | 0.025 | 0.08 | `BENCH-SOURCES.md` §4 `[estimate]` |
| Fine organ | `fine_shoot_len_m` ($\ell_f$) | m | 0.08 | 0.048 | `BENCH-SOURCES.md` §3 `[estimate]` / `[full text]` |
| Fine organ | `fine_shoot_leaf_m2` ($a_f$) | m^2 / spray | 0.045 | 0.024 | §2 `[estimate]` |

### 3.2 Complete Shared `ModelConstants`

| Constant | Value | Role | Perturbation status |
|---|--:|---|---|
| `alpha_p` | `2.0` | Darcy viscous-to-gravity xylem path weight | **1.3x perturbation** |
| `beta_hyd` | `0.75` | Half-conductance hydraulic length as fraction of $H_0$ | **1.3x perturbation** |
| `gamma` | `0.75` | Per-sink photosynthetic efficiency exponent ($e_k^\gamma$) | **1.3x perturbation (active-exercise bar)** |
| `r_wake` | `0.08 yr^-1` | Epicormic release rate per distal-loss x light x conductance | **1.3x perturbation** |
| `pa_step_mult` | `1.0` | Multiplier on `traits.pa_step_branch` for 1.3x perturbation sweeps | **1.3x perturbation** |
| `pa_rate_mult` | `1.0` | Multiplier on `traits.pa_aging_rate` for 1.3x perturbation sweeps | **1.3x perturbation** |
| `relay_pa_frac` | `0.25` | Fraction of `pa_step_branch` added to the codominant sister relay fork | **1.3x perturbation** |
| `min_flush_m` | `0.01 m` | Minimum committed structural flush length | Architectural floor |
| `lat_flush_ratio` | `0.50` | Initial lateral flush length as share of `L_shoot_max * v_lat * g` | Continuous secondary |
| `acrotony_start` | `0.75` | Distal zone `[0.75, 1.0]` along flush where laterals attach | Continuous secondary |
| `abort_min_h` | `2.0 m` | Minimum tip height before `sympodial_abort` can fire | Guard |
| `relay_pa_max` | `0.75` | PA ceiling above which sympodial relay tapers to 0 | Continuous taper |
| `relay_dom_angle_frac` | `0.35` | Dominant continuation tilt fraction of `insertion_rad` on relay | Continuous secondary |
| `relay_sis_angle_frac` | `0.75` | Codominant sister tilt fraction of `insertion_rad` on relay | Continuous secondary |
| `pa_age_base` | `0.25` | Base multiplier in `pa_next = min(1, pa + rate * (base + slope * pa))` | Continuous secondary |
| `pa_age_slope` | `1.50` | PA-acceleration slope in annual meristem aging | Continuous secondary |
| `epi_pa_floor` | `0.35` | Minimum rejuvenated PA of a released epicormic shoot | Continuous secondary |
| `epi_pa_cap` | `0.85` | Maximum rejuvenated PA of a released epicormic shoot | Continuous secondary |
| `epicormic_up_blend` | `0.70` | Blend toward $+\hat{\mathbf{z}}$ for released epicormic shoots | Continuous secondary |
| `spray_pack` | `3.2` | Fine-twig sprays per `fine_shoot_len_m` at `d = 0` (`x = spray_pack * (l / l_f) * exp(-d / d_bark)`) | Continuous secondary |
| `init_fill_frac` | `0.50` | Birth fill fraction of `N_cap(0)` on new structural segments (`room > 0` on growing twigs) | Continuous secondary |
| `d_bark_m` | `0.04 m` | Smooth exponential bark attenuation diameter scale `exp(-d_i / d_bark_m)` | Continuous secondary |
| `theta_relax_frac` | `0.50` | Aging relaxation on lateral elevation target `lateral_angle_target * (1 - theta_relax_frac * pa)` | Continuous secondary |
| `g_light_half` | `0.15` | Gradient saturation half-constant `g_perp / (||g_perp|| + g_light_half)` | Continuous secondary |
| `lam_clamp_lo` / `hi` | `0.05 / 0.95` | Safe numerical domain clamp for `apical_control` | Numerical guard |
| `eps_vec` / `eps_div` | `1e-6 / 1e-9` | Safe vector-projection fallback and division floor | Numerical guard |
| `solver_max_probes` | `12` | Total Pass 4 `SolveSections` budget (including `Cost(1.0)` and `Cost(s_sat)`) | Numerical solver |
| `solver_bracket_grow` | `2.0` | Minimum multiplicative bracket growth step when bracketing above `s = 1.0` | Numerical solver |
| `bare_shed_years` | `2` | Consecutive zero-summer-leaf, zero-living-apex years before shedding | Discrete structural |
| `seed_init_shoots` | `3` | Initial seedling fine-twig sprays at $y = 0$ | Boundary condition |
| `seed_init_nsc` | `0.05 kg C` | Initial seedling NSC reserve at $y = 0$ | Boundary condition |
| `fine_slot_salt` | `0` | Slot salt for Stage 2 null-noise control | Control input |

---

## 4. Flat Arena Layout (`R1` Contract)

One contiguous parent-first arena `Vec<Segment>` pairs with one flat sidecar `Vec<Cohort>` (`cohort_start: u32`, `cohort_len: u16`; zero per-segment heap allocations). Spatial vectors (`base`, `tip`, `heading`, `side`) live in `[f32; 3]`; carbon-stock fields (`length`, `section`, `sapwood`, `path_len`, `pa`, `peak_distal_leaf`, `dormant_buds`) live in `f64` (128 bytes/segment, ~`1.9 MiB` for `15,000` segments) so arena-recomputed stock conservation holds to `< 1e-13` without `f32` rounding drift. Every Rust source file under `bench/src/` stays strictly under `400` lines.

```rust
struct Segment {
    parent: u32,          // u32::MAX for root collar
    key: u64,             // pure hash(seed, parent_key, role_tag, slot, birth_year)
    base: [f32; 3],       // metres, Z up (unsagged growth space)
    tip: [f32; 3],
    heading: [f32; 3],    // unit vector
    side: [f32; 3],       // unit vector perpendicular to heading
    length: f64,          // metres
    path_len: f64,        // metres from root collar to tip along wood
    section: f64,         // total wood area T (m^2), monotone non-decreasing
    sapwood: f64,         // active living sapwood area S (m^2), 0 <= S <= T
    pa: f64,              // continuous physiological age in [0.0, 1.0]
    peak_distal_leaf: f64,// historical max summer living leaf area in subtree beyond segment
    dormant_buds: f64,    // remaining dormant epicormic bud stock on this segment
    cohort_start: u32,    // slice start into flat Vec<Cohort> sidecar
    cohort_len: u16,      // active cohort count for this segment
    birth_year: u16,
    bare_years: u8,       // consecutive years with zero summer subtree leaf & zero living apexes
    order: u8,            // branching order (0 = orthotropic trunk/dominant relay; >=1 = plagiotropic; never read by vigor or allocation)
    flags: u8,            // bit 0: terminal_alive, bit 1: attached_alive
}

struct Cohort {
    birth_year: u16,      // invariant identity key; at most ONE cohort per (bearer, birth_year)
    shoot_count: u32,     // total integer sprays born in birth_year (slots 0..shoot_count)
    orig_leaf_area: f64,  // initial leaf area at birth (shoot_count * a_f)
    leaf_area: f64,       // current living leaf area = orig_leaf_area * surv(age)
    wood_vol: f64,        // fine-twig wood volume (m^3) carried by this cohort
}
```

Disjoint same-year slot keying (`hash(bearer.key, birth_year, slot, fine_slot_salt)`), fine-shoot wood/mass accounting, and $y = 0$ zero-aging initialization match `fn-373/BENCH-DESIGN.md` §3 verbatim (with `pa = 0.0` and `seed_init_shoots = 3` at $y = 0$). All integer rounding uses explicit `floor(x + 0.5)` (half-up) or keyed stochastic `floor(x) + (u < frac(x))` so Python and Rust agree bit-for-bit on tie cases.

---

## 5. Exact Bench v2 Yearly Cycle Equations (Verbatim Coding Spec)

Every unspecified part of `fn-373/BENCH-DESIGN.md` §4 stands unchanged (`SolveSections`, `FinalizeReserveAndExude`, insolvency, deficit $\beta$-scaling and integer-$K$ bisection, 0.5 m 9-direction Beer-Lambert lattice, conservation identities, Pass 5 integrated sag and `TreeMesh` stills adapter). Bench v2 explicitly deletes and replaces four Stage 0 rules:
1. Commit-time `sympodial_abort` apex death is deleted and replaced by Pass 3/4 dominant-continuation sympodial relay forks.
2. `rho_lat^order` allocation weighting is deleted and replaced by continuous `v(pa, lambda)`.
3. `N_cap = max(1, ceil(l / l_f))` is deleted and replaced by unified stochastic `N_cap(d)` with smooth bark attenuation `exp(-d / d_bark)`.
4. Fixed `order = 1` epicormic tagging without physiological age is replaced by rejuvenated `pa_epi` (retaining `order = 1` with `epicormic_up_blend` initial upward launch).

### 5.1 Core Continuous Laws

- **Normalized Darcy hydraulic conductance:**
  $$q(z, L_{\text{path}}) = \frac{\max(0, z) + \alpha_p L_{\text{path}}}{(1 + \alpha_p)\,\beta_{\text{hyd}}\,H_0}, \qquad g(z, L_{\text{path}}) = \frac{1}{1 + q^2}$$
- **Unified continuous physiological vigor (zero `order` dependence):**
  $$\lambda_c = \text{clamp}(\lambda, \text{lam\_clamp\_lo}, \text{lam\_clamp\_hi}), \qquad \alpha(\lambda) = \frac{\lambda_c}{1 - \lambda_c}, \qquad v(pa, \lambda) = \max(0,\; 1 - pa)^{\alpha(\lambda)}$$
- **Per-committed-flush physiological aging (`pa` does NOT age in years where a flush is omitted):**
  $$pa_{\text{next}} = \min\!\bigl(1.0,\; pa + (\text{pa\_aging\_rate} \cdot \text{pa\_rate\_mult}) \cdot (\text{pa\_age\_base} + \text{pa\_age\_slope} \cdot pa)\bigr)$$
- **Single unified stochastic bearer capacity law (eliminates zero dead zone and birth/year-2 drop):**
  For any segment with invariant keyed draw $u_{\text{cap}, i} = \text{unit}(\text{hash}(\text{seg.key}, \text{TAG\_CAP})) \in [0, 1)$ and frozen Pass 2 diameter $d_i = 2\sqrt{T_{\text{prev}, i} / \pi}$:
  $$x_i(d) = \text{spray\_pack} \cdot \frac{\ell_i}{\ell_f} \cdot \exp\!\left(-\frac{d}{d_{\text{bark}}}\right), \qquad N_{\text{cap}, i}(d) = \lfloor x_i(d) \rfloor + \mathbb{1}\!\bigl[u_{\text{cap}, i} < \text{frac}(x_i(d))\bigr]$$
  - At birth (`d = 0`), a new structural segment receives initial sprays `n_init = floor(init_fill_frac * N_cap_i(0) + 0.5)` (monotone in `l`, bounded by `N_cap(0)` so year-2 replacement never sees an artificial drop, and leaving `room > 0` on sunlit young twigs for Pass 4 bearer expansion!).
  - Notice `E[N_cap(d)] = x_i(d)` has zero dead zone on short twigs (`0.01 to 0.025 m`) and declines monotonically in steps of at most 1 as $d$ increases.
- **Actual ancestor sapwood burden (computed top-down once in Pass 2a from summer state BEFORE litterfall, without double-counting the fine twig):**
  Because `peak_distal_leaf[i]` is updated to `max(peak_distal_leaf[i], A_above_summer[i])` before computing `s_eff`, we have `peak_distal_leaf[i] >= A_above_summer[i]`:
  $$s_{\text{eff}, i} = \begin{cases} \dfrac{1}{R_{LS}\cdot 10^4} & \text{if } \text{peak\_distal\_leaf}_i \le 0 \\ \max\!\left(\dfrac{1}{R_{LS}\cdot 10^4},\; \dfrac{S_i}{\text{peak\_distal\_leaf}_i}\right) & \text{otherwise} \end{cases}$$
  $$\text{path\_sap\_base}_i = \begin{cases} 0 & \text{if root collar} \\ \text{path\_sap\_tip}_{\text{parent}(i)} & \text{otherwise} \end{cases}, \qquad \text{path\_sap\_tip}_i = \text{path\_sap\_base}_i + s_{\text{eff}, i}\,\ell_i$$
  $$\text{path\_sap\_mid}_i = \text{path\_sap\_base}_i + 0.5\,s_{\text{eff}, i}\,\ell_i$$
  (The fine twig's own `v_f / a_f` wood volume is already priced in `c_leaf+maint`, so `path_sap_mid` does not add `0.5 * l_f` a second time.)
- **Full path-cost break-even law:**
  $$p(L, z, L_{\text{path}}) = P_{\max}\,\frac{L}{L + L_{1/2}}\,g(z, L_{\text{path}})$$
  $$c_{\text{leaf+maint}} = \frac{c_{\text{leaf}}(1 + r_{\text{froot}}) + (v_f/a_f)c_{\text{wood}}(1 + r_{\text{croot}})}{\text{leaf\_years}} + \text{lma\_c}\bigl(\text{leaf\_dark\_resp\_rate} + r_{\text{froot}}\,\text{froot\_maint\_rate}\bigr) + \frac{v_f}{a_f}\rho_C r_m$$
  $$c_{\text{be}}(\text{path\_sap}) = c_{\text{leaf+maint}} + \text{path\_sap} \cdot \left(\frac{c_{\text{wood}}(1 + r_{\text{croot}})}{N_{\text{sap}}(y)} + \rho_C r_m\right)$$

### 5.2 Annual Pass Sequence

- **Pass 1 (Light):** Unchanged 0.5 m 9-direction Beer-Lambert lattice (`Carried` deposits at bearer midpoint; `ExplicitFine` in Stage 2 deposits and samples at each fine spray's tip).
- **Pass 2 (Assimilation, Maintenance, Solvency, Litterfall, Baseline Sizing):**
  - Whole-tree maintenance due:
    $$R_{\text{maint,due}} = \sum_i \bigl[(S_i \ell_i + V_{\text{fine}, i})\,\rho_C\,r_m + A_{f, i}\,\text{lma\_c}\,(\text{leaf\_dark\_resp\_rate} + r_{\text{froot}}\,\text{froot\_maint\_rate})\bigr]$$
  - Compute `A_above_summer`, update `peak_distal_leaf` BEFORE litterfall, and accumulate `path_sap_mid` and `path_sap_tip` top-down.
  - Freeze `(T_prev, S_kept)` ONCE, decay `dormant_buds`, retire terminal apexes where $p(\mathbf{t}_i) \le c_{\text{be}}(\text{path\_sap\_tip}_i)$ OR `shoot_max_m * v(pa_i, lambda) * g_tip < min_flush_m`.
  - Continuous `leaf_years` cohort aging/litterfall and `bare_years >= 2` non-main-stem shedding (checking `A_above_summer == 0` AND zero living terminal apexes in subtree).
  - Pass 2 replacement on profitable bearers ($p_{\text{mid}, i} > c_{\text{be}}(\text{path\_sap\_mid}_i)$): `n_rep_i = min(floor(shed_area_i / a_f + 0.5), N_cap_i(d_i).saturating_sub(n_surv_i))`. Surplus vs deficit ($\beta$-scaling and integer-$K$ bisection) matches Stage 0 verbatim.
- **Pass 3 (Non-Compounding Sink Weights, Exact `c_est`, and Pre-Drawn Keyed Uniforms):**
  - Efficiency margin $e_k = (p_k - c_{\text{be}, k}) / P_{\max} \in (0, 1]$. Let $c_{\text{path\_unit}} = c_{\text{wood}}(1 + r_{\text{croot}}) / N_{\text{sap}}(y) + \rho_C r_m$.
  - **Exact sink cost estimates (`c_est`)** used in both $w_k$ and reference funding $f_k$:
    1. **Terminal apex (`c_apex_est`):** Let `l_cap = shoot_max_m * v(pa_i, lambda) * g_tip`, `n_fork = 2` if `do_relay` else `1`, expected birth sprays per fork `n_b = init_fill_frac * spray_pack * (l_cap / l_f)`, `l_lat_full = lat_flush_ratio * shoot_max_m * v_lat * g_tip`, and (when `!do_relay` and `pa_lat < 1.0` and `l_lat_full >= min_flush_m`) expected lateral count `m_full = branch_readiness * (l_cap / shoot_max_m) * v_lat` with expected birth sprays `n_bl = init_fill_frac * spray_pack * (l_lat_full / l_f)`. Total expected new leaf area `A_est = (n_fork * n_b + m_full * n_bl) * a_f` and expected new structural length `L_est = n_fork * l_cap + m_full * l_lat_full`. Then:
       `c_apex_est = (n_fork * n_b + m_full * n_bl) * c_shoot + A_est * (path_sap_tip + L_est / (R_LS * 1e4)) * c_path_unit`.
    2. **Bearer expansion (`c_bearer_est`):** For profitable bearer $i$ with `room_i = N_cap_i(d_i).saturating_sub(n_after_pass2_i) > 0`:
       `c_bearer_est = room_i * (c_shoot + a_f * path_sap_mid * c_path_unit)`.
    3. **Epicormic wake (`c_epi_est`):** On living segments with `dormant_buds >= 1.0` and $p_{\text{mid}} > c_{\text{be}}(\text{path\_sap\_mid})$, keyed draw `u_wake < r_wake * delta_loss * (L_mid / (L_mid + L_half)) * g_mid`. Its PA is `pa_epi = min(epi_pa_cap, max(pa_step_eff, epi_pa_floor))` (where `pa_step_eff = traits.pa_step_branch * mc.pa_step_mult`), vigor `v_epi = v(pa_epi, lambda)`, flush cap `l_cap_epi = shoot_max_m * v_epi * g_mid` (omitted if `< min_flush_m`), expected birth sprays `n_be = init_fill_frac * spray_pack * (l_cap_epi / l_f)`, and:
       `c_epi_est = n_be * c_shoot + (n_be * a_f) * (path_sap_mid + l_cap_epi / (R_LS * 1e4)) * c_path_unit`.
  - Apical extension & epicormic wake sink weights: $w_{\text{apex}, k} = e_k^\gamma \cdot c_{k, \text{est}} \cdot v(pa_k, \lambda)$.
  - Bearer foliage expansion sink weights (no apical inhibition, so mature domes stay leafy): $w_{\text{bearer}, i} = e_i^\gamma \cdot c_{\text{bearer,est}, i}$.
  - Pre-draw keyed uniforms ONCE in Pass 3: `do_relay` (`tip_z > abort_min_h && pa < relay_pa_max && u_abort < sympodial_abort * (1.0 - pa / relay_pa_max)`), `u_lat` (lateral count), and `u_bearer` (bearer expansion rounding).
- **Pass 4 (Pure Monotone `BuildProposal(s)`, Bracketed Bisection $s \ge 0$ Solve, Single Commit):**
  - **Orthotropic trunk + plagiotropic lateral tropism, saturated phototropism, and disk-uniform wander (unambiguous verbatim rule):**
    - Saturated perpendicular light gradient: $\mathbf{g}_{\perp, i} = \nabla_{\perp} L_i / (\|\nabla_{\perp} L_i\|_2 + g_{\text{light,half}})$.
    - Tropism target & restoring rate (matching Stage 0's `order == 0` orthotropy so the trunk never leans as `pa` ages!):
      - If `order == 0`: $\mathbf{u}_{\text{trop}, i} = (0, 0, 1)$ and $\tau_i = \text{tropism}$.
      - If `order >= 1`: $\theta_{\text{target}}(pa) = \text{lateral\_angle\_target}\cdot(1 - \text{theta\_relax\_frac}\cdot pa)$. Form horizontal unit azimuth $\hat{\mathbf{h}}_{xy}$ from $\mathbf{h}_i$'s XY projection when $\text{hypot}(h_x, h_y) > \text{eps\_vec}$, else from `side`'s XY projection when $\text{hypot}(s_x, s_y) > \text{eps\_vec}$, else $(1, 0)$; construct $\mathbf{u}_{\text{trop}, i} = \cos\theta_{\text{target}}\,\hat{\mathbf{h}}_{xy} + \sin\theta_{\text{target}}\,\hat{\mathbf{z}}$ and $\tau_i = \text{tropism} \cdot (1 - \lambda_c)$.
    - Disk-uniform perpendicular wander $\boldsymbol{\eta}$: let $\mathbf{e}_2 = \text{unit}(\mathbf{h}_i \times \mathbf{s}_i)$, keyed angle $\phi = 2\pi\,u_{\phi}(\text{key}_i, y)$ and radius $r = \sqrt{u_r(\text{key}_i, y)}$ (`||eta|| <= 1`, uniform on the unit disk perpendicular to $\mathbf{h}_i$):
      $$\boldsymbol{\eta} = r\cos\phi\,\mathbf{s}_i + r\sin\phi\,\mathbf{e}_2$$
    - Heading update: $\mathbf{h}' = \text{unit}(\mathbf{h}_i + \ell_k(s)[\tau_i(\mathbf{u}_{\text{trop}, i} - (\mathbf{u}_{\text{trop}, i}\cdot\mathbf{h}_i)\mathbf{h}_i) + \text{phototropism}\,\mathbf{g}_{\perp, i} + \text{wander\_rad\_per\_m}\,\boldsymbol{\eta}])$, with parallel-transported `side` (orthogonalized against $\mathbf{h}'$ if norm `> eps_vec`, else fallback cross product).
  - **Terminal apex flush (`l_cap = shoot_max_m * v(pa_i, lambda) * g_tip`):**
    `l_new(s) = min(l_cap, s * f_k * l_cap)`. Omit flush and all tentative children if `l_new(s) < min_flush_m`.
    - **If `do_relay == true` (dominant-continuation sympodial fork):** emit two forks of length `l_new(s)` tilted away from the updated heading $\mathbf{h}'$ (in the $(\mathbf{h}', \mathbf{s}')$ frame) at opposite keyed azimuths `phi0` and `phi0 + pi`:
      1. Dominant continuation tilted by `relay_dom_angle_frac * insertion_rad`, `pa = pa_step_yr(pa_i, rate)`, keeping parent `order` (preserves trunk orthotropy!).
      2. Codominant sister tilted by `relay_sis_angle_frac * insertion_rad`, `pa = min(1.0, pa_i + relay_pa_frac * pa_step_eff)`, `order = parent.order.saturating_add(1)`.
    - **If `do_relay == false` (normal continuation + subordinate laterals):**
      1. Continuation of length `l_new(s)` with `pa = pa_step_yr(pa_i, rate)`, keeping parent `order`.
      2. Subordinate laterals: `pa_lat = pa_i + pa_step_eff`, `v_lat = v(pa_lat, lambda)`, `l_lat = lat_flush_ratio * shoot_max_m * v_lat * g_tip * (l_new(s) / max(l_cap, eps_div))`, `order = parent.order.saturating_add(1)`. If `pa_lat < 1.0 && l_lat >= min_flush_m`: expected structural count `m_exp = branch_readiness * (l_new(s) / shoot_max_m) * v_lat`, keyed draw `m = floor(m_exp) + (u_lat < frac(m_exp))`.
  - **Epicormic wake shoot:** `l_epi(s) = min(l_cap_epi, s * f_epi * l_cap_epi)`, omitted if `< min_flush_m`, placed on upper side of parent midpoint, heading blended by `epicormic_up_blend` toward $+\hat{\mathbf{z}}$, `pa = pa_epi`, `order = 1`, with initial sprays `n_init = floor(init_fill_frac * N_cap(0) + 0.5)`.
  - **Bracketed two-sided $s \ge 0$ solve (unambiguous termination & probe accounting):**
    - Initialize `(s_best, state_best) = (0.0, pass2_baseline)` and probe counter `probes = 0`. Every `SolveSections` call in Pass 4 increments `probes` (stopping once `probes == solver_max_probes = 12`). Whenever any probe has `Cost(s) <= C_avail` and `s > s_best`, update `(s_best, state_best)`.
    - Probe 1: evaluate `Cost(1.0)`.
    - If `Cost(1.0) <= C_avail`: compute `s_sat = max_k(1 / max(f_k, eps_div))`. Probe 2: evaluate `Cost(s_sat)`. If `Cost(s_sat) <= C_avail`, return `(s_sat, state_sat)` immediately (all sinks truly saturated!). Otherwise bracket tightly from `s_lo = 1.0`: step `s_hi = min(s_sat, max(solver_bracket_grow * s_lo, C_avail / max(Cost(1.0), eps_div)))`, reusing probe 2 without re-evaluating whenever `s_hi == s_sat`, and repeating `s_lo = s_hi; s_hi = min(s_sat, solver_bracket_grow * s_lo)` while `Cost(s_hi) <= C_avail` and `probes < solver_max_probes`, then bisect `[s_lo, s_hi]` via `s_mid = 0.5 * (s_lo + s_hi)` until `probes == solver_max_probes`.
    - If `Cost(1.0) > C_avail`: set `[s_lo, s_hi] = [0.0, 1.0]`, probe `s_1 = C_avail / max(Cost(1.0), eps_div)` (updating `s_lo = s_1` if `Cost(s_1) <= C_avail` else `s_hi = s_1`), then bisect `[s_lo, s_hi]` via `s_mid = 0.5 * (s_lo + s_hi)` until `probes == solver_max_probes`.
    - When probes run out, return the strictly affordable `(s_best, state_best)`. Log `solver_leftover_share = (C_avail - Cost(s_best)) / C_gross` separately from saturation exudation.
  - **Single commit:** rebuild flat `Vec<Cohort>` sidecar once, commit sections/segments/buds, call `FinalizeReserveAndExude`.
- **Pass 5 (Integrated Euler-Bernoulli Sag + `TreeMesh` Stills Adapter):** Identical to `fn-373/BENCH-DESIGN.md` §4.

---

## 6. Paper Verification Results (`raw/paper_check_v2.py`)

Executed `python3 .flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/raw/paper_check_v2.py` (zero assertion failures):

### 6.1 12-Seed Full-3D Leader Heading Integration (Full Sun, Unlimited Carbon)

Integrates the exact §5.2 3D heading rule (orthotropic trunk tropism, disk-uniform wander $\boldsymbol{\eta}$, persistent sympodial relay tilt) on $z$ across 12 seeds:
- **Oak (ages 40 / 120 / 200 / 300):** `z` median `12.13 m` (`11.70..12.28`), `24.44 m` (`24.11..24.92`), `26.27 m` (`25.95..26.75`), `26.27 m` (`25.95..26.75`); age-300 heading elevation `79.9 deg`, horizontal offset `3.17 m`. Zero seeds below `25.95 m` (clears `>= 21.0 m` pass floor even under a 10% carbon-scarcity reduction).
- **Spruce (ages 40 / 80):** `z` median `16.19 m` (`16.19..16.20`) and `27.31 m` (`27.30..27.32`); heading elevation **`88.4 deg`** at both ages, horizontal offset `0.25 to 0.30 m` (laser-straight spire).

### 6.2 0D Conservation and Scarcity Check (`alpha_p = 2.0`, `beta_hyd = 0.75`, Zero Undeclared Floors)

| Species | Age | H (m) | Spread (m) | DBH (cm) | Leaf (m^2) | $g_{\text{hyd}}$ | Gross C | Maint C | Lf+Rt C | Wood C | ResOut | Exud C |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Oak | 40 | 12.2 | 9.6 | 54.0 | 291.7 | 0.77 | 150.0 | 23.3 | 21.7 | 69.1 | 26.7 | 34.6 |
| Oak | 80 | 19.5 | 15.5 | 99.0 | 757.8 | 0.56 | 290.9 | 67.0 | 56.5 | 157.4 | 87.4 | 8.5 |
| Oak | 120 | 23.3 | 18.6 | 134.6 | 1,081.3 | 0.47 | 351.9 | 99.2 | 80.6 | 172.1 | 0.0 | **0.0** |
| Oak | 200 | 24.6 | 19.6 | 183.4 | 1,204.8 | 0.44 | 370.6 | 111.9 | 89.8 | 131.0 | 152.4 | 37.9 |
| Oak | 300 | 24.6 | 19.6 | 223.9 | 1,204.8 | 0.44 | 370.6 | 111.9 | 89.8 | 119.0 | 152.4 | 49.9 |
| Spruce | 20 | 8.0 | 3.6 | 15.5 | 56.2 | 0.97 | 16.4 | 5.1 | 3.1 | 4.7 | 1.3 | 3.3 |
| Spruce | 40 | 15.3 | 6.8 | 32.2 | 201.2 | 0.88 | 56.7 | 20.3 | 9.2 | 18.9 | 8.9 | 7.7 |
| Spruce | 80 | 25.9 | 11.5 | 64.4 | 568.2 | 0.72 | 134.9 | 64.0 | 22.5 | 48.3 | 0.0 | **0.0** |

Conservation: Oak `max_eps_flow = 2.14e-16`, `max_eps_stock = 3.80e-16`, forced insolvency (`Pmax = 0.001`) halts cleanly (`alive = False`); Spruce `max_eps_flow = 2.19e-16`, `max_eps_stock = 3.82e-16`.
**Honest scarcity and girth reading:** In 0D, oak is carbon-limited (`Exud = 0.0`) for `48 / 300` years around ages 90 to 140, and exudation returns to `37.9 to 49.9 kg C/yr` at ages 200 to 300 once the single 0D leader reaches `pa = 1.0` (0D has no epicormic renewal or bearer expansion sinks). Also note that 0D oak DBH at age 40 is `54.0 cm` against the `50 cm` pass bar (0D imposes full `LAI = 4.0` from year 1; Fable 5.2's unshaded rule-only pipe check also flagged high age-40 oak girth risk at `64 to 67 cm`). Both 3D scarcity and 3D age-40 DBH will be measured directly in Bench v2 Stage 1.

### 6.3 Break-Even Ceilings and 4-Decimal PA Unshaded Analytical Census

- **Break-even ceilings:**
  - Oak: full-sun `H_ceil` = `30.3 m` (`P/H = 1.00`) / `27.1 m` (`1.15`); horizontal `R_ceil` at `z = 6 m` = `31.4 m` (1x pipe) / `18.2 m` (3x load sapwood; note 3x load is an illustrative scenario pending 3D measurement of `Mech%`).
  - Spruce: full-sun `H_ceil` = `34.2 m` (`1.00`) / `30.6 m` (`1.15`); horizontal `R_ceil` at `z = 6 m` = `35.4 m` (1x pipe) / `17.7 m` (3x load).
- **4-decimal PA unshaded analytical census (fixed-attenuation proxy, not pipe-sized; actual 3D pipe-sized leaf and DBH are measured in Bench v2 Stage 1):**

| Species | $\lambda$ / $\alpha$ | Order 0 max | Order 1 @40 / max | Order 2 max | Order 3 max | Unshaded Segs @40 | Unshaded Segs @Mature | Approx Leaf Proxy @40 / @Mature |
|---|---|--:|--:|--:|--:|--:|--:|--:|
| **Oak** | `0.50` / `1.00` | `26.90 m` | `7.29 m` / `10.02 m` | `3.04 m` | `0.35 m` | `6,716` | `29,878` (300) | `782 m^2` / `2,416 m^2` |
| **Spruce** | `0.72` / `2.57` | `40.84 m` | `4.69 m` / `6.51 m` | `0.40 m` | `0.00 m` | `2,691` | `6,600` (80) | `224 m^2` / `492 m^2` |
| **Birch** | `0.62` / `1.63` | `20.61 m` | `5.14 m` / `5.27 m` | `0.93 m` | `0.00 m` | `2,580` | `3,959` (80) | `227 m^2` / `294 m^2` |

(Cross-check from Fable 5.2's 3-seed pipe-sized rule-only run: spruce held `170 to 186 m^2` leaf and `29 to 31 cm` DBH at age 40; oak carried `408 to 644 m^2` at 40, `872 to 1,086 m^2` at 120, and `682 to 846 m^2` at 200 without epicormic renewal.)
- **0D `beta_hyd` 1.3x sweep at oak age 300 (`0.577 / 0.750 / 0.975`):** H `20.0 / 24.6 / 27.9 m` (`-18.7% / +13.4%`), Spread `15.9 / 19.6 / 22.2 m`, DBH `197.5 / 223.9 / 247.5 cm`.
- **0D `alpha_p` 1.3x sweep at oak age 300 (`1.538 / 2.000 / 2.600`):** H `24.9 / 24.6 / 24.4 m`, Spread `19.8 / 19.6 / 19.4 m`, DBH `225.2 / 223.9 / 222.6 cm`.
- **Subdivision invariance:** To be verified directly on actual Bench v2 Pass 3 Rust code by `R2` unit test 3 (`< 1e-12` on 1x vs 2x subdivided stem graphs).

---

## 7. Zero-Deviation Contract, Complete `R2` Tests, and Bench v2 Bars

### 7.1 Zero-Deviation Discipline

1. **Verbatim implementation.** Bench v2 code implements §3, §4, and §5 verbatim with zero undocumented constants, switches, or trait edits. Any experiment is committed and tagged separately before running.
2. **Every run is committed and logged.** Every measured run is executed from a committed git SHA, stdout saved in gitignored `raw/`, and peak RSS (`VmHWM` from `/proc/self/status`) printed on **every** CLI subcommand (`smoke`, `oak`, `spruce`, `perturb`).
3. **Module size and layout.** Flat `Vec<Segment>` + flat `Vec<Cohort>` sidecar (`[f32; 3]` spatial vectors, `f64` stock/accounting fields), every `.rs` file strictly under `400` lines.

### 7.2 Complete `R2` Unit Test Contract (Closing All 5 Stage 1 Gaps)

1. `cantilever_sag_matches_closed_form_all_three_loads`: verifies integrated Pass 5 sag within 1% against closed-form tip point load $F L^2/(2EI)$, uniform self-weight $w L^3/(6EI)$, **and** pure tip moment $M_0 L/(EI)$, plus `settle_fall` monotonicity and vertical-limit safety.
2. `safeguarded_mechanical_solver_handles_opposing_moments`: bracketed IVT solver converges under opposing distal and own moments with final stress `<= 1.001 * sigma_work_pa`.
3. `non_compounding_sink_weights_are_subdivision_invariant`: builds 1x and 2x subdivided stem graphs and runs the actual Pass 3 sink-weight function, asserting `< 1e-12` leader share difference.
4. `flat_cohort_sidecar_and_deciduous_aborted_branch_survival`: runs the actual multi-year `grow` loop verifying: (a) at most one `(bearer, birth_year)` cohort exists in the flat sidecar across Pass 2 + Pass 4 commits; (b) a deciduous non-main-stem branch whose terminal apex aborted (`terminal_alive == false`) while carrying sunlit foliage (`A_above_summer > 0`) survives `>= 5` consecutive years without false shedding, and sheds cleanly `2` years after shading drops it below break-even.
5. `carbon_conservation_normal_deficit_and_insolvency`: verifies `< 1e-6` arena-recomputed stock and flow conservation on oak 40, oak 300, a forced-deficit scenario **explicitly asserting `deficit_years > 0`**, and a forced-insolvency scenario (`alive == false`).
6. `smooth_bark_attenuation_and_actual_sapwood_breakeven`: verifies `N_cap(d)` declines monotonically in integer steps of at most `1` as $d$ increases (zero step jump `> 1`), and a mechanically-loaded limb (`S > S_need`) yields strictly higher `break_even_c` than a pipe-only limb of identical length.

### 7.3 Bench v2 Measurement & Perturbation Bars

All empirical pass bars for Oregon white oak (ages 40, 120, 200, 300), Stage 2 (`Carried` vs `ExplicitFine`), and Stage 3 (Norway spruce age 40) carry over from `fn-373/BENCH-DESIGN.md` §6, strengthened to test Bench v2's levers directly:
- **Expanded 1.3x perturbation set (12 oak seeds at age 300):** Test `x1.3` and `/1.3` on **all seven** model-form levers: `alpha_p`, `beta_hyd`, `gamma`, `r_wake`, `pa_step_mult`, `pa_rate_mult`, and `relay_pa_frac`. Target: `0 / 12` collapsed seeds and median H, DBH, and spread shifts `< 40%` (host-proposed extension of Stage 0's 3-lever bar; thresholds pending owner confirmation if any lever sits near the boundary).
- **Active `gamma` & scarcity telemetry (host-proposed diagnostic bar):** Log `scarcity_year_share` (fraction of years 1..300 where `s_best < s_sat` or deficit ran), `solver_leftover_share`, and `exud_share` at ages 40, 120, 200, and 300. `gamma` counts as actively exercised only when `scarcity_year_share >= 10%` AND the 1.3x `gamma` sweep moves at least one of age-300 H, DBH, spread, or leaf area by more than `max(1.0%, 2 * null_noise)`.
- **Owner's eye on stills:** Bare and leafed PR #163 camera sheets at ages 40, 120, 200, and 300 (seeds `1001, 1007, 1012`) are presented directly to the owner for visual verdict.
