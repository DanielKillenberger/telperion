# Across-Seed Structural Diversity Audit (`origin/master` @ `6bb189b63`)

**Date:** 2026-12-15  
**Commit audited:** `6bb189b6388293ca5b25b3bb4a5222e64b29e6e2` (read-only audit; zero engine code modified)  
**Hardware:** NVIDIA GeForce RTX 3080 (`1024×1024` native offscreen stills, shared trunk-collar-registered camera per species)  
**Question answered:** *"Evaluate if the across-seed diversity needs changes as well. Because currently all the trees look pretty similar, I reckon."* (Daniel, 2026-12-15)

---

## Executive Verdict

**Yes — Daniel's visual instinct is empirically confirmed, and the root cause is structural, not cosmetic.** Across 5 diverse shipped species × 4 seeds (`1, 7, 13, 42`, plus an N=16 population check on seeds `1..=16`), the current closed-loop grower exhibits **severe low-dimensional collapse** at the macro-architectural scale—worst on excurrent and mid-dominance species (`norway-spruce`, `silver-birch`, `european-beech`), moderately constrained on `japanese-maple`, and healthiest (though still lower-bole-locked) on `oregon-white-oak`.

The single most striking smoking gun discovered in this audit:

1. **One 1D scalar (`drive`) controls 84–97% of macro height & proportion variance.** Across `N=16` seeds, Pearson correlation between the single root hash `drive` (`engine.rs:72`) and final tree height is **$r = +0.986$** on `silver-birch` ($R^2 = 97.2\%$), **$r = +0.974$** on `norway-spruce` ($R^2 = 94.9\%$), and **$r = +0.917$** on `european-beech` ($R^2 = 84.1\%$). In our 4-seed gallery, **seed 7 (`drive = +0.6928`) is the tallest tree on all 4 tall species, and seed 42 (`drive = -0.8488`) is the shortest tree on all 5 species.** Different seeds do not explore a multi-dimensional space of tree forms—they slide along a single 1D height/narrowness slider.
2. **Crown asymmetry is virtually zero (< 2% of crown width) on 3 of 5 species.** Mean foliage Center-of-Mass horizontal offset is only **0.11 m** on an 8.8 m `norway-spruce` (1.2%), **0.17 m** on a 13.6 m `european-beech` (1.2%), and **0.18 m** on an 11.7 m `silver-birch` (1.6%).
3. **Lower trunks are ironed back to a vertical plumb line.** Peak main-stem horizontal displacement is only **0.06–0.13 m** over 13.6 m on `norway-spruce` (< 0.9% lean), **0.16–0.66 m** on `european-beech`, and **0.19–0.61 m** over 18.3 m on `silver-birch`. Even on `oregon-white-oak`, every seed starts with a strictly upright lower bole to 2.0+ m because `sympodial_abort` is hard-gated to `0.0` below `z = 2.0 m`.
4. **Macro-envelope silhouette overlap is clone-like.** Because `twigs.rs` and `foliage_pack.rs` have abundant high-frequency RNG (48 sites), fine-pixel pairwise IoU looks deceptively moderate (`0.31–0.51`). Once small porous leaf gaps are closed (morphological closing radius 20 px ≈ 2% of frame width, matching human perception of crown silhouette at landscape distance), **pairwise Macro-Envelope Silhouette IoU is `0.797` on `norway-spruce`, `0.603` on `silver-birch`, `0.598` on `japanese-maple`, `0.594` on `european-beech`, and `0.515` on `oregon-white-oak`.**

---

## Part 1 — Code Audit: Every Source of Seed Variation & Every Over-Deterministic Bottleneck

### 1.1 Complete Inventory of Seed / RNG Entry Points in `crates/telperion-core/src/pipeline/grow/`

Every random draw in the closed-loop grower derives from deterministic keyed `splitmix64` / `key_mix` hashes rooted in `seed` (`rng.rs:7–27`). Below is **every** place seed entropy enters macro-architecture vs fine detail:

| Stage & File | Exact Location | Formula / Mechanism | Effective Range / Impact on Macro Form |
| :--- | :--- | :--- | :--- |
| **Root seedling init** (`engine.rs`) | `L71–75` | `key = key_mix(seed, 0, 0x524F_4F54, 0)`; `drive = Segment::drive_draw(key) ∈ [-1, 1]`; `traits.apical_control += activity * (lam - 0.05) * (0.99 - lam) * 0.25 * drive` | **Only tree-level trait perturbation in the entire engine.** Max shift is `±0.055` at `lam=0.52` (`±0.034` maple, `±0.048` oak/birch, `±0.053` beech, `±0.040` spruce). All other 60+ traits (`shoot_max_m`, `height_scale`, `branch_readiness`, `insertion_rad`, `tropism`, `crown_clear_frac`, etc.) are **bit-identical** across seeds. |
| **Axis `drive` inheritance** (`arena.rs`, `solver.rs`) | `arena.rs:53–67`, `solver.rs:365` | `child_drive`: renewal `0.035` along same order, `0.55` on new order. `extension`: `recruitment * (v + 0.40 * drive * v * (1 - v))` | **`v * (1 - v)` vanishes on vigorous leaders (`pa = 0 => v = 1 => effect = 0.0`)** and is tiny (`±7.5%`) on young primary scaffolds (`v ≈ 0.75`). |
| **Stem coherent bend** (`propose.rs`) | `L204–213` | `order == 0`: `phase = unit_f64(root) * TAU`; `bend = 0.28 + 0.80 * sin(phase + 0.55 * path_len)`; `sweep = wander_perp(root ^ TAG_WANDER, h, sd)` scaled by `wander_at(pa)` | **Self-cancelling oscillation** (wavelength `2π / 0.55 ≈ 11.4 m`), scaled by tiny `wander_rad_per_m` (`0.095` spruce, `0.18` birch, `0.22` beech) and overwhelmed by vertical tropism + annual reaction-wood straightening. |
| **Per-flush apex wander** (`propose.rs`) | `L202, L220` | `eta = wander_perp(key_mix(s.key, year, TAG_WANDER, 0), h, sd)` scaled by `wander_at(pa)` | Uncorrelated zero-mean white noise per year; averages out over 40 flushes. |
| **Lateral pitch `drive` bias** (`propose.rs`) | `L160–164` | `theta += (1 - pa) * activity * (1 - whorl_strength) * (0.26 + 0.35 * drive)` | **Identically `0.0` on `norway-spruce` (`whorl_strength = 1.0`).** Modest `±0.25 rad` on low-PA broadleaves. |
| **Sympodial relay fork** (`sinks.rs`, `propose.rs`) | `sinks.rs:106–118`, `propose.rs:356–449` | `h_ramp = ((tip[2] - 2.0) / (abort_min_h - 1.0)).clamp(0, 1)`; `pressure = p_relay * (1 - 0.65*(1 - p_relay)*drive)`; `relay = activity * smoothstep(0.64*u_abort, 0.05 + 0.95*u_abort, pressure)`. Random `phi0`, sister `skew ∈ [-0.5, 0.5]`. | **Strictly `0.0` below `z = 2.0 m`**, strictly `0.0` on `norway-spruce` (`sympodial_abort = 0.0`), negligible on `silver-birch` (`0.015`). Wide smoothstep creates small `share` values that permanently stunt sister `recruitment`. |
| **Lateral bud release & geometry** (`sinks.rs`, `propose.rs`) | `sinks.rs:166`, `propose.rs:451–530` | `bud = smoothstep(0, 0.22, expected - j - 0.78 * u_draw)`; `rank` jitter `±0.25/(expected+1)`; `phi_jitter ∈ ±0.325 rad`; `ins_j = ins_lat * (1 ± 0.20)`; `l_lat_j = l_lat * bud * [0.76, 1.24]`. | **Tightly bounded symmetric jitter.** Expected count `m_exp` is purely deterministic; whorls (`whorl_strength = 1.0`) emit 5–6 nearly uniform radial spokes every year at `t_attach ≈ 0.86–0.99`. |
| **Lower-bole self-pruning** (`trait_curves.rs`, `pass2.rs`) | `trait_curves.rs:197–208` | `clear_be_mult = 1 + (3 + crown_clear_strength - 1.2 * drive * activity) * u^2` | **Dormant on `norway-spruce` (`crown_clear_frac = 0.0`).** Tiny relative swing on `oregon-white-oak` (`gain = 15.0`, so `±1.2` is only `±8%`). |
| **Annual creep / straightening** (`sag.rs`) | `L387–410, L428–438` | Main stem reaction-wood straightening `raw_up = lean * 0.16 * active * response`; lateral lift `(0.018 + 0.014 * drive) * deficit`. | **No RNG.** Actively *removes* trunk lean diversity every year; `drive` modulation zeroed by `(1 - whorl_strength)` on spruce. |
| **Epicormic wake** (`sinks.rs`, `propose.rs`) | `sinks.rs:205–261`, `propose.rs:95–115` | `u_wake < p_wake`, random azimuth `phi_epi`. | Almost dormant on uncut open-grown trees (`delta_loss ≈ 0`, `wound == 0`). |
| **Fine bearer & shoot capacity** (`traits.rs`, `sinks.rs`, `propose.rs`) | `traits.rs:421`, `sinks.rs:194`, `propose.rs:278` | Fractional shoot rounding (`u < x - floor(x)`). | Sub-shoot rounding only; zero macro-silhouette effect. |
| **Draw-time meso-twigs & foliage** (`twigs.rs`, `twig_steer.rs`, `foliage_pack.rs`, `spray.rs`) | 48 call sites (`twigs.rs`: 32, `foliage_pack.rs`: 13, `twig_steer.rs`: 3, `spray.rs`: 11) | Rich per-twig azimuth, length `[0.55, 1.20]`, arch, crook length, fork chance, leaf scatter. | **High-frequency local texture ONLY.** Cannot change trunk lean, primary scaffold layout, tree height, crown width, or macro silhouette. |
| **Carbon solver, mechanics, light field** (`solver.rs`, `mechanics.rs`, `light.rs`, `deficit.rs`) | Entire files | **Zero RNG.** Isotropic 9-ray sky (`light.rs:45–73`), uniform global `s_scale` solver (`solver.rs`), deterministic pipe + cantilever stress (`mechanics.rs`). | Strong global negative-feedback equilibrium that **homogenizes** different seeds toward one identical species shell. |

---

### 1.2 Seven Exact Mathematical Bottlenecks Causing "Clone-Like" Across-Seed Trees

1. **Single-Scalar Collapse (`engine.rs:71–75`):** Only one seedling draw (`drive`) perturbs only one trait (`apical_control`) by `±0.034–0.053`. Because `shoot_max_m`, `height_scale`, `branch_readiness`, `p_max`, `lateral_angle_target`, `insertion_rad`, and `crown_clear_frac` are identical across all seeds, every tree of a species sits on a **1-dimensional manifold** parameterized by `drive`. On `silver-birch` and `norway-spruce`, `drive` alone explains **95–97% of height variance** and **93–94% of aspect-ratio variance**!
2. **Negative-Feedback Isotropic Equilibrium (`light.rs:45–73`, `pass2.rs`, `solver.rs`):** The 9-ray sky (`zenith + 4×60° + 4×30°`) is 100% azimuthally symmetric, and every seedling starts strictly vertical at `(0, 0, 0)`. Whenever a random lateral bud is slightly shorter (`0.76×`), the Beer-Lambert light field grants extra light to its neighbors, which grow faster and fill the exact same symmetric envelope. Over 40 years, this closed-loop homeostasis drives foliage CoM asymmetry down to **1.2–1.6% of crown width** on spruce, beech, and birch!
3. **Triple Plumb-Line Lock on Trunks (`engine.rs:90`, `propose.rs:154–156, 208`, `sag.rs:387–410`):**
   - Seedling launches strictly vertical (`heading = [0, 0, 1]`).
   - High `tropism` (`1.55` spruce, `0.70` birch, `0.50` beech, `0.46` oak) pulls every new leader segment back toward `+Z`.
   - `propose.rs:208` uses `sin(phase + 0.55 * path_len)`, whose 11.4 m wavelength reverses curvature before the trunk can sweep sideways.
   - `sag.rs:387–410` applies annual reaction-wood straightening (`raw_up = lean * 0.16 * active * response`) to every `order == 0` segment every single year, ironing out early juvenile lean.
4. **Hard `2.0 m` Sympodial Exclusion Floor & Smoothstep Dilution (`sinks.rs:107–117`, `propose.rs:356–449`):**
   - `h_ramp = ((tip[2] - 2.0) / 2.4).clamp(0, 1)` forbids any sympodial leader fork below 2.0 m regardless of species or seed.
   - Because `relay` enters both initial sister length (`share * l_new`) and permanent `recruitment` (`parent.recruitment * share`), moderate draws produce stunted side-twigs rather than genuine codominant leaders—keeping `european-beech` and `silver-birch` locked to a single central spire on 100% of seeds.
5. **Vanishing `drive` Term at Low PA (`arena.rs:66`):** `extension()` scales `drive` by `0.40 * v * (1 - v)`. At `pa = 0` (`v = 1.0`), **`v * (1 - v) == 0.0`**, so `drive` has zero effect on leader extension and minimal effect (`±7.5%`) on young primary scaffolds—preventing true early competitive races between primary limbs.
6. **Zeroed `drive` Terms on Whorled Conifers (`propose.rs:163`, `sag.rs:393`):** Both lateral pitch variation and reaction-wood response attenuation multiply by `(1.0 - traits.whorl_strength)`. On `norway-spruce` (`whorl_strength = 1.0`), **both terms vanish completely**, while `sympodial_abort = 0.0` and `crown_clear_frac = 0.0` disable the other two macro-variation channels. Result: spruce crown width across 16 seeds is locked at `8.94 ± 0.19 m` (**CV = 2.09%**)!
7. **Clockwork Identical Growing Seasons (`engine.rs:299–522`):** Every year `1..age` has identical `p_max` and `shoot_max_m` with zero inter-annual growth-year variation or occasional terminal bud setback, producing ruler-even vertical whorl/tier spacing on spruce, beech, and birch.

---

## Part 2 — Empirical Quantitative Measurements & RTX 3080 Visual Proof

### 2.1 Experimental Protocol
- **5 shipped presets at canonical age:** `oregon-white-oak` (age 40, plus age-80 sensitivity check), `european-beech` (age 40), `silver-birch` (age 40), `japanese-maple` (age 48), `norway-spruce` (age 40).
- **4 gallery seeds per species:** `1, 7, 13, 42` (20 trees, 40 `1024×1024` RTX 3080 PNGs: `whole` & `bare`, plus 10 labeled 4-seed strips).
- **Root `drive` draws for gallery seeds:** `seed 7 = +0.6928`, `seed 13 = -0.0282`, `seed 1 = -0.2368`, `seed 42 = -0.8488`.
- **100% honest camera registration:** For each species, all 4 seeds (`whole` and `bare`) are rendered with the **exact same `Camera`**, solved via `hero_pose` on the horizontally-symmetrized union bounds of all 4 seeds so the trunk collar `(0, 0, 0)` sits at the exact horizontal center and metric scale is identical across all 4 panels.
- **Silhouette Pairwise IoU (6 pairs per species):** Computed from exact `1024×1024` GPU foreground masks (black-material tree over shadowless white backdrop, no scale figure). We report **both**:
  - **Exact Pixel IoU:** raw foreground mask overlap (sensitive to porous leaf/twig gaps).
  - **Macro-Envelope IoU:** morphologically closed foreground mask (`r = 20 px`, ~2% of frame width), directly quantifying how "clone-like" the outer crown silhouette reads to a human eye.
- **Population validation (`N=16`):** Additional metrics-only sweep over seeds `1..=16` per species to verify population CVs and compute `r(drive, H)` and `r(drive, W/H)`.

### 2.2 Cross-Species Summary Table (Seeds `1, 7, 13, 42` + `N=16` Population)

| Species (Age) | Height `m` (4-seed CV / N=16 CV) | Crown Width `m` (4-seed CV / N=16 CV) | Aspect `W/H` (4-seed CV / N=16 CV) | Crown CoM Offset `m` (% of W) | Peak Stem Lean `m` (% of H) | Lowest Major Scaf `m` (CV) | Scaf Count (`>25%` / `>15%`) | Whole IoU (Pixel / **Env**) | Bare IoU (Pixel / **Env**) | `r(drive, H)` (N=16) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **oregon-white-oak** (40) | `10.36 ± 0.91` (8.8% / **6.1%**) | `10.11 ± 0.80` (7.9% / **10.9%**) | `0.99 ± 0.13` (12.9% / **11.4%**) | `0.70` (6.9%) | `0.63` (6.1%) | `2.96` (29.3%, >25%) | `5–6` / `6–13` | `0.314` / **0.515** | `0.197` / **0.508** | **+0.692** |
| **european-beech** (40) | `12.11 ± 1.19` (9.8% / **8.1%**) | `13.64 ± 1.23` (9.1% / **9.4%**) | `1.13 ± 0.05` (**4.2%** / **5.8%**) | **`0.17` (1.2%)** | `0.34` (2.8%) | `1.25` (22.3%, >25%) | `5–8` / `16–21` | `0.339` / **0.594** | `0.266` / **0.582** | **+0.917** |
| **silver-birch** (40) | `18.27 ± 1.76` (9.6% / **11.8%**) | `11.69 ± 0.95` (8.2% / **8.8%**) | `0.65 ± 0.12` (17.9% / **19.3%**) | **`0.18` (1.6%)** | `0.36` (2.0%) | `1.62` (15.1%, >15%) | `0–2` / `18–22` | `0.317` / **0.603** | `0.210` / **0.546** | **+0.986** |
| **japanese-maple** (48) | `5.58 ± 0.17` (**3.1%** / **4.0%**) | `7.80 ± 0.61` (7.8% / **6.2%**) | `1.40 ± 0.08` (**6.1%** / **6.5%**) | `0.40` (5.1%) | `0.49` (8.8%) | `0.86` (30.1%, >25%) | `7–10` / `10–15` | `0.396` / **0.598** | `0.338` / **0.587** | **+0.482** |
| **norway-spruce** (40) | `13.63 ± 0.87` (6.4% / **7.9%**) | `8.80 ± 0.12` (**1.3%** / **2.1%**) | `0.65 ± 0.05` (7.1% / **8.1%**) | **`0.11` (1.2%)** | **`0.11` (0.8%)** | `1.30` (**6.9%**, >15%) | `0` / `20–33` | **`0.512` / 0.797** | **`0.491` / 0.797** | **+0.974** |

*Age-80 sensitivity check (`oregon-white-oak`, age 80, seeds 1/7/13/42):* Height `16.15 ± 1.26 m` (**CV = 7.83%**), Width `20.03 ± 1.62 m` (**CV = 8.07%**), Aspect `1.24 ± 0.09` (**CV shrinks to 6.94%** from 12.85% at age 40), Lowest scaffold `>25%` **identical** (`3.89, 2.05, 2.13, 3.76 m`), Scaffolds `>25%` = `2–5`. Aging does **not** solve the clone-convergence problem; equilibrium actually tightens aspect-ratio CV!

### 2.3 Per-Seed Raw Breakdown

| Species | Seed (`drive`) | Height (m) | Width (m) | W/H | CoM Offset (m @ az) | Max Stem Lean (m) | Lowest Scaf `>25%` / `>15%` (m) | Scaf Count `>25%` / `>15%` | Leaves |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **oregon-white-oak** | 1 (`-0.24`) | 10.86 | 9.14 | 0.84 | 0.56 @ -65° | 0.74 | 3.89 / 3.36 | 6 / 8 | 22,978 |
| | 7 (`+0.69`) | **11.56** | 10.27 | 0.89 | 1.69 @ +6° | 0.27 | 2.05 / 2.05 | 5 / 6 | 28,697 |
| | 13 (`-0.03`) | 9.78 | 11.30 | 1.16 | 0.20 @ +149° | 0.30 | 2.13 / 2.13 | 5 / 12 | 31,630 |
| | 42 (`-0.85`) | **9.22** | 9.73 | 1.05 | 0.36 @ +45° | 1.19 | 3.76 / 2.16 | 6 / 13 | 24,599 |
| **european-beech** | 1 (`-0.24`) | 12.45 | 13.81 | 1.11 | 0.12 @ -102° | 0.66 | 0.87 / 0.87 | 8 / 20 | 64,641 |
| | 7 (`+0.69`) | **13.68** | 15.58 | 1.14 | 0.16 @ +20° | 0.16 | 1.26 / 0.90 | 5 / 21 | 56,804 |
| | 13 (`-0.03`) | 11.94 | 12.75 | 1.07 | 0.17 @ -109° | 0.25 | 1.22 / 0.61 | 7 / 20 | 55,626 |
| | 42 (`-0.85`) | **10.36** | 12.41 | 1.20 | 0.22 @ +175° | 0.28 | 1.66 / 1.26 | 5 / 16 | 55,889 |
| **silver-birch** | 1 (`-0.24`) | 17.91 | 11.80 | 0.66 | 0.18 @ +80° | 0.44 | 1.30 / 1.30 | 1 / 20 | 37,046 |
| | 7 (`+0.69`) | **20.81** | 10.55 | 0.51 | 0.31 @ +8° | 0.61 | — / 1.47 | 0 / 22 | 32,271 |
| | 13 (`-0.03`) | 18.49 | 11.27 | 0.61 | 0.14 @ -178° | 0.22 | 2.26 / 1.82 | 1 / 20 | 34,562 |
| | 42 (`-0.85`) | **15.88** | 13.16 | 0.83 | 0.11 @ +76° | 0.19 | 1.89 / 1.89 | 2 / 18 | 37,288 |
| **japanese-maple** | 1 (`-0.24`) | 5.80 | 8.18 | 1.41 | 0.28 @ +86° | 0.62 | 0.76 / 0.76 | 8 / 10 | 34,375 |
| | 7 (`+0.69`) | 5.69 | 8.55 | 1.50 | 0.17 @ -103° | 0.52 | 0.77 / 0.77 | 10 / 13 | 33,067 |
| | 13 (`-0.03`) | 5.50 | 6.96 | 1.27 | 0.86 @ -59° | 0.20 | 0.61 / 0.61 | 7 / 15 | 24,437 |
| | 42 (`-0.85`) | **5.35** | 7.50 | 1.40 | 0.28 @ -113° | 0.62 | 1.29 / 1.03 | 7 / 11 | 27,250 |
| **norway-spruce** | 1 (`-0.24`) | 13.50 | 8.71 | 0.64 | 0.20 @ +122° | 0.13 | — / 1.26 | 0 / 33 | 44,444 |
| | 7 (`+0.69`) | **14.95** | 8.82 | 0.59 | 0.10 @ -105° | 0.13 | — / 1.30 | 0 / 20 | 35,483 |
| | 13 (`-0.03`) | 13.55 | 8.71 | 0.64 | 0.03 @ +154° | 0.12 | — / 1.21 | 0 / 27 | 42,412 |
| | 42 (`-0.85`) | **12.51** | 8.99 | 0.72 | 0.11 @ -15° | 0.06 | — / 1.45 | 0 / 30 | 45,625 |

### 2.4 Visual Inspection Findings (All 10 4-Seed Strips Inspected)
- **`norway-spruce` (`whole` & `bare` strips):** Visually unmistakable clones—four identical symmetric cones of identical 8.8 m width with laser-straight vertical trunks, uniform whorl spacing, and zero crown gaps or asymmetry. Macro-Env IoU `0.797`.
- **`silver-birch` (`whole` & `bare` strips):** All four read as identical straight white telephone poles clothed in symmetric feathery skirts. Zero twin-stem or gracefully sweeping individuals; only height/spread slides monotonically with `drive` (`r = +0.986`). Macro-Env IoU `0.603`.
- **`european-beech` (`whole` & `bare` strips):** All four share the exact same pointed-spire pyramidal silhouette with symmetric radiating horizontal-to-ascending tiers from ~1 m up. No seed ever transitions into a broad rounded multi-leader dome or leans asymmetrically. Macro-Env IoU `0.594`.
- **`japanese-maple` (`whole` & `bare` strips):** Best internal scaffold variety (seed 1 twin-stemmed from base, seed 13 lopsided/tiered, seed 42 clean Y-fork), proving that high `sympodial_abort` + high `wander` genuinely works—yet the outer envelope is still capped to a nearly fixed 5.6 m height (`CV = 3.1%`), making a grove look manicured to one height. Macro-Env IoU `0.598`.
- **`oregon-white-oak` (`whole` & `bare` strips):** Best overall macro diversity of the 5 (seed 7 tall/lopsided vs seed 13 broad vase vs seed 42 leaning/compact vs seed 1 high-boled), yet the bare strip exposes a telltale shared artifact: every oak starts as a straight vertical post up to 2.0+ m before forking, and age-80 equilibrium pulls aspect CV back down to 6.9%. Macro-Env IoU `0.515`.

---

## Part 3 — Concrete Botanical-Cause Recommendations (Ranked by Visual Impact / LOC)

Every proposal below adheres strictly to Telperion's principles:
- **Real developmental / ecological causes only** (zero artist-hack randomizer sliders, zero post-hoc mesh distortion, zero species branches).
- **100% fixed-seed parameter-walk continuity** (zero pops on fixed-seed walks: all stochastic draws are keyed on `(seed, lineage_key, year)` and act smoothly on continuous trait values).
- **Botanical & mechanical soundness** (bounded intraspecific physiological ranges; pipe model & cantilever stress solver remain exact).

### Rank #1 — Multi-Axis Genetic & Microsite Phenotypic Plasticity (~30 LOC)
- **Files / Functions:** `crates/telperion-core/src/pipeline/grow/engine.rs` (`GrowthSession::begin`, lines 68–76)
- **Botanical Cause:** Intraspecific genetic variation and root-zone microsite fertility/moisture cause same-species, same-age individuals to vary across multiple *independent* physiological axes (overall growth vigor, apical-vs-lateral balance, branch density/angle habit, and crown-clearance timing)—not a single 1D `apical_control` slider.
- **Concrete Mechanism:** Replace the single `drive` tweak with 4–5 **orthogonal, zero-mean, smoothly bounded** seedling draws from `key_mix(seed, 0, TAG_GENOTYPE, axis)` (all strictly continuous functions of the input `Traits`, dormant where a trait is zero):
  1. **Vigor / site fertility (`axis 0`):** scale `shoot_max_m` and `height_scale` by `exp(0.14 * z0)` (roughly `±14%` bounded), weakly coupled (`±5%`) to `p_max`—breaking identical heights on `japanese-maple` (`CV 3.1%`) and identical widths on `norway-spruce` (`CV 1.3%`).
  2. **Apical dominance plasticity (`axis 1`):** widen the existing `apical_control` perturbation `~2×` (still strictly inside `[0.05, 0.99]`) AND couple `pa_step_branch` by `±12%`—decoupling slenderness from height.
  3. **Branching habit & posture (`axis 2`):** vary `branch_readiness` by `±18%`, `lateral_angle_target` / `lateral_pitch_hi` by `±0.12 rad`, and `insertion_rad` by `±0.10 rad` (attenuated gently where `branch_activity() -> 0`).
  4. **Crown-base / self-pruning plasticity (`axis 3`):** vary `crown_clear_frac` by `±22%` relative (dormant at `0.0`) so individuals in the same species naturally span lower-crowned vs higher-boled forms.
- **Expected Impact:** Breaks 1D collinearity (`r(drive, H)` drops from `0.92–0.99` to `< 0.55`); lifts Height CV to `12–16%` and Spruce Width CV from `1.3%` to `10–14%`; reduces Macro-Envelope IoU by **`-0.10` to `-0.15`** across all 5 species.

### Rank #2 — Microsite Directional Sky Asymmetry & Persistent Juvenile Trunk Sweep (~35 LOC)
- **Files / Functions:** `crates/telperion-core/src/pipeline/grow/light.rs` (`sky_directions` / `LightField`), `propose.rs` (`steer_dir`, lines 204–214), `sag.rs` (`apply_annual_creep` straightening, lines 387–410), `engine.rs` (`GrowthSession::begin`, lines 88–92)
- **Botanical Cause:** Wild trees grow in slightly asymmetric local light environments (slope aspect, nearby canopy gap, sun-path bias) and subtle prevailing wind/emergence tilt. Phototropism + carbon break-even naturally grow heavier boughs toward the brighter hemisphere and shed shaded limbs on the darker side, while early stem lean records permanently into lignified lower-bole wood.
- **Concrete Mechanism:**
  1. **Zero-sum microsite sky tilt (`light.rs` / `engine.rs`):** Draw a seed-keyed azimuth `phi_site` and modest directional amplitude `a_site ∈ [0.0, 0.16]` (attenuated by `0.5 + 0.5 * (1 - whorl_strength)` or kept universal so conifers respond subtly via `phototropism`). Modulate the non-zenith sky-ray weights by `1 + a_site * cos(az_ray - phi_site)` (renormalized to sum to `1.0`). Zero extra parameters needed; the existing Beer-Lambert light field and `p_mid > c_be_mid` physiology naturally generate 100% physically coherent crown asymmetry!
  2. **Persistent low-frequency stem sweep + realistic straightening (`engine.rs`, `propose.rs:208`, `sag.rs:391–399`):** Give the year-0 seedling a subtle emergence tilt (`2–6°`, scaled down slightly when `tropism` is high); lower `propose.rs:208`'s bend spatial frequency from `0.55` (11.4 m self-cancelling wave) to `~0.20` (31 m graceful sweep) and let `order == 0` lean scale with a small floor even when `wander_rad_per_m` is low; soften `sag.rs:398` reaction-wood straightening on lower bole wood (`0.16 -> ~0.07` or faster decay with radius `greenness`) so early bole sweep is preserved rather than ironed plumb.
- **Expected Impact:** Lifts crown CoM asymmetry from **1.2–1.6%** to realistic **6–12%** of crown width on Beech/Birch/Spruce/Oak; lifts trunk sweep from `0.1–0.3 m` to organic `0.3–1.4 m`; reduces Macro-Envelope IoU by another **`-0.08` to `-0.14`**.

### Rank #3 — Real Stochastic Early Bud-Fate & Competitive Primary-Limb Races (~40 LOC)
- **Files / Functions:** `crates/telperion-core/src/pipeline/grow/sinks.rs` (`L106–118`), `propose.rs` (`L465–505`), `arena.rs` (`Segment::extension`, `L63–67`)
- **Botanical Cause:** An individual tree's unforgettable silhouette comes from early developmental competition—which lateral buds break vigorously vs stay suppressed, whether a low primary limb wins enough light to become a codominant twin trunk, and asymmetric gaps in annual whorls.
- **Concrete Mechanism:**
  1. **Remove the hard `z = 2.0 m` sympodial gate (`sinks.rs:107`):** Replace `(tip[2] - 2.0) / (abort_min_h - 1.0)` with a continuous ramp starting near ground collar (e.g., `smoothstep(0.25, abort_min_h, tip[2])`, modulated by a seed's early-fork propensity and `1 - crown_clear_frac`), directly honoring Telperion's continuous codominant branching architecture (15 Dec 2026) so low forks (`0.8–2.0 m`) can emerge organically on decurrent and opportunistic species without any stem counter.
  2. **Fix vanishing `drive` vigor at low PA (`arena.rs:66`):** Replace `v + 0.40 * drive * v * (1 - v)` (which is **zero** at `pa = 0`) with a multiplicative vigor modulation `v * (1.0 + 0.28 * drive * (0.35 + 0.65 * (1.0 - v)))` (clamped smoothly `> 0`) so young primary limbs (`order == 1`, low PA) actually race each other for dominance, letting 2–4 winner boughs claim the crown while weaker neighbors stay subordinate.
  3. **Widen lateral bud vigor & stochastic whorl irregularity (`propose.rs:465–500`):** Expand lateral initial length variation from `[0.76, 1.24]` to a wider asymmetric distribution (e.g., `[0.45, 1.45]` via smooth power curve on `strength`) and add per-bud keyed dormancy/suppression attenuation inside `bud` so conifer whorls naturally vary from 3–6 uneven limbs with realistic gaps instead of clockwork 5-spoke wheels.
- **Expected Impact:** Cuts Bare Silhouette IoU by **`-0.08` to `-0.15`**; doubles scaffold-count spread and lowest-scaffold height diversity; breaks identical spruce whorl regularity and birch/beech single-pole uniformity while keeping fixed-seed walks strictly smooth.

### Rank #4 — Inter-Annual Growing-Season Fluctuation (Good/Bad Year Modulator, ~18 LOC)
- **Files / Functions:** `crates/telperion-core/src/pipeline/grow/engine.rs` (`step_year`), `sinks.rs` (`L103`)
- **Botanical Cause:** Real trees grow through varying weather years (wet spring surges, dry summer checks), leaving irregular vertical spacing between annual whorls and branch tiers—a primary visual cue that separates real spruces, pines, and birches from procedural rulers.
- **Concrete Mechanism:** Compute a smooth, zero-mean, AR(1)-correlated annual growth-year multiplier `yr_mod(root, year) ∈ [0.78, 1.22]` (normalized so the multi-year geometric mean stays `≈ 1.0`, preserving mean mature height) modulating annual `l_cap` / flush vigor. Because `yr_mod` depends only on `(root, year)`, fixed-seed parameter walks remain **100% continuous**.
- **Expected Impact:** Eliminates ruler-even vertical tier/whorl spacing on `norway-spruce`, `silver-birch`, and `european-beech`; adds organic vertical rhythm and irregular crown taper profiles.

### Rank #5 — Rare Developmental Terminal Setback / Bud Hesitation (~20 LOC)
- **Files / Functions:** `crates/telperion-core/src/pipeline/grow/sinks.rs` (`L103–118`), `propose.rs` (`L356–449`)
- **Botanical Cause:** Frost, birds, wind, or browsing occasionally check a terminal leader bud even on excurrent species (causing subtle bayonet crooks, slight upper-crown forks, or leader handover on ~15–25% of mature spruces and birches).
- **Concrete Mechanism:** Add a smooth, rare keyed terminal-flush check factor `check(s.key, year)` (1.0 on ~95% of flushes, smoothly dipping to `0.25–0.55` on ~5% of flushes on non-zero `branch_activity()` trees). When a leader checks for one year, its upper lateral(s) catch up via the existing light + pipe model—creating natural slight bayonet kinks or occasional twin tops with zero hard discontinuous kills!
- **Expected Impact:** Removes the "100% identical laser-needle spire" artifact on `norway-spruce` and `silver-birch`, delivering realistic wild-forest silhouettes.

### Projected Combined Impact (All 5 Levers Active)

| Species | Current Macro-Env IoU (`Whole`) | Target Macro-Env IoU (`Whole`) | Current Height / Width CV (N=16) | Projected Height / Width CV | Current CoM Asymmetry | Projected CoM Asymmetry |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **norway-spruce** | **0.797** | `0.52 – 0.60` | `7.9% / 2.1%` | `13–17% / 10–14%` | `1.2%` | `5 – 9%` |
| **silver-birch** | **0.603** | `0.38 – 0.46` | `11.8% / 8.8%` | `14–18% / 12–16%` | `1.6%` | `6 – 11%` |
| **japanese-maple** | **0.598** | `0.40 – 0.48` | `4.0% / 6.2%` | `11–15% / 11–15%` | `5.1%` | `8 – 13%` |
| **european-beech** | **0.594** | `0.38 – 0.46` | `8.1% / 9.4%` | `13–17% / 13–17%` | `1.2%` | `7 – 12%` |
| **oregon-white-oak** | **0.515** | `0.35 – 0.43` | `6.1% / 10.9%` | `12–16% / 13–18%` | `6.9%` | `9 – 15%` |

---

## Artifacts Produced

All evidence is saved in `/tmp/telperion-gallery/seed-diversity-audit/`:
- **Written Audit:** `AUDIT.md`
- **Raw Quantitative Data (20 gallery trees + 80 N=16 population trees + 4 age-80 oaks + 30 pairwise IoUs):** `metrics.json`
- **40 `1024×1024` RTX 3080 Stills:** `<species>-s{1,7,13,42}-{whole,bare}.png` for all 5 species
- **10 Side-by-Side 4-Seed Comparison Strips:** `<species>-seeds-{whole,bare}-strip.png` for all 5 species
