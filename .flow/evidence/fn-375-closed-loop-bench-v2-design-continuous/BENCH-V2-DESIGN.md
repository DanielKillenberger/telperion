# Closed-Loop Growth-Unit Bench v2: Design, Paper Arithmetic, and Zero-Deviation Contract, 22 Nov 2026

Spec: `fn-375-closed-loop-bench-v2-design-continuous`. Follows Stage 0 (`fn-373/BENCH-SOURCES.md`, `fn-373/BENCH-DESIGN.md`) and Stage 1 (`fn-374/STAGE1-RESULTS.md`, `fn-374/FABLE-REVIEW.md`), incorporating the owner's 22 Nov 2026 direction to continue pushing the closed-loop bench without a timebox. No bench Rust code is modified in this spec.

## 1. Why Bench v2 Changes Exactly Four Mechanisms

Stage 1 demonstrated flat-arena speed (`12.0 ms` at age 40, `1.56 s` at age 300, `14.4 MiB` RSS at `5,752` segments, arena stock error `< 2e-14`), and exposed four missing mechanisms in the Stage 0 equations:

1. **Unbounded outer-axis branching and elongation.** Stage 0 spawned `2.5` (oak) or `4.0` (spruce) explicit structural axes on every flush at every order, producing a `3.5^y` branching explosion, and Iteration 1's ad-hoc `fork_light` gate turned unbranched outer tips into 20 m straight quills. Bench v2 adds continuous **physiological age** `pa` in `[0, 1]` (Barthélémy & Caraglio 2007, `PMC2802949`) with unified apical vigor $v(pa, \lambda) = (1 - pa)^{\lambda / (1 - \lambda)}$, so higher-PA outer axes smoothly taper into determinate carried fine-twig sprays without order caps or binary switches.
2. **Horizontal hydraulic free ride.** Stage 0's `q = (z + 0.5 * L_path) / H_0` penalized horizontal reach at one-third of vertical reach. Bench v2 normalizes Darcy conductance to $q = (z_+ + \alpha_p L_{\text{path}}) / ((1 + \alpha_p)\,\beta_{\text{hyd}}\,H_0)$ with $\alpha_p = 2.0$ (viscous xylem friction exceeding gravity; Ryan & Yoder 1997, Koch et al. 2004).
3. **Absent leaf dark respiration and fine-root maintenance respiration.** Stage 0 charged only wood maintenance respiration, contributing to `41.8%` carbon exudation in Run 1 (`gamma` unexercised). Bench v2 adds sourced `leaf_dark_resp_rate` (`PMC6980561`) and `froot_maint_rate` (`PMC7888599`) in both Pass 2 maintenance and `break_even_c`.
4. **Pipe-only break-even ignoring load sapwood and hard bark switch.** Stage 0 priced only ideal pipe sapwood in `break_even_c`, ignoring extra mechanical load sapwood built by `SolveSections`; Stage 1 also added an undeclared `6 cm` binary bark switch. Bench v2 accumulates actual ancestor sapwood burden in Pass 2 and replaces the binary bark switch with smooth exponential attenuation $\exp(-d_i / d_{\text{bark}})$.

---

## 2. Sourced Physiological Deltas (Extending `fn-373/BENCH-SOURCES.md`)

All wood, pipe, leaf LMA, root ratio, bud stock, and empirical validation targets from `fn-373/BENCH-SOURCES.md` stand unchanged. Bench v2 adds or updates these tagged inputs:

| Parameter | Oak (*Q. garryana* / *Q. robur* proxy) | Spruce (*Picea abies*) | Source and read depth |
|---|--:|--:|---|
| `leaf_dark_resp_rate` (kg C / kg C leaf / yr) | **1.40** (`0.0418 kg C/m^2/yr`) | **0.35** (`0.0315 kg C/m^2/yr`) | Oak: `[full text + arithmetic]` Visakorpi et al. 2020 `PMC6980561` Table 1 (*Q. robur* $R_d = 0.46\text{ }\mu\text{mol CO}_2\text{ m}^{-2}\text{ s}^{-1}$ x 175 nights x 12 h / `0.0298 kg C/m^2` LMA = `1.40`). Spruce: `[estimate]` evergreen needle per-mass dark respiration. |
| `froot_maint_rate` (kg C / kg C fine root / yr) | **0.95** (`0.0283 kg C/m^2/yr`) | **0.35** (`0.0315 kg C/m^2/yr`) | Oak: `[full text + arithmetic]` BIOME-BGC `PMC7888599` Table 1 fine-root N maintenance (`0.218 kg C / kg N / day`, fine-root `C:N = 42`, scaled by $Q_{10}=2.0$ from `20 C` to `10 C` -> `0.95 kg C / kg C / yr`). Spruce: `[estimate]` conifer slower evergreen fine-root maintenance. |
| `pa_step_branch` (`[0, 1]`) | **0.28** | **0.32** | `[estimate]` continuous physiological-age step on subordinate lateral forks, anchored to Barthélémy & Caraglio 2007 `PMC2802949` `[full text]` (`fn-351/RENEWAL-SOURCES.md`). |
| `pa_aging_rate` (`yr^-1`) | **0.008** | **0.005** | `[estimate]` continuous meristem drift rate anchored to Barthélémy & Caraglio 2007 `PMC2802949` `[full text]` and White 1998 oak 80 to 120 yr crown plateau (`fn-351/RENEWAL-SOURCES.md`). |
| `fine_shoot_len_m` ($\ell_f$, m) | **0.22** | **0.16** | `[estimate]` determinate carried fine-twig spray length (oak short-twig spray; spruce lateral branchlet carrying Bellan 2019 shootlets). |
| `fine_shoot_leaf_m2` ($a_f$, m^2 / spray) | **0.045** | **0.024** | `[estimate]` oak ~25 leaves x `18.1 cm^2` (`PMC6980561` `[full text]`); spruce ~18 shootlets x `13.4 cm^2` (Bellan 2019 `[full text]`). |
| `alpha_p` (shared model constant) | **2.0** | **2.0** | `[estimate]` Darcy viscous-to-gravity xylem potential drop ratio (gravity `0.0098 MPa/m`, daytime viscous friction `~0.02 MPa/m`; Koch et al. 2004, Ryan & Yoder 1997). Primary 1.3x perturbation parameter. |
| `beta_hyd` (shared model constant) | **0.75** | **0.75** | `[estimate]` half-conductance hydraulic height fraction of species ceiling $H_0$ (Koch et al. 2004 ~50% conductance drop well below ceiling). |

---

## 3. Complete `Traits` and `ModelConstants` Tables (Zero Hidden Constants)

No species enum, name, or conditional branch appears anywhere in shared code. Every numeric constant in code must appear in one of these two tables.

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
| Leaf | `leaf_dark_resp_rate` | kg C / kg C / yr | 1.40 | 0.35 | §2 `[full text + arithmetic]` / `[estimate]` |
| Leaf | `froot_maint_rate` | kg C / kg C / yr | 0.95 | 0.35 | §2 `[full text + arithmetic]` / `[estimate]` |
| Leaf | `leaf_years` | yr | 1.0 | 6.0 | `BENCH-SOURCES.md` §3 `[full text]` / `[abstract]` |
| Leaf | `p_max` | kg C / m^2 / yr | 0.90 | 0.45 | `BENCH-SOURCES.md` §3 `[arithmetic/estimate]` |
| Leaf | `light_half` ($L_{1/2}$) | dimless | 0.13 | 0.12 | `BENCH-SOURCES.md` §3 `[full text]` / `[estimate]` |
| Leaf | `extinction_k` | dimless | 0.50 | 0.50 | `BENCH-SOURCES.md` §3 `[full text]` |
| Roots | `fine_root_ratio` ($r_{\text{froot}}$) | C / leaf C | 1.0 | 1.0 | `BENCH-SOURCES.md` §3 `[full text]` |
| Roots | `coarse_root_ratio` ($r_{\text{croot}}$) | C / stem C | 0.30 | 0.30 | `BENCH-SOURCES.md` §3 `[full text]` |
| Hydraulics | `height_scale` ($H_0$) | m | 34.8 | 61.0 | `BENCH-SOURCES.md` §2 `[record, calibrated height]` |
| Geometry | `shoot_max_m` ($L_{\text{shoot,max}}$) | m/yr | 0.34 | 0.44 | `BENCH-SOURCES.md` §3 `[full text]` / `[estimate, calibrated height]` |
| Geometry | `apical_control` ($\lambda$) | `(0, 1)` | 0.50 | 0.72 | `[estimate]` exponent $\alpha(\lambda) = \lambda / (1 - \lambda)$ |
| Geometry | `branch_readiness` | buds / full flush | 1.8 | 6.5 | `[estimate]` structural laterals at full vigor |
| Geometry | `pa_step_branch` | `[0, 1]` | 0.28 | 0.32 | §2 `[estimate]` physiological-age step on lateral fork |
| Geometry | `pa_aging_rate` | yr^-1 | 0.008 | 0.005 | §2 `[estimate]` annual meristem drift rate |
| Geometry | `insertion_rad` | rad | 0.85 | 1.15 | `[estimate]` lateral fork angle from parent heading |
| Geometry | `lateral_angle_target` | rad | +0.45 | -0.05 | `[estimate]` plagiotropic elevation target |
| Geometry | `tropism` | rad/m | 0.25 | 0.45 | `[estimate]` orthotropic / plagiotropic restoring rate |
| Geometry | `phototropism` | rad/m | 0.22 | 0.12 | `[estimate]` saturated light-gradient steering weight |
| Geometry | `wander_rad_per_m` | rad/m | 0.28 | 0.08 | `[estimate]` keyed per-unit heading wander |
| Geometry | `sympodial_abort` | `[0, 1]` | 0.08 | 0.0 | `[estimate]` annual sympodial relay fork rate |
| Geometry | `phyllotaxis_rad` | rad | 2.39996 | 1.25664 | `BENCH-SOURCES.md` §4 `[full text/geometry]` |
| Renewal | `bud_stock_per_m` | buds/m | 60.0 | 10.0 | `BENCH-SOURCES.md` §4 `[full text]` / `[estimate]` |
| Renewal | `bud_decay_rate` | yr^-1 | 0.025 | 0.08 | `BENCH-SOURCES.md` §4 `[estimate]` |
| Fine organ | `fine_shoot_len_m` ($\ell_f$) | m | 0.22 | 0.16 | §2 `[estimate]` determinate carried fine-twig spray |
| Fine organ | `fine_shoot_leaf_m2` ($a_f$) | m^2 / spray | 0.045 | 0.024 | §2 `[estimate]` leaf area per fine-twig spray |

### 3.2 Complete Shared `ModelConstants`

| Constant | Value | Role | Perturbation status |
|---|--:|---|---|
| `alpha_p` | `2.0` | Darcy viscous-to-gravity xylem path weight | **Primary 1.3x perturbation** |
| `gamma` | `0.75` | Per-sink photosynthetic efficiency exponent ($e_k^\gamma$) | **Primary 1.3x perturbation (must be exercised)** |
| `r_wake` | `0.08 yr^-1` | Epicormic release rate per distal-loss x light x conductance | **Primary 1.3x perturbation** |
| `beta_hyd` | `0.75` | Half-conductance hydraulic length as fraction of $H_0$ | Continuous secondary |
| `min_flush_m` | `0.01 m` | Minimum committed structural flush length | Architectural floor |
| `lat_flush_ratio` | `0.50` | Initial lateral flush length as share of `L_shoot_max * v_lat * g` | Continuous secondary |
| `acrotony_start` | `0.75` | Distal zone `[0.75, 1.0]` along flush where laterals attach | Continuous secondary |
| `abort_min_h` | `2.0 m` | Minimum tip height before `sympodial_abort` can fire | Guard |
| `relay_pa_max` | `0.75` | Physiological age ceiling above which sympodial relay tapers to 0 | Continuous taper |
| `relay_pa_frac` | `0.25` | Fraction of `pa_step_branch` added to each codominant relay fork | Continuous secondary |
| `relay_angle_frac` | `0.55` | Half-angle fraction of `insertion_rad` on sympodial relay fork | Continuous secondary |
| `pa_age_base` | `0.25` | Base multiplier in `pa_next = min(1, pa + rate * (base + slope * pa))` | Continuous secondary |
| `pa_age_slope` | `1.50` | PA-acceleration slope in annual meristem aging | Continuous secondary |
| `epi_pa_floor` | `0.35` | Minimum rejuvenated PA of a released epicormic shoot (`max(pa_step_branch, epi_pa_floor)`) | Continuous secondary |
| `epicormic_up_blend` | `0.70` | Blend toward $+\hat{\mathbf{z}}$ for released epicormic shoots | Continuous secondary |
| `spray_per_m` | `20.0 m^-1` | Fine-twig bearer capacity density before smooth bark attenuation | Continuous secondary |
| `d_bark_m` | `0.04 m` | Smooth exponential bark attenuation diameter scale `exp(-d_i / d_bark_m)` | Continuous secondary |
| `g_light_half` | `0.15` | Gradient saturation half-constant `g_perp / (||g_perp|| + g_light_half)` | Continuous secondary |
| `bare_shed_years` | `2` | Consecutive zero-summer-leaf, zero-living-apex years before shedding | Discrete structural |
| `seed_init_shoots` | `3` | Initial seedling fine-twig sprays at $y = 0$ | Boundary condition |
| `seed_init_nsc` | `0.05 kg C` | Initial seedling NSC reserve at $y = 0$ | Boundary condition |
| `fine_slot_salt` | `0` | Slot salt for Stage 2 null-noise control | Control input |

---

## 4. Flat Arena Layout (`R1` Contract)

One contiguous parent-first arena `Vec<Segment>` pairs with one flat sidecar `Vec<Cohort>` (`cohort_start: u32`, `cohort_len: u16`; zero per-segment heap allocations). Geometry fields live in `f32` (`~88 bytes/segment`); all `SolveSections` moment transport and carbon accounting run in `f64`. Every Rust source file under `bench/src/` stays strictly under `400` lines.

```rust
struct Segment {
    parent: u32,          // u32::MAX for root collar
    key: u64,             // pure hash(seed, parent_key, role_tag, slot, birth_year)
    base: [f32; 3],       // metres, Z up (unsagged growth space)
    tip: [f32; 3],
    heading: [f32; 3],    // unit vector
    side: [f32; 3],       // unit vector perpendicular to heading
    length: f32,          // metres
    path_len: f32,        // metres from root collar to tip along wood
    section: f32,         // total wood area T (m^2), monotone non-decreasing
    sapwood: f32,         // active living sapwood area S (m^2), 0 <= S <= T
    pa: f32,              // continuous physiological age in [0.0, 1.0]
    cohort_start: u32,    // slice start into flat Vec<Cohort> sidecar
    cohort_len: u16,      // active cohort count for this segment
    birth_year: u16,
    peak_distal_leaf: f32,// historical max summer living leaf area in subtree beyond segment
    dormant_buds: f32,    // remaining dormant epicormic bud stock on this segment
    bare_years: u8,       // consecutive years with zero summer subtree leaf & zero living apexes
    order: u8,            // diagnostic branching order only (never read by vigor or allocation)
    flags: u8,            // bit 0: terminal_alive, bit 1: attached_alive
}

struct Cohort {
    birth_year: u16,      // invariant identity key; at most ONE cohort per (bearer, birth_year)
    shoot_count: u32,     // total integer sprays born in birth_year (slots 0..shoot_count)
    orig_leaf_area: f32,  // initial leaf area at birth (shoot_count * a_f)
    leaf_area: f32,       // current living leaf area = orig_leaf_area * surv(age)
    wood_vol: f32,        // fine-twig wood volume (m^3) carried by this cohort
}
```

Disjoint same-year slot keying (`hash(bearer.key, birth_year, slot, fine_slot_salt)`), fine-shoot wood/mass accounting, and $y = 0$ zero-aging initialization match `fn-373/BENCH-DESIGN.md` §3 verbatim (with `pa = 0.0` and `seed_init_shoots = 3` at $y = 0$).

---

## 5. Exact Bench v2 Yearly Cycle Equations

Passes 1 to 4 run in unsagged growth space; Pass 5 sags once for rendering. `SolveSections` (frozen snapshot `(T_prev, S_kept)`, pipe target, `f64` vector moment transport, bracketed mechanical solve with final stress `<= 1.001 * sigma_work_pa`, exact heartwood identity) and `FinalizeReserveAndExude` are identical to `fn-373/BENCH-DESIGN.md` §4.

### 5.1 Core Continuous Laws

- **Normalized Darcy hydraulic conductance:**
  $$q(z, L_{\text{path}}) = \frac{\max(0, z) + \alpha_p L_{\text{path}}}{(1 + \alpha_p)\,\beta_{\text{hyd}}\,H_0}, \qquad g(z, L_{\text{path}}) = \frac{1}{1 + q^2}$$
- **Unified continuous physiological vigor (zero `order` dependence, zero species branches):**
  $$\alpha(\lambda) = \frac{\text{clamp}(\lambda, 0.05, 0.95)}{1 - \text{clamp}(\lambda, 0.05, 0.95)}, \qquad v(pa, \lambda) = \max(0,\; 1 - pa)^{\alpha(\lambda)}$$
- **Annual physiological aging along a continuing axis:**
  $$pa_{\text{next}} = \min\!\bigl(1.0,\; pa + \text{pa\_aging\_rate} \cdot (\text{pa\_age\_base} + \text{pa\_age\_slope} \cdot pa)\bigr)$$
- **Smooth exponential bark attenuation on bearer capacity (evaluated from frozen Pass 2 `T_prev[i]`):**
  $$d_i = 2\sqrt{\frac{T_{\text{prev}, i}}{\pi}}, \qquad N_{\text{cap}, i} = \text{round}\!\left(\text{spray\_per\_m} \cdot \ell_i \cdot \exp\!\left(-\frac{d_i}{d_{\text{bark}}}\right)\right)$$
  (Note: `N_cap` is `0` on thick barked boughs and `>= 1` on thin outer twigs; surviving evergreen cohorts are never prematurely deleted when `N_cap` drops, and Pass 2 replacement is bounded by `room = N_cap.saturating_sub(n_surv)`.)
- **Actual ancestor sapwood burden (computed top-down once in Pass 2a from summer state BEFORE litterfall):**
  For each living segment $i$ with current sapwood $S_i$, summer subtree leaf $A_{\text{above,summer}, i}$, and updated `peak_distal_leaf[i]`:
  $$s_{\text{eff}, i} = \max\!\left(\frac{1}{R_{LS}\cdot 10^4},\; \frac{S_i}{\max(A_{\text{above,summer}, i},\; \text{peak\_distal\_leaf}_i,\; 10^{-6})}\right)$$
  $$\text{path\_sap\_base}_i = \begin{cases} 0 & \text{if root collar} \\ \text{path\_sap\_tip}_{\text{parent}(i)} & \text{otherwise} \end{cases}, \qquad \text{path\_sap\_tip}_i = \text{path\_sap\_base}_i + s_{\text{eff}, i}\,\ell_i$$
  $$\text{path\_sap\_mid}_i = \text{path\_sap\_base}_i + 0.5\,s_{\text{eff}, i}\,\ell_i + \frac{0.5\,\ell_f}{R_{LS}\cdot 10^4}$$
  Using `max(A_above_summer, peak_distal_leaf)` charges full mechanical load-wood cost on growing cantilevered limbs while avoiding a divide-by-zero singularity on newly retrenching limbs where dormant epicormic buds wake to rebuild lost crown.
- **Full path-cost break-even law (with sourced leaf dark + fine-root maintenance respiration):**
  $$p(L, z, L_{\text{path}}) = P_{\max}\,\frac{L}{L + L_{1/2}}\,g(z, L_{\text{path}})$$
  $$c_{\text{leaf+maint}} = \frac{c_{\text{leaf}}(1 + r_{\text{froot}}) + (v_f/a_f)c_{\text{wood}}(1 + r_{\text{croot}})}{\text{leaf\_years}} + \text{lma\_c}\bigl(\text{leaf\_dark\_resp\_rate} + r_{\text{froot}}\,\text{froot\_maint\_rate}\bigr) + \frac{v_f}{a_f}\rho_C r_m$$
  $$c_{\text{be}}(\text{path\_sap}) = c_{\text{leaf+maint}} + \text{path\_sap} \cdot \left(\frac{c_{\text{wood}}(1 + r_{\text{croot}})}{N_{\text{sap}}(y)} + \rho_C r_m\right)$$

### 5.2 Annual Pass Sequence (Deltas vs `fn-373/BENCH-DESIGN.md` §4)

- **Pass 1 (Light):** Unchanged 0.5 m 9-direction Beer-Lambert lattice (`Carried` deposits at bearer midpoint; `ExplicitFine` in Stage 2 deposits and samples at each fine twig's tip).
- **Pass 2 (Assimilation, Maintenance, Solvency, Litterfall, Baseline Sizing):**
  - Whole-tree maintenance due includes wood sapwood respiration AND sourced leaf + fine-root maintenance:
    $$R_{\text{maint,due}} = \sum_i \bigl[(S_i \ell_i + V_{\text{fine}, i})\,\rho_C\,r_m + A_{f, i}\,\text{lma\_c}\,(\text{leaf\_dark\_resp\_rate} + r_{\text{froot}}\,\text{froot\_maint\_rate})\bigr]$$
  - Compute `A_above_summer` and update `peak_distal_leaf` BEFORE litterfall; accumulate `path_sap_mid` and `path_sap_tip` top-down.
  - Freeze `(T_prev, S_kept)` ONCE, decay `dormant_buds`, retire terminal apexes where $p(\mathbf{t}_i) \le c_{\text{be}}(\text{path\_sap\_tip}_i)$ OR `shoot_max_m * v(pa_i, lambda) * g_tip < min_flush_m`.
  - Run continuous `leaf_years` cohort aging/litterfall and `bare_years >= 2` non-main-stem shedding (checking `A_above_summer == 0` AND zero living terminal apexes in subtree).
  - Pass 2 replacement demand on profitable bearers ($p_{\text{mid}, i} > c_{\text{be}}(\text{path\_sap\_mid}_i)$): `n_rep_i = min(round(shed_area_i / a_f), N_cap_i.saturating_sub(n_surv_i))`. Surplus vs deficit (both $\beta$-scaling and integer-$K$ bisection) matches Stage 0 verbatim.
- **Pass 3 (Non-Compounding Sink Weights, Zero `order` Dependence):**
  - Every profitable sink $k$ has efficiency margin $e_k = (p_k - c_{\text{be}, k}) / P_{\max} \in (0, 1]$.
  - Apical structural extension and epicormic wake sinks carry physiological vigor weight $v(pa_k, \lambda)$:
    $$w_{\text{apex}, k} = e_k^\gamma \cdot c_{k, \text{est}} \cdot v(pa_k, \lambda)$$
  - Bearer fine-foliage expansion sinks are not subject to apical-dominance inhibition (so aged outer twigs with $pa \to 1.0$ remain fundable leafy domes):
    $$w_{\text{bearer}, i} = e_i^\gamma \cdot c_{\text{bearer,est}, i}$$
    Both weights depend only on the sink's own $(e_k, c_{\text{est}}, pa_k)$ with zero chain compounding.
  - Pre-draw keyed random uniforms ONCE in Pass 3 (before Pass 4 scaling `s`):
    - `do_relay` for each terminal apex: `tip_z > abort_min_h && pa < relay_pa_max && u_abort < sympodial_abort * (1.0 - pa / relay_pa_max)`.
    - `u_lat` for lateral count rounding and `u_bearer` for bearer expansion rounding.
    - Epicormic wake candidate: keyed draw `u_wake < r_wake * delta_loss * (L_mid / (L_mid + L_half)) * g_mid` on living segments with `dormant_buds >= 1.0` and $p_{\text{mid}} > c_{\text{be}}(\text{path\_sap\_mid})$; wakes with `pa_epi = min(0.85, max(pa_step_branch, epi_pa_floor))`.
- **Pass 4 (Pure Monotone `BuildProposal(s)`, Two-Sided $s \ge 0$ Solve, Single Commit):**
  - **Saturated phototropism & continuous PA-weighted tropism:**
    - Saturated perpendicular light gradient: $\mathbf{g}_{\perp, i} = \nabla_{\perp} L_i / (\|\nabla_{\perp} L_i\|_2 + g_{\text{light,half}})$.
    - Continuous orthotropic-to-plagiotropic blend (no `order == 0` branch!): weight toward $+\hat{\mathbf{z}}$ is $(1 - pa_i)^2$, weight toward elevation `lateral_angle_target` (gently relaxing toward horizontal as `pa` rises: $\theta_{\text{target}}(pa) = \text{lateral\_angle\_target} \cdot (1 - 0.5\,pa)$) is $1 - (1 - pa_i)^2$, restoring rate $\tau_i = \text{tropism} \cdot (1 - \lambda \cdot (1 - (1 - pa_i)^2))$.
    - Heading update: $\mathbf{h}' = \text{unit}(\mathbf{h}_i + \ell_k(s)[\tau_i \mathbf{u}_{\text{trop}, i} + \text{phototropism}\,\mathbf{g}_{\perp, i} + \text{wander\_rad\_per\_m}\,\boldsymbol{\eta}])$, with parallel-transported `side`.
  - **Terminal apex flush length:**
    `l_cap = shoot_max_m * v(pa_i, lambda) * g_tip`; `l_new(s) = min(l_cap, s * f_k * l_cap)`. Omit flush and all lateral children if `l_new(s) < min_flush_m`.
  - **Sympodial relay fork (`do_relay == true`):**
    Emit 2 codominant relay forks of length `l_new(s)`, `pa_fork = min(1.0, pa_i + relay_pa_frac * pa_step_branch)`, tilted by `relay_angle_frac * insertion_rad` at opposite keyed azimuths `phi0` and `phi0 + pi`.
  - **Normal continuation + subordinate laterals (`do_relay == false`):**
    - Continuation of length `l_new(s)` with `pa_cont = pa_step_yr(pa_i, pa_aging_rate)`.
    - Subordinate laterals: `pa_lat = pa_i + pa_step_branch`, `v_lat = v(pa_lat, lambda)`, `l_lat = lat_flush_ratio * shoot_max_m * v_lat * g_tip * (l_new(s) / max(l_cap, 1e-9))`. If `pa_lat < 1.0 && l_lat >= min_flush_m`: expected structural count `m_exp = branch_readiness * (l_new(s) / shoot_max_m) * v_lat`, keyed draw `m = floor(m_exp) + (u_lat < frac(m_exp))` (strictly monotone in $s$!).
  - **Initial fine-twig cohort on each new structural segment of length $\ell$:**
    `n_init = max(1, round(spray_per_m * l))` (at birth `d ~ 0`, so `exp(-d / d_bark_m) ~ 1`).
  - **Two-sided $s \ge 0$ solve & commit-only mutation:** Identical to `fn-373/BENCH-DESIGN.md` §4 (rebuild flat `Vec<Cohort>` sidecar cleanly once at commit).
- **Pass 5 (Integrated Euler-Bernoulli Sag + `TreeMesh` Stills Adapter):** Identical to `fn-373/BENCH-DESIGN.md` §4.

---

## 6. Paper Verification Results (`raw/paper_check_v2.py`)

Executed `python3 .flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/raw/paper_check_v2.py` (zero assertion failures):

### 6.1 0D Conservation and Scarcity Check (`alpha_p = 2.0`, `beta_hyd = 0.75`)

| Species | Age | H (m) | Spread (m) | DBH (cm) | Leaf (m^2) | $g_{\text{hyd}}$ | Gross C | Maint C | Lf+Rt C | Wood C | ResOut | Exud C |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Oak | 40 | 12.2 | 9.6 | 54.0 | 291.6 | 0.77 | 149.9 | 26.6 | 21.7 | 69.1 | 26.7 | 31.2 |
| Oak | 80 | 19.5 | 15.5 | 99.0 | 757.7 | 0.56 | 290.9 | 75.9 | 56.4 | 157.4 | 87.0 | **0.0** |
| Oak | 120 | 22.8 | 18.2 | 133.8 | 1,037.5 | 0.48 | 345.1 | 107.3 | 77.3 | 160.5 | 0.0 | **0.0** |
| Oak | 200 | 24.3 | 19.4 | 181.7 | 1,176.7 | 0.45 | 366.6 | 123.1 | 87.7 | 136.2 | 148.2 | 19.5 |
| Oak | 300 | 25.1 | 20.0 | 223.1 | 1,251.1 | 0.44 | 376.7 | 131.4 | 93.2 | 137.6 | 159.6 | 14.4 |
| Spruce | 20 | 8.2 | 3.7 | 15.9 | 59.2 | 0.97 | 17.2 | 3.7 | 3.2 | 5.0 | 1.4 | 5.1 |
| Spruce | 40 | 15.5 | 6.9 | 32.7 | 206.3 | 0.88 | 58.0 | 14.8 | 9.4 | 19.5 | 9.2 | 13.7 |
| Spruce | 80 | 26.4 | 11.7 | 65.3 | 590.3 | 0.72 | 138.2 | 48.6 | 23.9 | 59.8 | 44.9 | 4.7 |

Conservation: Oak `max_eps_flow = 2.24e-16`, `max_eps_stock = 4.33e-16`, forced insolvency (`Pmax = 0.001`) halts cleanly (`alive = False`); Spruce `max_eps_flow = 2.33e-16`, `max_eps_stock = 2.81e-16`. Oak hits active carbon scarcity (`Exud = 0.0`) by age 80 to 120 (scope caveat: 0D uses fixed `crown_lai` and `spread_ratio`; 3D scarcity must be verified directly by $\gamma$ perturbation in Bench v2 Stage 1).

### 6.2 Break-Even Ceilings and Actual Sapwood Overload Penalty

- **Oak:** Full-sun `H_ceil` = `28.8 m` (`P/H = 1.00`) and `25.8 m` (`P/H = 1.15`). Full-sun horizontal `R_ceil` at `z = 6 m` = `29.6 m` (1x pipe) and `17.3 m` (3x mechanical load sapwood). Break-even light rises from `3.8%` (low interior) to `8.8%` (mid bough 1x) to `31.2%` (mid bough 3x load) to `52.8%` (high outer crown `z = 24 m, L = 28 m`).
- **Spruce:** Full-sun `H_ceil` = `37.5 m` (`P/H = 1.00`) and `33.5 m` (`P/H = 1.15`). Full-sun horizontal `R_ceil` at `z = 6 m` = `39.3 m` (1x pipe) and `19.7 m` (3x load).

### 6.3 Continuous Tree-Space PA Trajectories and Unshaded Segment Upper Bounds

| Species | $\lambda$ / $\alpha(\lambda)$ | Order 0 max | Order 1 @40 / max | Order 2 max | Order 3 max | Unshaded Segs @40 | Unshaded Segs @Mature |
|---|---|--:|--:|--:|--:|--:|--:|
| **Oregon white oak** | `0.50` / `1.00` | `26.90 m` | `7.29 m` / `10.02 m` | `3.04 m` | `0.35 m` | `8,755` | `34,991` (age 300) |
| **Norway spruce** | `0.72` / `2.57` | `40.84 m` | `4.69 m` / `6.51 m` | `0.40 m` | `0.00 m` (carried) | `5,150` | `21,197` (age 80) |
| **Silver birch** (check) | `0.62` / `1.63` | `20.61 m` | `5.14 m` / `5.27 m` | `0.93 m` | `0.00 m` (carried) | `3,304` | `6,852` (age 80) |

- **Smooth bark attenuation** on a `0.25 m` segment (`spray_per_m = 20`, `d_bark = 0.04 m`): `N_cap = 4` at `d = 0.5 to 1 cm` (`0.180 m^2` oak leaf), `3` at `2 cm`, `2` at `4 cm`, `1` at `6 cm`, `0` at `>= 10 cm`.
- **Non-compounding subdivision invariance:** `diff(1x, 2x, 300x) = 0.0e+00`.

---

## 7. Zero-Deviation Implementation Contract, Complete `R2` Tests, and Frozen Bars

### 7.1 Zero-Deviation Discipline (Closing Stage 1 Audit Gaps)

1. **Verbatim implementation.** Bench v2 code must implement §3, §4, and §5 verbatim with zero undocumented constants, switches, or trait edits. Any experimental change requires a separate committed design update or explicit commit-tagged ablation row before running.
2. **Every run is committed and logged.** Every measured configuration (12-seed suite, 1.3x perturbation, stills) is run from a committed git SHA with raw stdout saved in gitignored `raw/` and peak RSS (`VmHWM` from `/proc/self/status`) printed on **every** CLI subcommand (`smoke`, `oak`, `spruce`, `perturb`).
3. **Module size and layout.** Flat `Vec<Segment>` + flat `Vec<Cohort>` sidecar (`f32` geometry, `f64` accounting), every `.rs` file under `400` lines.

### 7.2 Complete `R2` Unit Test Contract (Closing All 5 Stage 1 Test Gaps)

1. `cantilever_sag_matches_closed_form_all_three_loads`: verifies integrated Pass 5 sag within 1% against closed-form tip point load $F L^2/(2EI)$, uniform self-weight $w L^3/(6EI)$, **and** pure tip moment $M_0 L/(EI)$, plus `settle_fall` monotonicity and vertical-limit safety.
2. `safeguarded_mechanical_solver_handles_opposing_moments`: bracketed IVT solver converges under opposing distal and own moments with final stress `<= 1.001 * sigma_work_pa`.
3. `non_compounding_sink_weights_are_subdivision_invariant`: runs the actual Pass 3 sink-weight function on 1x and 2x subdivided stem graphs and asserts `< 1e-12` leader share difference.
4. `flat_cohort_sidecar_and_deciduous_aborted_branch_survival`: runs the actual multi-year `grow` loop verifying: (a) at most one `(bearer, birth_year)` cohort exists in the flat sidecar across Pass 2 + Pass 4 commits; (b) a deciduous non-main-stem branch whose terminal apex aborted (`terminal_alive == false`) while still carrying sunlit foliage (`A_above_summer > 0`) survives `>= 5` consecutive years without false shedding, and sheds cleanly `2` years after its light drops below break-even.
5. `carbon_conservation_normal_deficit_and_insolvency`: verifies `< 1e-6` arena-recomputed stock and flow conservation on oak 40, oak 300, a forced-deficit scenario **explicitly asserting the deficit branch (`deficit_years > 0`) executed**, and a forced-insolvency scenario (`alive == false`).
6. `smooth_bark_attenuation_and_actual_sapwood_breakeven`: verifies `N_cap` declines monotonically with diameter without a step discontinuity, and a mechanically-loaded limb (`S > S_need`) yields strictly higher `break_even_c` than a pipe-only limb of identical length.

### 7.3 Frozen Bars (Inherited from `fn-373/BENCH-DESIGN.md` §6, With Active `gamma` Requirement)

All empirical numeric pass bars for Oregon white oak (ages 40, 120, 200, 300), Stage 2 (`Carried` vs `ExplicitFine`), and Stage 3 (Norway spruce age 40) stay identical to `fn-373/BENCH-DESIGN.md` §6, with one strengthening from Fable 5.2's Stage 1 audit:
- **Active `gamma` exercise:** The 1.3x $\gamma$ perturbation on age-300 oak must show a non-zero measurable response (confirming the closed carbon loop is genuinely binding during growth, not permanently sink-saturated under high exudation), while keeping 0 collapsed seeds and median H, DBH, and spread shifts `< 40%`.
- **Owner's eye on stills:** Bare + leafed comparison sheets on PR #163 camera frames at ages 40, 120, 200, and 300 (seeds `1001, 1007, 1012`) are presented directly to the owner before claiming visual pass.
