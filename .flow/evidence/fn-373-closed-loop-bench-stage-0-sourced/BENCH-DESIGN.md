# Closed-Loop Growth-Unit Bench: Design, Paper Arithmetic, and Kill Bars, 22 Nov 2026

Spec: `fn-373-closed-loop-bench-stage-0-sourced`. Author: host session (pane 2), following `fn-351/ALIGN-2026-11-22.md`, the owner's Choice 2 ruling (`fn-351/RULINGS.md`), and revised to close all findings from Codex R1 (`CODEX-REVIEW.md`), Codex R2 (`CODEX-REVIEW-2.md`), and Fable 5.2 (`FABLE-REVIEW.md`). Every physiological constant traces to `BENCH-SOURCES.md`. No bench code has been written yet.

## 1. Objective and Scope

Build a standalone Rust bench outside `telperion-space` (in its own worktree `.worktrees/bench` with its own `target/`) that tests whether a **closed-loop growth-unit model** with **bearer-carried fine foliage** solves both 0.2.0 blockers together.

1. **Speed.** Single-thread native build under 50 ms at age 40 for both Oregon white oak and Norway spruce using one code path and zero species branches.
2. **Old-tree form.** Natural 40, 120, 200, and 300-year oaks whose height, trunk DBH, crown spread plateau, limb slenderness, and crown renewal emerge from one physical carbon-and-load economy without relay-chain hacks or per-species tuning.

The bench omits continuity machinery (`presence`, `fade`, `LOOK = 40` `closed_form` tables) and pipeline boilerplate. Continuity walks are measured only if the bench passes (Step 2).

---

## 2. Continuous Species Trait Vector (One Space, Zero Species Branches)

Every species is one numeric `Traits` struct. No species enum, name, or species-specific constant appears anywhere in shared equations. Every value is tagged with its provenance from `BENCH-SOURCES.md`.

| Group | Field | Units | Oak (*Q. garryana*) | Spruce (*P. abies*) | Basis (`BENCH-SOURCES.md`) |
|---|---|---|--:|--:|---|
| Wood | `rho_dry` | kg/m^3 | 600.0 | 351.4 | `[full text]` Wood Handbook (*Q. alba*) / Rosner 2018 |
| Wood | `rho_green` | kg/m^3 | 1000.0 | 960.0 | `[full text]` / `[secondary]` |
| Wood | `moe_gpa` | GPa | 8.6 | 6.2 | `[full text]` (*Q. alba*) / `[secondary]` |
| Wood | `working_stress_mpa` | MPa | 12.7 | 9.0 | `[arithmetic]` green MOR / 4.5 (Sitka/red spruce proxy) |
| Wood | `carbon_fraction` ($f_C$) | kg C / kg | 0.472 | 0.492 | `[full text]` Martin et al. 2021 |
| Wood | `growth_resp` ($r_g$) | kg C / kg C | 0.25 | 0.25 | `[full text]` wood (`PMC13264429`); `[estimate]` leaf/root |
| Wood | `sapwood_resp` ($r_m$) | kg C / kg C / yr | 0.022 | 0.022 | `[full text]` *Q. robur* (`PMC13264429`) / Lavigne & Ryan |
| Storage | `nsc_cap_frac` | kg C / kg C sap | 0.08 | 0.08 | `[estimate]` temperate stem NSC cap |
| Pipe | `leaf_per_sapwood_lo` / `hi` | m^2 / cm^2 | 0.23 / 0.37 | 0.36 / 0.36 | `[full text]` Phillips 2003 / McDowell 2002 |
| Pipe | `r_ls_h_lo` / `r_ls_h_hi` | m | 10.0 / 25.0 | 10.0 / 25.0 | `[full text]` Phillips 2003 endpoints (dormant when lo==hi) |
| Pipe | `sapwood_rings_lo` / `hi` | yr | 16.0 / 26.0 | 30.0 / 30.0 | `[secondary]` Hollstein (*Q. robur*) / `[estimate]` spruce |
| Pipe | `n_sap_y_lo` / `n_sap_y_hi` | yr | 40.0 / 250.0 | 40.0 / 250.0 | `[secondary]` Hollstein endpoints (dormant when lo==hi) |
| Leaf | `lma_c` | kg C / m^2 | 0.0298 | 0.090 | `[full text]` Visakorpi 2020 / BIOME-BGC |
| Leaf | `leaf_wet_kg_m2` | kg wet / m^2 | 0.18 | 0.40 | `[estimate]` dry LMA + fresh water fraction |
| Leaf | `leaf_years` | yr | 1.0 | 6.0 | `[full text]` / `[abstract]` Muukkonen 2004 |
| Leaf | `p_max` | kg C / m^2 / yr | 0.90 | 0.45 | `[arithmetic/estimate]` oak (175 d x 12 h) / `[estimate]` spruce |
| Leaf | `light_half` ($L_{1/2}$) | dimless | 0.13 | 0.12 | `[full text]` Visakorpi 2020 / `[estimate]` spruce |
| Leaf | `extinction_k` | dimless | 0.50 | 0.50 | `[full text]` BIOME-BGC Table 1 |
| Roots | `fine_root_ratio` ($r_{\text{froot}}$) | C / leaf C | 1.0 | 1.0 | `[full text]` BIOME-BGC Table 1 row 14 |
| Roots | `coarse_root_ratio` ($r_{\text{croot}}$) | C / stem C | 0.30 | 0.30 | `[full text]` BIOME-BGC Table 1 row 17 |
| Hydraulics | `height_scale` ($H_0$) | m | 34.8 | 61.0 | `[record, calibrated height]` Gould 2011 / USDA FEIS |
| Geometry | `shoot_max_m` ($L_{\text{shoot,max}}$) | m/yr | 0.30 | 0.40 | `[full text]` oak / `[estimate, calibrated height]` spruce |
| Geometry | `apical_control` ($\lambda$) | (0, 1) | 0.50 | 0.75 | `[estimate]` per-order lateral ratio $\rho_{\text{lat}} = (1-\lambda)/\lambda$ |
| Geometry | `branch_readiness` | buds / flush | 2.5 | 4.0 | `[estimate]` lateral bud density per full annual flush |
| Geometry | `insertion_rad` | rad | 0.85 | 1.15 | `[estimate]` lateral fork angle from parent heading |
| Geometry | `lateral_angle_target` | rad | +0.45 | -0.05 | `[estimate]` plagiotropic elevation target (+26 deg vs -3 deg) |
| Geometry | `tropism` | rad/m | 0.25 | 0.45 | `[estimate]` trunk orthotropic lift & lateral angle-restoring rate |
| Geometry | `phototropism` | rad/m | 0.35 | 0.15 | `[estimate]` normalized light-gradient steering weight |
| Geometry | `wander_rad_per_m` | rad/m | 0.22 | 0.08 | `[estimate]` keyed per-unit heading wander |
| Geometry | `sympodial_abort` | [0, 1] | 0.12 | 0.0 | `[estimate]` annual terminal-bud abort probability |
| Geometry | `phyllotaxis_rad` | rad | 2.39996 | 1.25664 | `[full text/geometry]` golden angle vs 5-whorl |
| Renewal | `bud_stock_per_m` | buds/m | 60.0 | 10.0 | `[full text]` Meier 2012 (oak) / `[estimate]` spruce |
| Renewal | `bud_decay_rate` | yr^-1 | 0.025 | 0.08 | `[estimate]` from Meier 2012 persistence bounds |
| Fine organ | `fine_shoot_len_m` ($\ell_f$) | m | 0.08 | 0.048 | `[estimate]` oak / `[full text]` Bellan 2019 (spruce) |
| Fine organ | `fine_shoot_leaf_m2` ($a_f$) | m^2 / shoot | 0.0090 | 0.00134 | `[estimate]` oak (~5 x 18.1 cm^2) / `[full text]` Bellan 2019 |

### Complete Table of Non-Trait Model Constants

Every shared numerical constant in the bench equations is listed here. No hidden magic numbers appear in code.

| Constant | Value | Role | Perturbation status |
|---|--:|---|---|
| $\alpha_p$ | `0.50` | Hydraulic path-length weight relative to elevation | **Primary 1.3x perturbation** |
| $\gamma$ | `0.75` | Per-sink photosynthetic efficiency exponent ($e_k^\gamma$) | **Primary 1.3x perturbation** |
| $r_{\text{wake}}$ | `0.08 yr^-1` | Epicormic release rate per distal-loss x light x conductance | **Primary 1.3x perturbation** |
| $\ell_{\min}$ | `0.01 m` | Minimum committed structural flush length (drops micro-slivers) | Architectural floor (checked) |
| `lat_flush_ratio` | `0.50` | Initial lateral flush length as share of parent flush | Continuous secondary |
| `acrotony_start` | `0.75` | Distal zone `[0.75, 1.0]` along flush where laterals attach | Continuous secondary |
| `abort_min_h` | `1.5 m` | Minimum height before `sympodial_abort` can fire (above breast height) | Guard (checked) |
| `epicormic_up_blend` | `0.70` | Blend toward $+\hat{\mathbf{z}}$ for released epicormic shoots | Continuous secondary |
| `bare_shed_years` | `2` | Consecutive zero-leaf, zero-apex years before non-main-stem shedding | Discrete structural |
| `seed_init_shoots` | `5` | Initial seedling fine shoots at $y = 0$ | Boundary condition |
| `seed_init_nsc` | `0.05 kg C` | Initial seedling NSC reserve at $y = 0$ | Boundary condition |

### Derived SI Constants and Trait Interpolation

- $\rho_C = \rho_{\text{dry}} \cdot f_C$ (kg C / m^3; oak 283.20, spruce 172.89).
- $c_{\text{wood}} = \rho_C \cdot (1 + r_g)$ (kg C / m^3; oak 354.00, spruce 216.11).
- $c_{\text{leaf}} = \text{lma\_c} \cdot (1 + r_g)$ (kg C / m^2; oak 0.03725, spruce 0.11250).
- $\sigma_{\text{work,Pa}} = \text{working\_stress\_mpa} \times 10^6$ (Pa), $E_{\text{Pa}} = \text{moe\_gpa} \times 10^9$ (Pa), $g = 9.81\text{ m/s}^2$.
- Per-order lateral allocation weight ratio: $\rho_{\text{lat}} = (1 - \lambda) / \lambda$ (oak 1.0, spruce 1/3; clamped cleanly for $\lambda \in [0.05, 0.95]$).
- $H_{\text{tree}}$: max $\max(0, \text{tip}_z - \text{root}_z)$ across living attached segments at start of year $y$.
- $R_{LS}(H_{\text{tree}}) = R_{LS,\text{lo}} + (R_{LS,\text{hi}} - R_{LS,\text{lo}})\,\text{clamp}((H_{\text{tree}} - H_{\text{lo}}) / \max(H_{\text{hi}} - H_{\text{lo}}, 10^{-6}), 0, 1)$.
- $N_{\text{sap}}(y) = N_{\text{sap,lo}} + (N_{\text{sap,hi}} - N_{\text{sap,lo}})\,\text{clamp}((y - y_{\text{lo}}) / \max(y_{\text{hi}} - y_{\text{lo}}, 10^{-6}), 0, 1)$.

---

## 3. Flat Growth-Unit Data Layout, Keying, and Seed Initialization

One contiguous parent-first arena `Vec<Segment>` holds all structural growth units, paired with a compact sidecar `Vec<Cohort>` (no fixed longevity slot cap; zero artificial limits).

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
    cohort_start: u32,    // slice start into compact cohort store
    cohort_len: u16,      // active cohort count for this segment
    peak_distal_leaf: f32,// historical max summer living leaf area in subtree beyond segment
    dormant_buds: f32,    // remaining dormant epicormic bud stock on this segment
    bare_years: u8,       // consecutive years with zero subtree leaf & zero living apexes
    birth_year: u16,
    order: u8,            // branching order (0 = initial stem, increments ONLY at lateral forks)
    flags: u8,            // bit 0: terminal_alive, bit 1: attached_alive, bit 2: is_fine_explicit, bit 3: continuation
}

struct Cohort {
    birth_year: u16,      // invariant identity key; at most ONE cohort per (bearer, birth_year)
    shoot_count: u32,     // total integer shoots born in birth_year (slots 0..shoot_count)
    orig_leaf_area: f32,  // initial leaf area at birth (shoot_count * a_f)
    leaf_area: f32,       // current living leaf area = orig_leaf_area * surv(age)
    wood_vol: f32,        // fine-shoot wood volume (m^3) carried by this cohort
}
```

### Disjoint Same-Year Slot Namespace & Representation-Independent Keying

At most **one** `Cohort` exists per `(bearer, birth_year)`. In year $y$, Pass 2 replacement shoots occupy slots `0 .. n_rep`, and Pass 4 expansion shoots on the same bearer append into the same `birth_year = y` cohort at slots `n_rep .. (n_rep + n_exp)`. Every fine shoot in both `Carried` and `ExplicitFine` modes carries the pure invariant key:

$$\text{shoot\_key} = \text{hash}(\text{bearer.key},\; \text{birth\_year},\; \text{slot})$$

Slot indices never collide across Pass 2 and Pass 4, and never shift across cohort aging or arena compaction.

### Carried Fine-Shoot State (Wood, Load, Conductance)

Each fine shoot born in year $b$ has length $\ell_f$, leaf area $a_f$, basal pipe area $s_f = a_f / (R_{LS}(H_{\text{tree}}) \cdot 10^4)$, wood volume $v_f = s_f \ell_f$, dry wood carbon $v_f \rho_C$, and green mass $v_f \rho_{\text{green}} + a_f \cdot \text{leaf\_wet\_kg\_m2}$. Its maintenance respiration uses $v_f \rho_C r_m$, and its hydraulic path length is $(\text{path\_len}_i - 0.5\ell_i) + 0.5\ell_f$. Both `Carried` and `ExplicitFine` charge these exact same quantities.

### Seed Initialization ($y = 0$, Zero Annual Aging)

At $y = 0$, the arena starts with one root-collar segment (`parent = u32::MAX`, `base = [0, 0, 0]`, `tip = [0, 0, L_shoot_max]`, `heading = [0, 0, 1]`, `side = [1, 0, 0]`, `order = 0`, `birth_year = 0`, `terminal_alive = true`, `attached_alive = true`, `dormant_buds = bud_stock_per_m * L_shoot_max`, `peak_distal_leaf = 0.0`) carrying one cohort (`birth_year = 0`, `shoot_count = 5`, `orig_leaf_area = 5 * a_f`, `leaf_area = 5 * a_f`). Sections $(T_0, S_0)$ are sized once by `SolveSections` with a zero-aging snapshot (`T_prev = 0, S_kept = 0`), and $C_{\text{res}}(0) = 0.05\text{ kg C}$. Initial stocks $B_{\text{total}}(0)$ are computed directly from this state.

---

## 4. Closed-Loop Yearly Cycle (Exact Event Ordering and Conservation)

All geometry in Passes 1 to 4 stays in **unsagged growth space** (Pass 5 sags once for rendering; Stage 1 measures pre-sag vs post-sag moments and stresses on all 12 oak seeds at 300). All carbon accounting runs in `f64`.

### Pure Sub-Routine: `SolveSections(snapshot, trial_cohorts, trial_new_segs, R_LS, traits)`

`SolveSections` is a **pure function** of the annual frozen retirement snapshot `(T_prev[i], S_kept[i])` computed **once** per year in Pass 2. It never mutates the snapshot and never applies annual sapwood retirement a second time.

In one $O(N)$ reverse topological pass (`rev()`):
1. Sum subtree living leaf area $A_{\text{above}, i} = A_{f, i} + \sum_c A_{\text{above}, c}$.
2. Pipe-model target section (on frozen `T_prev[i], S_kept[i]`, with `T_prev = 0, S_kept = 0` for tentative new segments):
   $$S_{\text{need}, i} = \frac{A_{\text{above}, i}}{R_{LS} \cdot 10^4}, \qquad \Delta T_{\text{pipe}, i} = \max(0,\; S_{\text{need}, i} - S_{\text{kept}, i}), \qquad T_{\text{pipe}, i} = T_{\text{prev}, i} + \Delta T_{\text{pipe}, i}$$
3. Vector horizontal first-moment transport about $\mathbf{b}_i$ (`f64`, Z up, $\Delta\mathbf{h}(\mathbf{p},\mathbf{q}) = (p_x - q_x, p_y - q_y)$, $\mathbf{m}_i = (\mathbf{b}_i + \mathbf{t}_i)/2$):
   $$W_{\text{dist}, i} = \sum_c W_c, \qquad \mathbf{Q}_{\text{dist}, i} = \sum_c \bigl(\mathbf{Q}_c + W_c \cdot \Delta\mathbf{h}(\mathbf{b}_c, \mathbf{b}_i)\bigr)$$
   $$W_{\text{org}, i} = A_{f, i} \cdot \text{leaf\_wet\_kg\_m2} + V_{\text{fine}, i} \cdot \rho_{\text{green}}, \qquad \mathbf{Q}_{\text{org}, i} = W_{\text{org}, i} \cdot \Delta\mathbf{h}(\mathbf{m}_i, \mathbf{b}_i)$$
   $$W_{\text{own}}(T) = \rho_{\text{green}} T \ell_i, \qquad \mathbf{Q}_{\text{own}}(T) = W_{\text{own}}(T) \cdot \Delta\mathbf{h}(\mathbf{m}_i, \mathbf{b}_i)$$
   $$M_i(T) = g \cdot \bigl\|\mathbf{Q}_{\text{dist}, i} + \mathbf{Q}_{\text{org}, i} + \mathbf{Q}_{\text{own}}(T)\bigr\|_2, \qquad T_{\text{mech}}(M) = \pi \left(\frac{4 M}{\pi \, \sigma_{\text{work,Pa}}}\right)^{2/3}$$
4. **Safeguarded bracketed mechanical solve (handles opposing distal and own moments):**
   Define $F(T) = T - \max(T_{\text{pipe}, i}, T_{\text{mech}}(M_i(T)))$ for $T \ge T_{\text{pipe}, i}$.
   - If $F(T_{\text{pipe}, i}) \ge 0$: return $T'_i = T_{\text{pipe}, i}$ immediately (zero iterations; holds for most segments).
   - Otherwise $F(T_{\text{pipe}, i}) < 0$. Set $T_{\text{lo}} = T_{\text{pipe}, i}$ and double $T_{\text{hi}} = \max(2 T_{\text{lo}}, T_{\text{mech}}(M_i(T_{\text{lo}})))$ until $F(T_{\text{hi}}) \ge 0$ (guaranteed finite because $T_{\text{mech}} = O(T^{2/3}) \ll T$).
   - Run safeguarded bisection on $[T_{\text{lo}}, T_{\text{hi}}]$ (max 28 steps) until $(T_{\text{hi}} - T_{\text{lo}}) / T_{\text{hi}} < 10^{-4}$; choose $T'_i = T_{\text{hi}}$ (strictly safe side). Assert final stress $\sigma(T'_i) \le 1.001\,\sigma_{\text{work,Pa}}$.
5. All newly laid outer cambial wood $\Delta T_i = T'_i - T_{\text{prev}, i} \ge 0$ (pipe + load rings) enters active living sapwood:
   $$S'_i = S_{\text{kept}, i} + \Delta T_i, \qquad T'_i = T_{\text{prev}, i} + \Delta T_i$$
   (Exact heartwood identity: $H'_i = T'_i - S'_i = T_{\text{prev}, i} - S_{\text{kept}, i} \ge 0$.)
6. Propagate final $(W_i, \mathbf{Q}_i)$ at $T'_i$ to `parent`. Return total structural wood carbon built above snapshot $\Delta B_{\text{wood}} = \sum (T'_i - T_{\text{prev}, i})\ell_i \rho_C$ (plus new segments $T'_j \ell_j \rho_C$) and cost $C_{\text{wood}} = \Delta B_{\text{wood}}(1 + r_{\text{croot}})(1 + r_g)$.

### Shared Sub-Routine: `FinalizeReserveAndExude(C_left, S_final, V_fine_final, traits)`

Called on **every** solvent exit (both deficit and surplus branches):
$$C_{\text{res,max}} = \text{nsc\_cap\_frac} \cdot \sum_i (S_{\text{final}, i}\ell_i + V_{\text{fine}, i}) \cdot \rho_C$$
$$C_{\text{res}}(y) = \min(C_{\text{res,max}},\; C_{\text{left}}), \qquad C_{\text{exude}}(y) = \max(0,\; C_{\text{left}} - C_{\text{res,max}})$$

---

### Annual Step Sequence for Year $y = 1 \dots \text{age}$

#### Pass 1: 3D Light Lattice (0.5 m Voxels, 9 Sky Directions)
- Identical lattice physics to `telperion-space/src/light.rs` and `light/field.rs`: 0.5 m spacing, trilinear deposit into 8 corners with density `area / 0.125`, 9-direction overcast sky sweep with extinction $k$.
- **Stage 2 representation boundary:**
  - `Carried` mode deposits each bearer's $A_{f, i}$ at midpoint $\mathbf{m}_i$, reads $L_{\text{mid}, i}$ at $\mathbf{m}_i$, and evaluates photosynthesis and branch break-even per bearer.
  - `ExplicitFine` mode deposits each explicit fine shoot's area at its own tip $\mathbf{t}_j$, reads $L_j$ at its own tip $\mathbf{t}_j$, earns photosynthesis $P_j$ at its own tip, and evaluates the full path-cost break-even test at its own tip.
- For every living terminal apex, sample tip light $L_{\text{tip}, i}$ and finite-difference horizontal/3D light gradient $\nabla L_i$ at $\mathbf{t}_i \pm 0.5\text{ m}$.

#### Pass 2: Summer Assimilation, Peak Update, Unconditional Decay, Solvency, Litterfall, and Baseline Sizing
- **Hydraulic conductance (Model Choice #1, $\alpha_p = 0.50$):**
  For any sample point $(z, L_{\text{path}})$ with $z_+ = \max(0, z - \text{root}_z)$:
  $$g(z, L_{\text{path}}) = \frac{1}{1 + \left(\frac{z_+ + \alpha_p L_{\text{path}}}{H_0}\right)^2}$$
  ($C^\infty$ for $z > \text{root}_z$, continuous everywhere). Each consumer samples light and hydraulics at the same point.
- **Branch-level full path-cost break-even law (closes the loop at every branch):**
  Annual gross carbon per m^2 leaf at $(L, z, L_{\text{path}})$:
  $$p(L, z, L_{\text{path}}) = P_{\max} \cdot \frac{L}{L + L_{1/2}} \cdot g(z, L_{\text{path}})$$
  Annualized full marginal cost per m^2 leaf along path $L_{\text{path}}$ (with $v_f / a_f = \ell_f / (R_{LS} \cdot 10^4)$):
  $$c_{\text{be}}(L_{\text{path}}) = \frac{c_{\text{leaf}}(1 + r_{\text{froot}}) + (v_f / a_f)\,c_{\text{wood}}(1 + r_{\text{croot}})}{\text{leaf\_years}} + \frac{v_f}{a_f}\,\rho_C\,r_m + \frac{L_{\text{path}}}{R_{LS} \cdot 10^4}\left(\frac{c_{\text{wood}}(1 + r_{\text{croot}})}{N_{\text{sap}}(y)} + \rho_C\,r_m\right)$$
  A shoot, bearer, or terminal apex is profitable iff $p > c_{\text{be}}$ (no arbitrary `0.02` light floor).
- **Summer peak update (BEFORE litterfall):** Compute subtree summer living leaf area $A_{\text{above,summer}, i}$ and update `peak_distal_leaf[i] = max(peak_distal_leaf[i], A_above_summer[i])`.
- **Gross income & live sapwood maintenance:**
  $$C_{\text{gross}} = \sum_i A_{f, i}\,p_i, \qquad R_{\text{maint,due}} = \sum_i (S_i \ell_i + V_{\text{fine}, i})\,\rho_C\,r_m, \qquad C_{\text{in}} = C_{\text{gross}} + C_{\text{res}}(y - 1)$$
- **Insolvency ($C_{\text{in}} < R_{\text{maint,due}}$):** Pay $R_{\text{maint,paid}} = C_{\text{in}}$, set $C_{\text{res}}(y) = 0$, export all living foliage and fine roots to litter, set `tree.alive = false`, halt.
- **Solvent ($C_{\text{in}} \ge R_{\text{maint,due}}$):** Pay $R_{\text{maint,paid}} = R_{\text{maint,due}}$, leaving $C_{\text{pool}} = C_{\text{in}} - R_{\text{maint,paid}} \ge 0$.
- **Unconditional annual updates (run in both surplus and deficit years):**
  1. Freeze annual retirement snapshot ONCE: `T_prev[i] = seg.section`, `S_kept[i] = seg.sapwood * (1.0 - 1.0 / N_sap(y))`.
  2. Decay dormant buds: `seg.dormant_buds *= (1.0 - bud_decay_rate)`.
  3. Retire shaded terminal apexes: if `terminal_alive` and $p(\mathbf{t}_i) \le c_{\text{be}}(\text{path\_len}_i)$, set `terminal_alive = false`.
  4. **Cohort aging & litterfall (continuous in `leaf_years`):** For each cohort born in year $b$ (age $a = y - b \ge 1$), surviving fraction $s(a) = \text{clamp}(\text{leaf\_years} - a, 0, 1)$. New `leaf_area = orig_leaf_area * s(a)`; shed leaf area $\Delta A_{\text{shed}} = \text{old\_leaf\_area} - \text{new\_leaf\_area}$ exports to $L_{\text{leaf}} + L_{\text{froot}}$. When $s(a) == 0$, also export `wood_vol` to $L_{\text{fine}} + L_{\text{croot}}$ and drop the cohort.
  5. **Dead non-main-stem shedding:** Identify geometric main stem (root to highest living tip). Any non-main-stem subtree with zero **summer** living leaf area (`A_above_summer == 0`, computed before litterfall so deciduous trees never shed leafy branches) and zero living terminal apexes increments `bare_years`; at `bare_years >= 2`, detach and export wood + fine wood + coarse roots to litter (zero carbon income). Compact when detached share `> 25%`, preserving parent-first order.
- **Baseline replacement & realizable integer deficit algorithm:**
  On profitable bearers ($p_i > c_{\text{be}, i}$), integer replacement shoot demand is $n_{\text{rep}, i} = \text{round}(\Delta A_{\text{shed}, i} / a_f)$ (in `ExplicitFine`, each explicit shoot that passed $p_j > c_{\text{be}, j}$ and retired requests 1 replacement shoot). Replacement unit cost is $c_{\text{shoot}} = a_f c_{\text{leaf}}(1 + r_{\text{froot}}) + v_f c_{\text{wood}}(1 + r_{\text{croot}})$.
  1. Evaluate `SolveSections(snapshot, surviving + full_replacement)` -> $C_{\text{base,full}} = C_{\text{fol,rep}} + C_{\text{wood,base}}$.
  2. **Surplus ($C_{\text{pool}} \ge C_{\text{base,full}}$):** Record replacement cohorts into `birth_year = y` slots `0 .. n_rep`, and compute `C_avail = C_pool - C_base_full`. If `C_avail == 0`, commit the Pass 2 baseline sections directly, call `FinalizeReserveAndExude(0.0, ...)`, and end year; otherwise keep `C_avail > 0` and proceed to Pass 3 (do NOT commit sections yet; Pass 4b evaluates against the same frozen `snapshot`!).
  3. **Deficit ($C_{\text{pool}} < C_{\text{base,full}}$):**
     - Evaluate `SolveSections(snapshot, surviving_only)` -> $C_{\text{wood,min}}$.
     - If $C_{\text{pool}} < C_{\text{wood,min}}$: commit zero replacement, scale every $\Delta T_i = T'_{\text{min}, i} - T_{\text{prev}, i}$ uniformly by $\beta = C_{\text{pool}} / C_{\text{wood,min}} \in [0, 1)$, commit $(T_{\text{prev}, i} + \beta\Delta T_i, S_{\text{kept}, i} + \beta\Delta T_i)$, call `FinalizeReserveAndExude(0.0, ...)` (logs mechanical overload in diagnostics), end year.
     - Otherwise: sort bearers with $n_{\text{rep}, i} > 0$ deterministically by `(p_i - c_be_i DESC, seg.key ASC)`. Let $N_{\text{tot}} = \sum n_{\text{rep}, i}$. Bisect integer $K \in \{0, \dots, N_{\text{tot}}\}$ (top $K$ integer shoots across the sorted list; at most one partial integer bearer at the boundary) so `SolveSections(snapshot, surviving + top_K_shoots)` + $K \cdot c_{\text{shoot}} \le C_{\text{pool}}$. Commit that exact integer cohort set and sections, call `FinalizeReserveAndExude(C_pool - spent, ...)`, end year.

#### Pass 3: Non-Compounding Bottom-Up Sink Weights (Zero Depth Compounding)
Runs only when $C_{\text{avail}} > 0$ (no mutations to `segments` or `dormant_buds`).
- For each profitable sink $k$ on living segment $i$ (where $p_k > c_{\text{be}, k}$), define positive net efficiency margin $e_k = (p_k - c_{\text{be}, k}) / P_{\max} \in (0, 1]$ and per-order apical factor $\rho_{\text{lat}}^{o_i}$ (depends ONLY on branching `order`, NEVER on growth-unit count or chain length!).
- Individual sink weight (Model Choice #2, $\gamma = 0.75$ applied **once** per sink, never recursively):
  $$w_k = e_k^\gamma \cdot c_{k,\text{est}} \cdot \rho_{\text{lat}}^{o_i}$$
  for three candidate sink types:
  1. **Living terminal apex:** `terminal_alive` and $p(\mathbf{t}_i) > c_{\text{be}}(\text{path\_len}_i)$, with $c_{\text{apex,est}}$ pricing its `L_shoot_max` flush + initial fine shoots + expected lateral shoots + path pipe estimate.
  2. **Bearer fine-foliage expansion room:** profitable bearer with `n_curr < N_cap` (`N_cap = max(1, ceil(l_i / l_f))`).
  3. **Epicormic wake candidate (Model Choice #3, $r_{\text{wake}} = 0.08\text{ yr}^{-1}$):** on any living segment with `dormant_buds >= 1.0` and $p_{\text{mid}, i} > c_{\text{be}}(\text{path\_len,mid})$, compute distal crown loss from **summer** leaf area $\Delta_{\text{loss}, i} = \text{clamp}(1 - A_{\text{above,summer}, i} / \max(A_{\text{peak\_distal}, i}, 10^{-3}), 0, 1)$ and wake probability:
     $$p_{\text{wake}, i} = r_{\text{wake}} \cdot \Delta_{\text{loss}, i} \cdot \frac{L_{\text{mid}, i}}{L_{\text{mid}, i} + L_{1/2}} \cdot g_{\text{bud}, i}$$
     Keyed draw $u(\text{key}_i, y, \text{WAKE}) < p_{\text{wake}, i}$ marks a tentative wake candidate (does NOT decrement `dormant_buds` until commit!).
- Sum $W_{\text{total}} = \sum_k w_k$ once. If $W_{\text{total}} == 0$, commit Pass 2 baseline sections, call `FinalizeReserveAndExude(C_avail, ...)`, end year.
- Each sink receives initial reference funding share $f_k = (C_{\text{avail}} \cdot w_k / W_{\text{total}}) / \max(c_{k,\text{est}}, 10^{-9})$.

#### Pass 4: Pure Tentative Proposal, Two-Sided Scale $s \ge 0$ Solve, and Single Commit
1. **Pure proposal generator `BuildProposal(s)` for any scalar $s \ge 0$ (zero side effects on `segments`):**
   - At $s = 0$: returns empty tentative additions (strictly $C_{\text{growth}}(0) = 0$).
   - **Apex / epicormic extensions:** Scaled flush length $\ell_k(s) = \min(L_{\text{shoot,max}},\; s \cdot f_k \cdot L_{\text{shoot,max}})$. If $\ell_k(s) < \ell_{\min} = 0.01\text{ m}$, omit this segment **and all its tentative lateral children** (strict descendant closure; under-funding NEVER kills the parent apex!).
   - **3D orientation law (dimensionally exact radians):**
     Let $\mathbf{g}_{\perp, i} = \nabla_{\perp} L_i / \max(\|\nabla_{\perp} L_i\|_2, 10^{-3})$ be the normalized perpendicular light gradient (zero when gradient norm $< 10^{-3}$). Let $\mathbf{u}_{\text{trop}, i}$ be the unit steering vector toward $+\hat{\mathbf{z}}$ on `order == 0`, or toward elevation angle `lateral_angle_target` in the vertical plane of $\mathbf{h}_i$ on `order >= 1`, weighted by $\tau_i = \text{tropism}$ on `order == 0` and $\tau_i = \text{tropism} \cdot (1 - \lambda)$ on `order >= 1`. Then:
     $$\mathbf{h}' = \text{unit}\!\left(\mathbf{h}_i + \ell_k(s)\bigl[\tau_i\,\mathbf{u}_{\text{trop}, i} + \text{phototropism}\,\mathbf{g}_{\perp, i} + \text{wander\_rad\_per\_m}\,\boldsymbol{\eta}(\text{key}_i, y)\bigr]\right)$$
     Parallel-transport `side` from $\mathbf{h}_i$ to $\mathbf{h}'$.
   - **Lateral buds on committed flushes:** Expected count $m_{\text{exp}} = \text{branch\_readiness} \cdot (\ell_k(s) / L_{\text{shoot,max}})$, keyed draw $m = \lfloor m_{\text{exp}} \rfloor + \mathbb{1}[u < m_{\text{exp}} - \lfloor m_{\text{exp}} \rfloor]$ (fixed pre-drawn $u$, monotone in $s$). Attached at $t_j = 0.75 + 0.25(j + 1)/(m + 1)$ along the tentative flush, azimuth $\phi_j = \phi_0 + j \cdot \text{phyllotaxis\_rad}$, tilted by `insertion_rad`, `order = o_i + 1`, length `0.5 * l_k(s)` (omitted if `< 0.01 m`). Each kept tentative structural segment of length $\ell$ carries initial cohort $n_{\text{init}} = \max(1, \text{round}(\ell / \ell_f))$ fine shoots (`birth_year = y`, slots `0..n_init`).
   - **Epicormic renewal shoots:** Placed on segment upper side, `order = 1`, heading blended `0.70` toward $+\hat{\mathbf{z}}$.
   - **Monotone bearer foliage expansion:** $x_i(s) = \min(\text{room}_i,\; s \cdot f_{\text{bearer}, i} \cdot \text{room}_i)$, integer count $n_{\text{exp}, i}(s) = \lfloor x_i(s) \rfloor + \mathbb{1}[u_i < x_i(s) - \lfloor x_i(s) \rfloor]$ (fixed pre-drawn $u_i$, monotone in $s$). Placed in slots `n_rep .. (n_rep + n_exp)` of `birth_year = y`.
2. **Exact single-charge incremental cost `Cost(s)` against frozen `snapshot`:**
   Run `SolveSections(snapshot, Pass2_cohorts + proposal(s))` -> total wood cost $C_{\text{wood}}(s)$. Exact growth cost above Pass 2 baseline is:
   $$C_{\text{growth}}(s) = \bigl(C_{\text{wood}}(s) - C_{\text{wood,base}}\bigr) + C_{\text{fol+fine,new}}(s)$$
3. **Fast two-sided solve for $s \ge 0$ (exudes ONLY when all sinks saturate):**
   - Evaluate `Cost(1.0)`.
   - If `Cost(1.0) <= C_avail`: compute saturation scale $s_{\text{sat}} = \max_k(1 / \max(f_k, 10^{-9}))$. Evaluate `Cost(s_sat)`. If `Cost(s_sat) <= C_avail`, choose $s_{\text{best}} = s_{\text{sat}}$ (every sink saturated!). Otherwise bracket $[s_{\text{lo}}, s_{\text{hi}}] = [1.0, s_{\text{sat}}]$ with linear-rescale initial probe $s_1 = \min(s_{\text{sat}}, C_{\text{avail}} / \max(\text{Cost}(1.0), 10^{-9}))$.
   - If `Cost(1.0) > C_avail`: bracket $[0.0, 1.0]$ with linear-rescale initial probe $s_1 = C_{\text{avail}} / \text{Cost}(1.0)$.
   - Refine bracket with at most 6 safeguarded secant/bisection probes, retaining the highest strictly affordable $(s_{\text{best}}, \text{state}_{\text{best}})$ with $\text{Cost}(s_{\text{best}}) \le C_{\text{avail}}$ (typically 2 to 4 `SolveSections` evaluations per year; count logged in Stage 1!).
   - **Commit-only state mutation:**
     - Write final $(T'_i, S'_i)$ from `state_best`.
     - Append committed tentative segments (initializing each new structural segment's `dormant_buds = bud_stock_per_m * length` and `peak_distal_leaf = 0.0`); for every committed continuation, set `parent.terminal_alive = false`; for every committed continuation at height $> 1.5\text{ m}$, apply keyed `sympodial_abort` test to child's `terminal_alive`; for every committed epicormic shoot, decrement `parent.dormant_buds = max(0, parent.dormant_buds - 1.0)`.
     - Merge committed bearer expansion shoots into each bearer's single `birth_year = y` cohort (`slots n_rep .. n_rep + n_exp`).
     - Call `FinalizeReserveAndExude(C_avail - Cost(s_best), S_final, V_fine_final, traits)`.

#### Exact Conservation Identities (Recomputed from Arena Stocks Every Year)

- **Flow balance:** $C_{\text{gross}} + C_{\text{res}}(y-1) = R_{\text{maint,paid}} + R_{\text{growth}} + \Delta B_{\text{built}} + C_{\text{res}}(y) + C_{\text{exude}}$.
- **Stock balance (recomputed independently from `segments` + `cohorts`, not a running counter):**
  $B_{\text{total}}(y) = B_{\text{total}}(y-1) + \Delta B_{\text{built}} - L_{\text{litter}}(y)$.
- Relative errors $\varepsilon_{\text{flow}}$ and $\varepsilon_{\text{stock}}$ (denominators $\max(C_{\text{in}}, 10^{-9})$ and $\max(B_{\text{total}}(y-1) + \Delta B_{\text{built}}, 10^{-9})$) must stay `< 1e-6` in unit tests and `< 1e-5` on every year of all 12 seeds.

#### Pass 5: Integrated Euler-Bernoulli Sag (`sag/turn.rs` Settle) and Verified `TreeMesh` Stills Adapter
- **Integrated cantilever sag (unsagged growth space -> sagged render space; growth never reads sag back):**
  1. Bottom-up gather of green wood + foliage mass $(W_i, \mathbf{Q}^{\text{3D}}_i)$ (full 3D first-moment vectors in metres-kg) on the unsagged tree.
  2. Top-down pass with cumulative rotation $\mathbf{R}_{\text{parent}}$: rotate distal tip load $(W_{\text{dist}}, \mathbf{Q}^{\text{3D}}_{\text{dist,tip}})$ and segment vector $\mathbf{d}_i = \mathbf{R}_{\text{parent}}(\mathbf{t}_i - \mathbf{b}_i)$. Effective 3D integrated cantilever lever:
     $$\mathbf{Q}^{\text{3D}}_{\text{eff}, i} = \mathbf{Q}^{\text{3D}}_{\text{dist,tip}} + \frac{1}{2} W_{\text{dist}}\,\mathbf{d}_i + \frac{1}{6}(W_{\text{own}} + W_{\text{org}})\,\mathbf{d}_i$$
     (Matches exact closed-form cantilever tip slope $F L^2 / (2 E I)$ for tip load, $w L^3 / (6 E I)$ for uniform self-weight, and $M_0 L / (E I)$ for pure tip moment; verified by Stage 1 unit tests.)
  3. Reimplement the analytic hanging-settle map of `crates/telperion-space/src/sag/turn.rs` directly in the standalone bench (`settle` is crate-private in `telperion-space`): measure `fall` in $[0, \pi]$ from straight down ($-\hat{\mathbf{z}}$) using `atan2(hypot(qx, qy), -qz)` and update `fall' = 2 atan2(sin(fall/2) e^{-k}, cos(fall/2))` with $I_i = T_i^2/(4\pi)$ and $k = g \|\mathbf{Q}^{\text{3D}}_{\text{eff}, i}\|_2 \ell_i / (E_{\text{Pa}} I_i)$ (capped at unbent horizontal moment).
  4. Stage 1 advisory measurement: recompute moments and working stress on post-sag geometry across all 12 oak seeds at 300 and report p50/p90/max pre-vs-post-sag difference, plus main-stem path/height tortuosity ratio.
- **Code-verified stills adapter (`telperion_core::mesh::TreeMesh` -> `telperion_render::Renderer::submit_at`):**
  Verified directly against `crates/telperion-core/src/lib.rs`, `mesh.rs`, `pipeline/surface/curve.rs`, `pipeline/foliage.rs`, and `crates/telperion-render/src/lib.rs`: `telperion_core::mesh::{TreeMesh, Foliage}`, `telperion_core::surface::{Curve, CurvePoint, CurveRun, CurveCluster, Bounds}`, `telperion_core::foliage::Instances::{new, push}`, and `telperion_render::Renderer::{submit_at, set_family}` are all `pub`. Because internal curve builders and `build_element` are crate-private, the bench adapter builds `Curve` runs, cluster bounds, and cluster errors directly from sagged segments (swapping Z-up to Y-up), expands `(seg.key, cohort.birth_year, slot)` into `foliage::Instances`, borrows the preset's GPU `foliage::Element` once from `mesh::drawn(&minimal_age_family)`, and renders bare + leafed PNGs on PR #163's exact camera frames without modifying `telperion-space`, `telperion-core`, or `telperion-render`.

---

## 5. 0D Order-of-Magnitude Feasibility Check (`raw/paper_check.py`)

**Scope limit:** `raw/paper_check.py` is a **0D shell feasibility sketch**, not a 3D simulation. It checks order-of-magnitude height, DBH, spread, branch break-even light, non-compounding sink-weight allocation, and exact carbon conservation (`max eps_flow < 1e-15`, `max eps_stock < 1e-15`, including forced insolvency). It uses four 0D geometric proxies absent from the 3D bench: `L_path = H + 0.7 * R_cr`, `form_len = 0.65 * L_path`, fixed `crown_lai`, and `spread_ratio`.

### 5.1 Oregon White Oak (`L_shoot_max = 0.30`, $\alpha_p = 0.50$, $P_{\max} = 0.90$, $c_{\text{wood}} = 354.0$)

| Age | H (m) | Spread (m) | DBH (cm) | Leaf (m^2) | $g_{\text{hyd}}$ | Gross C | ResIn | Maint C | Lf+Rt C | Wood C | ResOut | Exud C |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 40 | 11.4 | 9.0 | 50.7 | 254.9 | 0.78 | 132.6 | 21.3 | 5.9 | 19.0 | 59.8 | 22.5 | 46.8 |
| 80 | 19.3 | 15.3 | 96.1 | 735.6 | 0.55 | 276.6 | 82.5 | 22.7 | 54.8 | 160.8 | 84.3 | 36.6 |
| 120 | 24.9 | 19.8 | 134.9 | 1,231.6 | 0.42 | 358.0 | 0.0 | 42.6 | 91.8 | 223.6 | 0.0 | 0.0 |
| 200 | 27.9 | 22.2 | 193.1 | 1,550.5 | 0.37 | 393.2 | 0.0 | 60.4 | 115.5 | 217.3 | 0.0 | 0.0 |
| 300 | 29.2 | 23.3 | 244.9 | 1,699.2 | 0.35 | 406.5 | 0.0 | 69.4 | 126.6 | 210.5 | 0.0 | 0.0 |

Conservation: `max eps_flow = 2.08e-16`, `max eps_stock = 5.62e-16`. Forced insolvency check (`Pmax = 0.001`): `< 1e-12`, `alive = False`.

### 5.2 Norway Spruce (`L_shoot_max = 0.40`, $\alpha_p = 0.50$, $P_{\max} = 0.45$, $c_{\text{wood}} = 216.1$)

| Age | H (m) | Spread (m) | DBH (cm) | Leaf (m^2) | $g_{\text{hyd}}$ | Gross C | ResIn | Maint C | Lf+Rt C | Wood C | ResOut | Exud C |
|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| 20 | 8.0 | 3.6 | 15.6 | 56.6 | 0.96 | 16.5 | 1.1 | 0.3 | 3.1 | 4.7 | 1.3 | 8.2 |
| 40 | 15.4 | 6.8 | 32.3 | 202.3 | 0.87 | 55.9 | 8.4 | 2.3 | 9.3 | 19.5 | 9.0 | 24.2 |
| 80 | 27.6 | 12.2 | 67.2 | 643.8 | 0.67 | 140.2 | 49.7 | 13.7 | 26.5 | 73.4 | 51.2 | 25.3 |

Conservation: `max eps_flow = 2.33e-16`, `max eps_stock = 4.35e-16`.

### 5.3 Branch Break-Even Light & Non-Compounding Allocation Checks (`raw/paper_check.py`)

- **Oak branch full path-cost break-even irradiance:**
  - Low interior twig (40 yr, $z = 3\text{ m}, L_{\text{path}} = 4\text{ m}$): **2.7%** (deep shade self-prunes).
  - Mid crown bough (120 yr, $z = 15\text{ m}, L_{\text{path}} = 18\text{ m}$): **10.8%** (interior opens).
  - High outer tip (300 yr, $z = 25\text{ m}, L_{\text{path}} = 30\text{ m}$): **33.2%**.
  - Overextended limb (300 yr, $z = 25\text{ m}, L_{\text{path}} = 42\text{ m}$): **> 100%** (unprofitable even in full sun -> hard physical limb-length ceiling without any lifespan hack).
  - Full-sun age-300 break-even height ceiling vs main-stem path/height tortuosity: **31.0 m** (`1.00`), **28.6 m** (`1.15`), **26.6 m** (`1.30`).
- **Non-compounding bottom-up sink-weight allocation (explicit tree-graph check):**
  - 300-node vs 600-node subdivided trunk graph: exact invariance (`2x-subdiv diff = 0.0e+00`).
  - 300-lateral oak leader share across 1.3x $\gamma$ (`0.577 / 0.750 / 0.975`): **0.3555% / 0.3628% / 0.3725%** (4.69% total swing).
  - Spruce whorl ($\lambda = 0.75$, $\rho_{\text{lat}} = 1/3$, 4 equal laterals): leader **42.9%**, each lateral **14.3%** (exact **3.00x** apical advantage).
  - 2-sibling 100 yr stability across 1.3x $\gamma$: `A2/A1 = 0.9030 / 0.9039 / 0.9051`.
- **Oak 1.3x $\alpha_p$ perturbation (`0.385 / 0.500 / 0.650`):** Age 300 H **31.0 / 29.2 / 27.1 m** (+/- 6.8%), Spread **24.7 / 23.3 / 21.6 m** (+/- 6.9%), DBH **257.2 / 244.9 / 230.8 cm** (+/- 5.4%).

---

## 6. Frozen Pass, Iterate, and Kill Bars (Stages 1 to 3)

Derived directly from `BENCH-SOURCES.md` Section 5 (not from the 0D sketch) with +/- 25% tolerance on empirical open-grown ranges, written before any bench code exists.

### Disposition Protocol (Zero Undefined Middle Zone)

- **PASS.** Every pass bar holds -> close stage spec and mint next stage's no-plan spec.
- **ITERATE (max 1 iteration per stage).** One or more pass bars miss while **zero** kill lines are breached -> diagnose root cause, apply at most **one** targeted fix (zero per-species branches, zero undocumented constant tuning), re-run full 12-seed suite. Any remaining pass miss converts to **KILL**.
- **KILL.** Any kill line breaches on first run, or any pass bar still misses after 1 iteration -> stop closed-loop bench route cleanly and trigger the **Choice 1 fallback** (rescope 0.2.0 website speed and land flat-shoot Stage A + R3 on PR #163).

### Fixed Measurement Contract (Immune to `sympodial_abort`)

- **Seeds:** Fixed 12 seeds `1001..=1012`.
- **Timing scope:** Native `--release` single-thread wall time for `grow(traits, seed, age)` excluding startup and GPU rendering (1 warm-up run, median of 12 seeds). Log light-lattice time, arena-pass time, `SolveSections` call count, and sag+adapter time separately.
- **Geometric main stem & limbs:**
  - `main_stem`: path from root collar (`seg 0`) to highest living tip (ties broken by largest basal section). Never depends on `order == 0`.
  - `dbh_cm`: `200 * sqrt(sum(T) / pi)` across all living segments crossing $z = 1.3\text{ m}$.
  - `height`: max `tip.z - root.z` over living attached segments.
  - `spread`: `max(max_x - min_x, max_y - min_y)` over living foliage-bearing tips.
  - `primary_limbs`: maximal living subtrees attaching directly to a `main_stem` segment. Each limb's **run** follows the thickest living child from limb base to tip.
  - `slenderness`: on all `primary_limbs` with basal diameter `>= 10 cm` at age 300, `run_path_len / basal_diam`; per-seed median, then 12-seed median. Empty-set rule: a seed with `< 3` qualifying limbs fails.
  - `collapse` (perturbation check at age 300): any seed with `alive == false`, total leaf area `< 50 m^2`, or any single `primary_limb` carrying `> 75%` of total non-main-stem crown leaf area.
  - `null_noise` (Stage 2): for each metric (height, DBH, spread, leaf area), the 12-seed median absolute percentage difference between two `Carried` runs on seeds `1001..=1012` differing only in fine-shoot slot salt (`0` vs `1`).
- **Calibrated vs uncalibrated metrics:** Oak `height_scale` (34.8 m) and spruce `shoot_max_m` (0.40 m/yr) are calibrated height inputs; DBH, crown spread plateau, leaf area, big-limb slenderness, conservation, speed, and stills form are uncalibrated validation tests.

### Frozen Stage Table

| Stage | Metric | Pass Bar | Kill Line (Immediate) |
|---|---|---|---|
| **Stage 1 (Oak)** | Native single-thread `grow` time at age 40 (12-seed median) | **< 50 ms** | **> 150 ms** |
| **Stage 1 (Oak)** | Native single-thread `grow` time at age 300 (12-seed median) | **< 5 s** and peak RSS **< 1 GiB** | **> 30 s** or RSS **> 4 GiB** |
| **Stage 1 (Oak)** | Carbon conservation $\varepsilon_{\text{flow}}$ and arena-recomputed $\varepsilon_{\text{stock}}$ | **< 1e-5** on **every year of all 12 seeds** (unit test `< 1e-6`) | Any seed/year **>= 1e-5** |
| **Stage 1 (Oak)** | Height (12-seed median, +/- 25% of §5 ranges; calibrated input $H_0$) at 40 / 120 / 200 / 300 | 7.5 to 16.3 m / 16.5 to 35.0 m / 21.0 to 36.0 m / 21.0 to 36.0 m | At 300: **< 18 m** or **> 40 m** |
| **Stage 1 (Oak)** | DBH (12-seed median, derived from White 1998 + champion +/- 25%) at 40 / 120 / 200 / 300 | 21 to 50 cm / 62 to 136 cm / 91 to 190 cm / 117 to 240 cm | At 40: `< 14` or `> 65 cm`; at 300: `< 90` or `> 290 cm` |
| **Stage 1 (Oak)** | Crown spread & plateau (ruling source: White/Lonsdale + 27.7 m champion) | 120: 14 to 26 m; 200: 16 to 30 m; 300: 16 to 32 m AND `spread_300 / spread_120 <= 1.45` | At 300: **< 10 m** or **> 38 m**, or ratio **> 1.75** |
| **Stage 1 (Oak)** | Big-limb slenderness (`>= 10 cm` primary limbs at 300) | Median qualifying count `>= 3` per seed AND 12-seed median slenderness **20 to 60** | Median count `< 3`, or slenderness **< 10** or **> 90** |
| **Stage 1 (Oak)** | 1.3x perturbation on $\alpha_p$, $\gamma$, $r_{\text{wake}}$ (each x1.3 and /1.3, 12 seeds at 300) | 0 collapsed seeds AND 12-seed median H, DBH, spread shift **< 40%** vs base | `>= 3` collapsed seeds OR any metric shifts **> 60%** |
| **Stage 1 (Oak)** | Owner's eye on bare + leafed stills (40, 120, 200, 300 on PR #163 camera) | Owner accepts old oak form as natural massive boughs | Owner rejects form after at most 1 iteration |
| **Stage 2 (Control)** | `Carried` vs `ExplicitFine` (per-shoot tip light & break-even) + `Carried` null-salt run (12 oak seeds, ages 40 & 120) | 12-seed medians of H, DBH, spread, leaf within **5%** AND paired per-seed median abs diff within **max(5%, 2 x null_noise)** at 40 & 120 | Any median drifts **> 10%**, paired median **> 15%**, or (`drift_120 > 2 * drift_40` AND `drift_120 > 5%`) |
| **Stage 3 (Spruce)** | Norway spruce at age 40 (12 seeds, same code, sourced traits; `shoot_max_m` calibrated) | **< 50 ms** native single-thread; H 10 to 17 m; DBH 20 to 38 cm; spread 4 to 10 m; leaf 100 to 320 m^2; excurrent conifer form on stills | **> 150 ms**, or H `< 7` / `> 22 m`, or loss of excurrent form without per-species branches |

---

## 7. Stage 1 Instrumentation Checklist (From Codex & Fable Warnings)

Stage 1 must log and report these diagnostics on its first 12-seed run alongside the pass/kill table:
1. **Timing breakdown:** light-lattice ms, arena-pass ms, total `SolveSections` evaluations per tree, and sag+adapter ms.
2. **Pre-sag vs post-sag moment & stress delta** (p50/p90/max on age-300 oak).
3. **Binding girth mechanism:** share of age-300 oak limb segments bound by pipe+heartwood vs mechanical load wood, plus exudation share and crown LAI by age (40, 80, 120, 200, 300).
4. **Cantilever sag unit tests:** exact closed-form verification against $F L^2 / (2 E I)$ (tip load) and $w L^3 / (6 E I)$ (uniform load), plus hanging-settle monotonicity.
