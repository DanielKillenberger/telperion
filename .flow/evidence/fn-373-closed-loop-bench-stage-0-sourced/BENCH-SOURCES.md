# Closed-Loop Bench Stage 0: Verified Ecophysiological Sources, 22 Nov 2026

Author: host session (pane 2, `fn-373-closed-loop-bench-stage-0-sourced`). Revised after Codex R1 design review (`CODEX-REVIEW.md`). Every value used by `BENCH-DESIGN.md` is recorded here with its primary source, DOI or URL, and read depth. Calibration inputs (Sections 1 to 4) are separated from validation targets (Section 5). Nothing in product code was edited.

**Read-depth tags:**
- `[full text]` - opened and checked directly in the full text PDF or PMC XML (either in this spec's `raw/` directory or in a cited `.flow/evidence/fn-351-020-the-release-candidate/` file).
- `[secondary]` - reported inside another paper that was read in full text.
- `[abstract]` - abstract or bibliographic record only (paywalled publisher).
- `[arithmetic]` - computed deterministically from tagged inputs (`raw/paper_check.py`), with any assumed exposure/conversion factor stated inline.
- `[estimate]` - no direct measurement reached; explicitly listed as an estimate with its reason.

---

## 1. Wood Mechanics, Density, and Carbon Chemistry

| Trait | Oregon white oak (*Q. garryana* / proxy) | Norway spruce (*Picea abies*) | Source and read depth |
|---|---|---|---|
| Dry basic density $\rho_{\text{dry}}$ (kg dry wood / m^3 green vol) | **600.0** (white oak *Q. alba* specific gravity 0.60; *Q. garryana* absent from table) | **351.4 +/- 11.0** trunk; **544.4 +/- 6.6** branch (trunk value used in scalar `Traits`) | Oak: Kretschmann 2010, Wood Handbook ch. 5, FPL-GTR-190 Table 5-3a, `treesearch/37427.pdf` `[full text]`. Spruce: Rosner et al. 2018, *Physiol. Plant.*, `PMC7379737`, DOI `10.1111/ppl.12790`, Table 1 `[full text]`. |
| Green wood density $\rho_{\text{green}}$ (kg / m^3) | **1,000.0** (*Q. alba* SG 0.60 at 64% heartwood / 78% sapwood moisture = 984 to 1,068; *Q. robur* 1,060) | **960.0** | Oak: Wood Handbook ch. 4 Table 4-1 (`treesearch/37428.pdf`) `[full text]` (`LIMB-SOURCES.md`); Lavers 1983 via Niklas & Spatz 2010 `[secondary]` (`PHASE2-SURVEY.md`). Spruce: Lavers 1983 via Niklas & Spatz 2010 `[secondary]` (`PHASE2-SURVEY.md`). |
| Green modulus of elasticity $E$ (GPa) | **8.6** (*Q. alba*; *Q. robur* 8.3) | **6.2** | Oak: Wood Handbook Table 5-3a `[full text]`; Lavers 1983 `[secondary]`. Spruce: Lavers 1983 via Niklas & Spatz 2010 `[secondary]` (`PHASE2-SURVEY.md`). |
| Green modulus of rupture $\sigma_{\text{break}}$ (MPa) | **57.0** (*Q. alba*) | **39.0 to 41.0** (Sitka / red spruce green MOR 39,000 to 41,000 kPa; proxy for *P. abies*) | Wood Handbook Table 5-3a (`treesearch/37427.pdf`) `[full text]`. |
| Working self-weight bending stress $\sigma_{\text{work}}$ (MPa) | **12.7** (= 57 / 4.5 safety factor); cross-check **11.1 +/- 3.3** across 40 woody species | **9.0** (= 40 / 4.5 safety factor) | Safety factor 4.5: Mattheck & Breloer 1994 via Wilson 2013 `[secondary]` (`LIMB-SOURCES.md`). 11.1 MPa (range 5.2 to 18.9): Evans, Kahn-Jetter, Torres, Martinez & Tarsia 2007/2008, *Trees* 22:283-289, DOI `10.1007/s00468-007-0182-7` `[abstract]` (Springer paywall). |
| Live wood carbon fraction $f_C$ (kg C / kg dry wood) | **0.472** (angiosperm dead wood 47.18 +/- 0.79%, global live wood 47.2 +/- 0.8%) | **0.492** (gymnosperm +2.0% above angiosperm: 49.19 +/- 0.79%) | Martin et al. 2021, *Nat. Commun.*, `PMC7873216`, DOI `10.1038/s41467-021-21149-9`, Table 1 & Results `[full text]`. |
| Dry wood carbon density $\rho_C = \rho_{\text{dry}} f_C$ (kg C / m^3) | **283.20** | **172.89** (trunk) | `[arithmetic]` from $\rho_{\text{dry}}$ and $f_C$ above. |
| Wood growth respiration overhead $r_g$ (kg C respired / kg C built) | **0.25** (0.43 g CO2 / g new dry wood = 0.1173 g C / g dry wood -> 0.1173 / 0.472 = 0.248) | **0.25** (shared biosynthetic overhead) | Penning de Vries 1975 as applied to *Q. robur* in Wytham Woods (`PMC13264429`, *Tree Physiol.* 2026, DOI `10.1093/treephys/tpag060`, Methods) `[full text]`. Applied to leaf and root biosynthesis as `[estimate]` (BIOME-BGC uses 0.30 across all tissues, `PMC7888599` `[full text]`). |
| Total wood construction cost $c_{\text{wood}} = \rho_C (1 + r_g)$ (kg C / m^3) | **354.00** | **216.11** (trunk) | `[arithmetic]` from $\rho_C$ and $r_g$ above. |

---

## 2. Sapwood Pipe Model, Respiration, and Carbon Storage

| Trait | Oregon white oak | Norway spruce | Source and read depth |
|---|---|---|---|
| Leaf area per sapwood area $R_{LS}$ (m^2 leaf / cm^2 sapwood) | **0.23 +/- 0.02** at 10 m (40 yr), rising linearly to **0.37 +/- 0.01** at 25 m (250 yr) | **0.36** (28 trees, 7 to 31 m) | Oak: Phillips et al. 2003, *Funct. Ecol.* 17:832-840, Table 1 `[full text]` (`PHASE2-SURVEY.md`). Spruce: McDowell et al. 2002, *Oecologia* 132:12-20, Table 1 `[full text]` (`PHASE2-SURVEY.md`). |
| Sapwood ring count $N_{\text{sap}}$ (years) | **16.0** (<100 yr), **20.4** (100 to 200 yr), **25.9** (>200 yr); modelled as smooth ramp 16 to 26 over ages 40 to 250 | **30.0** (alpine *P. abies* heartwood-sapwood boundary 40 to 60 rings in old trees; 30 listed estimate for age 40) | Oak: Hollstein in Haneca, Čufar & Beeckman 2009, *J. Archaeol. Sci.* 36:1-11, Table 1 `[secondary]` (`PHASE2-SURVEY.md`). Spruce: `[estimate]` (`PHASE4-SURVEY.md`) checked against `PMC11428168` (`10.1021/acs.est.4c05662`) `[full text]`. |
| Live sapwood maintenance respiration $r_m$ (kg C / kg C live sapwood / yr) | **0.022** (6.32 kg C / m^3 sapwood / yr at mean annual 10 C) | **0.022** (3.80 kg C / m^3 sapwood / yr at mean annual 10 C) | Oak: Wytham Woods *Q. robur* (`PMC13264429`, *Tree Physiol.* 2026 `[full text]`): slope 0.411 umol CO2 m^-2 s^-1 per cm sapwood depth at 23 C (= 41.1 umol m^-3 s^-1), scaled with $Q_{10}=2.0$ to Wytham mean annual 10 C -> 16.7 umol m^-3 s^-1 = 6.32 kg C m^-3 yr^-1 = 0.0223 kg C / kg C sapwood / yr; Table 1 confirms maintenance is 88.3% of annual oak stem efflux. Cross-check: Lavigne & Ryan 1997 boreal conifers 0.5 to 2.7 nmol C / mol C sapwood / s at 15 C -> 0.011 to 0.060 kg C / kg C / yr at 10 C `[secondary]`. |
| Non-structural carbohydrate (NSC) storage cap (`nsc_cap_frac`) | **0.08** (8% of live sapwood carbon) | **0.08** (8% of live sapwood carbon) | `[estimate]` anchored to temperate tree stem sapwood NSC pools (~5 to 10% of sapwood dry mass, e.g. Hoch et al. 2003 / Furze et al. 2019). |
| Hydraulic potential height scale $H_0$ (m) | **34.8** (*Q. garryana* published height ceiling) | **61.0** (*P. abies* published height ceiling; trunk $K_s$ 41.8e-4, $P_{50}$ -2.2 MPa) | Oak $H_0$: Gould, Harrington & Devine 2011 `[record]` (`PHASE4-SURVEY.md`). Spruce: USDA FEIS `[record]` (`PHASE4-SURVEY.md`); Rosner et al. 2018 `PMC7379737` `[full text]`. |

---

## 3. Foliage Economics, Photosynthesis, and Whole-Tree Partitioning

| Trait | Oregon white oak (*Q. robur* proxy) | Norway spruce (*Picea abies*) | Source and read depth |
|---|---|---|---|
| Leaf mass per area (LMA) and leaf C per m^2 (`lma_c`) | LMA **63.2 +/- 0.6** g/m^2; leaf C **47.1 +/- 0.4%** -> **0.0298 kg C / m^2**; construction cost **0.0372 kg C / m^2** | BIOME-BGC evergreen needleleaf SLA **10.6 to 12.0** m^2 / kg C -> **0.090 kg C / m^2** (Hager & Sterba dominant spruce SLA 4.0 m^2/kg = 0.123 kg C/m^2); construction cost **0.1125 kg C / m^2** | Oak: Visakorpi et al. 2020, *PLoS ONE* 15:e0228157, `PMC6980561`, Table 1 (n=616 leaves, 10 mature *Q. robur*) `[full text]`. Spruce: BIOME-BGC Table 1 (`PMC7888599`, *PLoS ONE* 2021, DOI `10.1371/journal.pone.0247165`) `[full text]`; Laubhann et al. 2010 (`PMC2954308`) citing Hager & Sterba 1985 `[secondary]`. |
| Fresh wet leaf mass per area (`leaf_wet_kg_m2`) | **0.18** kg wet / m^2 (~65% water content on 0.0632 kg dry / m^2) | **0.40** kg wet / m^2 (~55% water content on ~0.18 kg dry / m^2) | `[estimate]` from dry LMA and typical fresh broadleaf/conifer leaf moisture fractions. |
| Leaf longevity (`leaf_years`) | **1.0 yr** (deciduous) | **6.0 yr** (half-life 5.5 yr, all shed by 12 yr; Reich 6.4 to 7.2 cohorts) | Spruce: Muukkonen & Lehtonen 2004; Reich et al. 1996 (`SPRUCE-NEEDLE-YEARS.md`, `PHASE4-SURVEY.md`) `[abstract/record]`. |
| Light-saturated photosynthesis $A_{\text{sat}}$ and half-saturation $L_{1/2}$ | $A_{1000}$ **10.8 to 11.6**, $A_{\text{sat}}$ **15.3 to 19.8** umol m^-2 s^-1; half-saturation $K$ **168 to 197** umol m^-2 s^-1 ($L_{1/2} \approx \mathbf{0.13}$ at 1,500 PAR); mature 175-yr *Q. robur* mean daily $A_{\text{net}}$ up to **12.2** umol m^-2 s^-1 | Projected-area $A_{\text{sat}}$ ~5 to 10 umol m^-2 s^-1; $L_{1/2} = \mathbf{0.12}$ | Oak: Visakorpi et al. 2020 `PMC6980561` Table 1 `[full text]`; Gardner et al. 2022 BIFoR FACE `PMC8754963` (`10.1093/treephys/tpab090`) `[full text]`. Spruce $L_{1/2}$: `[estimate]` (`PMC12704415` `[full text]` confirms thermal stability of $A_{\text{sat}}$). |
| Annual sunlit carbon assimilation $P_{\max}$ (kg C / m^2 sunlit leaf / yr) | **0.90** (`[arithmetic/estimate]`: 10 umol m^-2 s^-1 sunlit daytime net assimilation x assumed 175 growing days x 12 h/day = 0.907 kg C m^-2 yr^-1) | **0.45** (`[estimate]`: half oak peak $A_{\text{sat}}$ over ~220-day evergreen season, projected-area basis) | Oak instantaneous rate: `PMC6980561` & `PMC8754963` `[full text]`; seasonal integration (175 d x 12 h) is `[estimate]`. Spruce: `[estimate]`. |
| Canopy light extinction coefficient $k$ | **0.50** | **0.50** | BIOME-BGC Table 1 row 33 (`PMC7888599`) `[full text]`. |
| Fine-root to new-leaf C ratio | **1.0** | **1.0** | BIOME-BGC Table 1 row 14 (`PMC7888599`) `[full text]`. |
| Coarse-root to new-stem C ratio | **0.30** | **0.30** | BIOME-BGC Table 1 row 17 (`PMC7888599`) `[full text]`. |
| Fine-shoot organ length (`fine_shoot_len_m`) and leaf area (`fine_shoot_leaf_m2`) | Short shoot **0.08 m** (`[estimate]`), **0.0090 m^2** (~5 leaves x 18.1 cm^2 single leaf, `[estimate]` on leaf count per short shoot) | Current-year shoot **0.048 m**, **0.00134 m^2** projected needle area (13.0 to 13.7 cm^2 per shoot, 18 to 31 needles/cm) | Oak single leaf (18.1 +/- 0.5 cm^2): Visakorpi et al. 2020 `PMC6980561` Table 1 `[full text]`; short-shoot length/count `[estimate]`. Spruce shoot length & area: Bellan et al. 2019 `[full text]` (`PHASE4-SURVEY.md`). |
| Maximum annual structural shoot extension (`shoot_max_m`) | **0.30 m/yr** (sapling 0.16 m/yr Hibbs & Yoder; released epicormics 0.20 to 0.36 m/yr Devine & Harrington; young red oak 0.48 m) | **0.40 m/yr** (`[estimate]` from open-grown 40-yr height 12 to 15 m) | Oak: Devine & Harrington 2006 `[full text]` (`RENEWAL-SOURCES.md`); Hibbs & Yoder 1993 `[record]` (`PHASE4-SURVEY.md`). Spruce: `[estimate]`. |

---

## 4. Architectural, Renewal, and Model-Form Traits (Explicitly Tagged Estimates)

Where literature bounds persistence or qualitative architecture without giving a single differential parameter, the exact numerical value is tagged `[estimate]`:

| Trait | Oak | Spruce | Basis and read depth |
|---|--:|--:|---|
| `bud_stock_per_m` (dormant buds / m) | **60.0** | **10.0** | Oak: **50 to 70 buds/m** on young stem, Meier, Saunders & Michler 2012, *Tree Physiol.* 32:565-584 `[full text]` (`RENEWAL-SOURCES.md`). Spruce: `[estimate]` (isolated external buds, low stock). |
| `bud_decay_rate` (yr^-1) | **0.025** | **0.08** | `[estimate]` anchored to persistence bounds in Meier et al. 2012 `[full text]` (oak buds persist >= 40 yr, $e^{-0.025 \times 40} = 0.37$; spruce buds rarely > 15 yr, $e^{-0.08 \times 15} = 0.30$). |
| `apical_control` ($\lambda$) | **0.50** | **0.75** | `[estimate]` continuous architectural axis (per-order lateral weight ratio $\rho_{\text{lat}} = (1-\lambda)/\lambda$: oak 1.0, spruce 1/3). |
| `branch_readiness` | **2.5** | **4.0** | `[estimate]` continuous architectural axis (oak scattered laterals vs spruce 4-to-5 branch pseudo-whorl). |
| `insertion_rad` | **0.85** | **1.15** | `[estimate]` continuous architectural axis (~49 deg ascending oak boughs vs ~66 deg spreading spruce tiers). |
| `lateral_angle_target` (plagiotropic set-point elevation, rad) | **+0.45** | **-0.05** | `[estimate]` continuous branch-elevation target (+26 deg ascending oak boughs vs -3 deg level/slightly drooping spruce tiers). |
| `tropism` (orthotropic upward pull on trunk, rad/m) | **0.25** | **0.45** | `[estimate]` continuous architectural axis; laterals steer toward `lateral_angle_target` at rate `tropism * (1 - lambda)`. |
| `phototropism` (normalized light-gradient steering, rad/m) | **0.35** | **0.15** | `[estimate]` continuous architectural axis (oak seeks canopy gaps; spruce holds tier geometry). |
| `wander_rad_per_m` (keyed heading jitter, rad/m) | **0.22** | **0.08** | `[estimate]` continuous architectural axis (gnarled oak vs straight conifer axes). |
| `sympodial_abort` (annual terminal-bud abort probability) | **0.12** | **0.0** | `[estimate]` continuous monopodial-to-sympodial axis trait. |
| `phyllotaxis_rad` (azimuth step between buds, rad) | **2.39996** | **1.25664** | `[full text / geometry]` golden angle ($137.5^\circ$) for alternate spiral oak vs $2\pi / 5$ ($72^\circ$) 5-part whorl for spruce. |
| `r_ls_h_lo` / `r_ls_h_hi` (m) | **10.0 / 25.0** | **10.0 / 25.0** | `[full text]` Phillips et al. 2003 height endpoints for oak $R_{LS}$ ramp (dormant when `R_LS_lo == R_LS_hi` on spruce). |
| `n_sap_y_lo` / `n_sap_y_hi` (yr) | **40.0 / 250.0** | **40.0 / 250.0** | `[secondary]` Hollstein age endpoints for oak $N_{\text{sap}}$ ramp (dormant when `N_sap_lo == N_sap_hi` on spruce). |

---

## 5. Independent Validation Target Ranges (Never Used as Model Inputs)

These empirical measurements judge Stages 1 and 3 after the bench runs:

| Measure | Oregon white oak | Norway spruce | Source and read depth |
|---|---|---|---|
| Open-grown DBH by age | **40 yr:** 28 to 40 cm (White *Q. robur*), 26 cm (*Q. garryana* max); **80 yr:** 56 to 79 cm; **120 yr:** 83 to 109 cm; **200 yr:** 121 to 152 cm; **300 yr:** 156 to 192 cm (*Q. garryana* champion 233 cm) | **40 yr:** ~25 to 35 cm open (height/DBH ~40 UK amenity; stand 15.3 +/- 4.0 cm) | White 1998 `[full text]` (`PHASE2-SURVEY.md`); Gould et al. 2008; National Champion Tree Program `[full text]` (`LIMB-SOURCES.md`); UK Urban Tree Handbook `[full text]` (`TREES-AGAINST-NATURE.md`). |
| Height by age | **40 yr:** ~10 to 13 m; **120 yr:** ~22 to 28 m; **200 to 300 yr:** 28 to 34.8 m (champion 29.6 m, record 36.6 m) | **40 yr:** ~11 to 16 m (stand 15.5 +/- 3.3 m at ~36 yr) | Stein 1990; Gould et al. 2011; Bellan et al. 2019 `[full text]` (`TREES-AGAINST-NATURE.md`, `LIMB-SOURCES.md`). |
| Crown spread and plateau | Plateau from **80 to 120 yr** (White 1998, Lonsdale 2013); open *Q. robur* 95% quantile 17.4 to 21.8 m at 120 yr, 29.3 to 34.6 m at 300 yr; *Q. garryana* champion **27.7 m** | **40 yr:** ~6 to 8 m (cone) | White 1998 & Lonsdale 2013 `[full text]` (`RENEWAL-SOURCES.md`); Pretzsch et al. 2015 `[record]`; National Champion `[full text]` (`LIMB-SOURCES.md`). |
| Big-limb slenderness (path / basal diameter) | **25 to 45** for large limbs (Angel Oak 27.1 m / 1.09 m = **24.9**; pin oak mean 4.69 m / 0.153 m = **30.7**; elastic similarity $L \propto d^{2/3}$ above 3 m; young twigs 100 to 125) | Not bounded separately (conifer tiers) | Dahle et al. 2017 `[full text]`, Kane & Finn 2014 `[full text]`, TCLF Angel Oak `[full text]` (`LIMB-SOURCES.md`). |
| Standing leaf area (age 40) | Open *Q. douglasii* LAI **2.5 to 7.7** (mean 4.4) over crown projection | **110 to 310 m^2** (Laubhann et al. 2010 `PMC2954308` `[full text]`, Dirnberger et al. 2017 `[full text]`, Burger 1941 `[secondary]`) | `TREES-AGAINST-NATURE.md`, `PHASE4-SURVEY.md`, `PMC2954308` `[full text]`. |

---

## 6. Honest Gaps and Substitutions

1. **Species substitutions:** *Q. garryana* lacks direct full-text measurements for wood MOR/MOE/density (*Q. alba* used), leaf LMA/$A_{\text{sat}}$ (*Q. robur* used), sapwood rings (*Q. robur*/*petraea* used), and live sapwood respiration (*Q. robur* used). *P. abies* uses Sitka/red spruce green MOR as proxy. Every substitution is tagged above.
2. **Seasonal assimilation & foliage estimates:** Oak annual $P_{\max} = 0.90$ assumes 175 growing days x 12 h sunlit daytime assimilation on top of full-text instantaneous rates (`PMC6980561`, `PMC8754963`). Spruce $P_{\max} = 0.45$, `leaf_wet_kg_m2`, `nsc_cap_frac`, and leaf `r_g = 0.25` are explicit `[estimate]` values.
3. **Architectural geometry parameters:** `apical_control`, `branch_readiness`, `insertion_rad`, `tropism`, `phototropism`, `wander_rad_per_m`, `sympodial_abort`, and oak short-shoot geometry are continuous architectural `[estimate]` traits (Section 4), not measured physiological constants.
4. **Calibrated height inputs vs validation targets:** Oak `height_scale` ($H_0 = 34.8\text{ m}$) comes from the published species ceiling and spruce `shoot_max_m` ($0.40\text{ m/yr}$) is estimated from open-grown 40-yr height; both are marked as calibrated height inputs. DBH, crown spread plateau, leaf area, big-limb slenderness, speed, conservation, and stills form remain independent validation tests.
5. **Model constants:** All shared numerical model constants (including the three primary perturbation parameters $\alpha_p$, $\gamma$, $r_{\text{wake}}$ and every secondary geometric/structural constant) are listed explicitly in `BENCH-DESIGN.md` Section 2.
