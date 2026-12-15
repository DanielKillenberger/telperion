# Oregon White Oak Botanical Crown Silhouette — Evidence & Results

- **Spec:** `.flow/specs/oak-crown-botanical-silhouette.md`
- **Base commit:** `b722185ae204458425bdaefdd0e788a8e26791f7` (`origin/master`, post PR #238 `decurrent-crown-apical-relax`)
- **Preset modified:** `crates/telperion-core/presets/oregon-white-oak.values` (34 total rows vs `b722185ae`: 29 `/traits/form/*` rows — 22 modified, 7 added [`boughUpturn`, `twigRadialScale`, `limbLift`, `apicalRelax`, `apicalRelaxHeightM`, `sympodialOrderDecay`, `crownClearStrength`] — plus 5 modified `/canopy/*` rows; 0 `/element/*` rows and 0 `/traits/wood/*` physiology rows modified; 0 generator or renderer production code changes)
- **Full-resolution gallery:** `/tmp/telperion-gallery/oak-crown-botanical-silhouette/{before,after}/` (1024×1024 PNGs, 4× MSAA on NVIDIA GeForce RTX 3080)

## Visual Comparison Contact Sheets

- [Age 40 (`seed 42`) Before vs After](age40-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 7`) Before vs After](age40-s7-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 13`) Before vs After](age40-s13-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 42`) Before vs After](age80-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 7`) Before vs After](age80-s7-compare.jpg) (Whole, Clay, Bare)

All 38 rendered full-resolution 1024×1024 PNGs (19 before, 19 after) and all 5 contact sheets were directly visually inspected via `read_file` alongside `.flow/references/oak-quercus-robur/` (`S1-robur-field-november.jpg`, `S1-robur-old-open-winter.jpg`, `S2-garryana-wheatfield-leaf.jpg`, `S2-robur-rapeseed-leaf.jpg`, `S3-garryana-tortuous-limbs.jpg`, `S5-garryana-leaf-rosettes.jpg`).

### Visual Findings

1. **Clay silhouette & bilateral crown balance (monochrome, zero textures):** Replaces the pointed conifer-like outline and ground-dragging horizontal stick limbs across all five specimens (`Age 40 s42/s7/s13`, `Age 80 s42/s7`) with an upright, bilaterally balanced, broad-domed, multi-lobed spreading white oak silhouette. Upper-two-thirds Clay crown balance relative to the lower trunk center is strictly `<= 64.9%` on the heavier side across all 5 specimens (`61.6% / 38.4%` on `age40-s42` vs `60.1% / 39.9%` baseline and vs `91.5% / 8.5%` in earlier low-tropism `iter 596`; `52.4% / 47.6%` on `age80-s42`; `50.7% / 49.3%` on `age40-s13`; `59.7% / 40.3%` on `age80-s7`; `64.9% / 35.1%` on `age40-s7`). Upper-crown breadth (`crown_profile[7..8]`) rises sharply across every specimen (`+93%` at band 8 on `40s42`, `3.13×` on `40s7`, `1.85×` on `40s13`, `2.94×` on `80s42`, and `0.60 -> 0.89` on `80s7`), and Clay crown ellipse optical fill increases across every single specimen (`21.1% -> 44.5%` [`2.11×`] on `40s7`, `33.2% -> 54.0%` [`1.63×`] on `80s7`, `39.3% -> 49.5%` [`1.26×`] on `40s13`, `55.7% -> 59.0%` [`+3.3 pp`] on `80s42`, `47.2% -> 50.6%` [`+3.4 pp`] on `40s42`) while preserving authentic negative-space sky windows between major limb lobes.
2. **Bare crown architecture & observed `seed 7` generator ceiling:** Eliminates the pointed conifer apex and ground-level solitary sticks across all five specimens, establishing a clean, stout, upright lower bole (`crown_base_m / height_m = 24.13–29.73%` at Age 40, `30.34–30.98%` at Age 80 — all strictly inside `20–34%` unrounded, up from `3.2–10.3%` baseline) and `W/H` strictly inside the original `0.90–1.41` band (`0.9323–1.2978` unrounded). Restoring natural trunk restoring force (`tropism = 0.46`, `tropismHi = 0.16`, `phototropism = 0.25`) and moderate organic tortuosity (`wanderRadPerM = 0.34`, `wanderHi = 0.96`) paired with sweeping upturned boughs (`boughUpturn = 0.4`, `lateralPitchHi = 0.48`, `limbLift = 0.06`) eliminates `age40-s42`'s sharp leftward trunk kink and reduces and better integrates `age80-s7`'s extended lower-right scaffold, yielding muscular bilateral scaffolds on `age40-s42`, `age40-s13`, `age80-s42`, and `age80-s7`. On `age40-s7` and `age80-s7`, Bare view still retains a residual `order == 0` central axis extending toward the apex — a confirmed generator limitation in `propose.rs:353–435` and `trait_curves.rs:180–192` (detailed below), deferred to a future generator spec rather than editing forbidden production code in this preset PR.
3. **Whole Daylight & Close-up rosette clustering:** Forked, gently arched outer twigs (`twigReachM = 0.92`, `twigRadialScale = 0.7`, `twigPlagiotropy = 0.62`, `twigDroopHi = 0.28`, `twigForkProb = 0.98`) clothed with deeply 5-lobed mature *Quercus garryana* blades (`99.3–99.4 mm × 74.5–74.6 mm` median, squarely inside FNA's `25–120(-140) mm`; `/canopy/size = 1.32`, `/canopy/scatter = 68.0`, `/canopy/upward = 0.14`, `/canopy/shootRadius = 0.014`, keeping baseline `/element/lobeDepth = 0.7` so all 5 oak SDF lobes remain crisply resolved) cluster into rich, volumetric, sun-dappled oak crown lobes over dark-barked gnarled limbs.

## Root-Cause Parameter Changes (`oregon-white-oak.values`)

| Parameter(s) | Before (`b722185ae`) | After (`iter 796`) | Botanical / Structural Mechanism |
|---|---:|---:|---|
| `/traits/form/apicalRelax` / `apicalRelaxHeightM` | `0.0` / `0.0` | `1.0` / `14.5` | PR #238 wire 463: relaxes central pole dominance into a broad decurrent dome while preserving full Age 80 stature (`14.50 m` wood / `14.297 m` skeleton at `s42`, inside `[14.175, 17.325] m`) |
| `/traits/form/sympodialAbort` / `sympodialOrderDecay` | `0.18` / `0.0` | `0.36` / `0.95` | PR #238 wire 464: triggers asymmetric sympodial relay forks along the trunk while scaling base relay probability by `0.05` at `order == 1` (`<= 1.80%` absolute at `sympodialAbort = 0.36`) and `0.05^(order^2)` at `order >= 2` as `iter 796`'s selected stature/`W/H`/bole compromise |
| `/traits/form/crownClearFrac` / `crownClearStrength` | `0.19` / `0.0` | `0.42` / `12.0` | PR #238 wire 465: cleanly self-prunes ground-grazing lower limbs to establish a stout `24.13–30.98%` clear oak bole across every seed and age |
| `/traits/form/heightScale` / `shootMaxM` / `paAgingRate` | `36.2` / `0.5` / `0.0047` | `200.0` / `1.2` / `0.004` | Maintains hydraulic conductance and shoot vigor under strong decurrent branching while preserving vigorous early lateral branching by year 8 so open-grown stature and biomechanical growth checks hold |
| `/traits/form/apicalControl` / `branchReadiness` / `paStepBranch` | `0.53` / `1.18` / `0.315` | `0.35` / `1.72` / `0.25` | Shifts allocation from pole dominance to vigorous multi-scaffold lateral emergence and dense secondary/tertiary crown ramification |
| `/traits/form/tropism` / `tropismHi` / `phototropism` | `0.48` / `0.15` / `0.26` | `0.46` / `0.16` / `0.25` | Preserves upright natural trunk restoring force so `age40-s42` stays upright and bilaterally balanced (`61.6% / 38.4%`) with zero sharp kink |
| `/traits/form/wanderRadPerM` / `wanderHi` | `0.32` / `0.88` | `0.34` / `0.96` | Adds subtle organic trunk movement (`0.34`) and gnarled outer bough tortuosity (`0.96`) without inducing lopsided trunk kinks |
| `/traits/form/insertionRad` / `insertionPaSlope` / `lateralAngleTarget` / `lateralPitchHi` | `0.76` / `0.14` / `0.66` / `0.1` | `0.94` / `0.45` / `0.44` / `0.48` | Decouples broad Age 40 primary emergence (`0.44`) from sweeping ascending mature outer boughs (`0.48`) so all 5 specimens sit cleanly inside `0.93–1.30` `W/H` |
| `/traits/form/boughUpturn` / `limbLift` / `acrotonyStart` | `0.0` / `0.0` / `0.52` | `0.4` / `0.06` / `0.54` | Sweeps wide outer scaffolds gracefully upward into a balanced rounded oak dome (eliminating sparse flat lateral sticks) while keeping baseline `fineShootLeafM2 = 0.045` untouched |
| `/traits/form/twigDroopHi` / `twigReachM` / `twigRadialScale` / `twigPlagiotropy` / `twigForkProb` | `0.24` / `0.78` / `0.0` / `0.34` / `0.9` | `0.28` / `0.92` / `0.7` / `0.62` / `0.98` | Extends forked, horizontally layered outer twigs across the crown perimeter into lush multi-lobed oak pads |
| `/canopy/size` / `scatter` / `sizeVariation` / `upward` / `shootRadius` | `0.725` / `30.0` / `0.2` / `0.0` / `0.007` | `1.32` / `68.0` / `0.24` / `0.14` / `0.014` | Presents full mature *Q. garryana* blades (`99.3–99.4 mm` median, inside FNA `25–120(-140) mm`) in volumetric 3D rosettes while keeping baseline `/element/lobeDepth = 0.7` for crisp 5-lobe SDF separation |

## Complete Before vs After Measurement Matrix (All 5 Specimens)

Every metric was measured on `b722185ae` baseline (`Before`) and the tuned preset (`After`, `iter 796` / `v2-80` `iter 789`) using identical binaries (`tune`, `generation_stages` via `os.wait4` peak RSS, row-wise background-subtracted 256×256 Clay crown ellipse fill & upper-2/3 bilateral L/R balance excluding the scale figure, and `headless` 1024×1024 4× MSAA on NVIDIA GeForce RTX 3080):

| Metric | Age 40 `s42` (Before -> After) | Age 40 `s7` (Before -> After) | Age 40 `s13` (Before -> After) | Age 80 `s42` (Before -> After) | Age 80 `s7` (Before -> After) |
|---|---:|---:|---:|---:|---:|
| Wood height (`m`) | `10.33 -> 9.24` | `17.89 -> 11.46` | `12.47 -> 9.70` | `15.13 -> 14.50` | `21.53 -> 17.94` |
| Total height (`m`) | `10.35 -> 9.29` | `17.92 -> 11.55` | `12.53 -> 9.75` | `15.18 -> 14.56` | `21.53 -> 18.01` |
| Crown width (`m`) | `10.25 -> 10.15` | `17.60 -> 10.77` | `11.75 -> 11.78` | `17.71 -> 18.89` | `31.31 -> 22.60` |
| Crown width / height (`W/H`) | `0.990 -> 1.093` (`1.0928`) | `0.982 -> 0.932` (`0.9323`) | `0.938 -> 1.209` (`1.2085`) | `1.167 -> 1.298` (`1.2978`) | `1.454 -> 1.255` (`1.2550`) |
| DBH (`cm`) | `40.6 -> 35.6` | `44.4 -> 37.9` | `39.4 -> 40.3` | `87.7 -> 82.6` | `93.2 -> 86.5` |
| Clear bole (`m` / `% height`) | `1.06 (10.3%) -> 2.47 (26.60%)` | `0.68 (3.8%) -> 3.44 (29.73%)` | `0.40 (3.2%) -> 2.35 (24.13%)` | `0.97 (6.4%) -> 4.51 (30.98%)` | `0.70 (3.2%) -> 5.46 (30.34%)` |
| Crown profile `[5,6,7,8,9]` | `[.82,.84,.76,.45,.30] -> [.77,.98,1.05,.87,.33]` | `[.59,.30,.33,.23,.14] -> [.91,.80,.83,.72,.35]` | `[.79,.83,.58,.46,.16] -> [1.06,1.13,1.08,.85,.32]` | `[1.04,.88,.67,.31,.20] -> [1.18,1.27,1.22,.91,.40]` | `[.87,.74,.72,.60,.60] -> [1.25,1.16,1.05,.89,.40]` |
| Clay crown ellipse fill (%) | `47.2% -> 50.6%` (`+3.4 pp`) | `21.1% -> 44.5%` (`2.11×`) | `39.3% -> 49.5%` (`1.26×`) | `55.7% -> 59.0%` (`+3.3 pp`) | `33.2% -> 54.0%` (`1.63×`) |
| Upper-2/3 Clay L / R balance (%) | `60.1/39.9 -> 61.6/38.4` | `43.6/56.4 -> 64.9/35.1` | `53.4/46.6 -> 50.7/49.3` | `48.6/51.4 -> 52.4/47.6` | `30.0/70.0 -> 59.7/40.3` |
| Foliage spray instances | `30,711 -> 24,599` | `48,190 -> 28,697` | `31,052 -> 31,630` | `116,994 -> 108,911` | `158,940 -> 130,646` |
| Leaf area (`m²`) | `182.9 -> 146.6` | `287.1 -> 171.0` | `185.0 -> 188.5` | `697.4 -> 649.4` | `947.6 -> 779.0` |
| Wood vertices | `212,666 -> 152,500` (`-28%`) | `211,466 -> 160,542` (`-24%`) | `198,050 -> 194,786` (`-2%`) | `1,034,272 -> 790,935` (`-24%`) | `1,088,516 -> 845,587` (`-22%`) |
| Wood triangles | `387,348 -> 277,996` | `385,204 -> 292,044` | `360,408 -> 354,220` | `1,882,288 -> 1,438,670` | `1,985,560 -> 1,539,678` |
| Warm build time (`ms`) | `62.6 -> 35.2` (`-44%`) | `76.9 -> 38.6` (`-50%`) | `57.9 -> 45.5` (`-21%`) | `361.1 -> 242.1` (`-33%`) | `517.5 -> 265.5` (`-49%`) |
| Peak process RSS (`MB`) | `33.4 -> 27.7` (`-17%`) | `35.9 -> 27.1` (`-25%`) | `34.3 -> 34.2` (`-0%`) | `156.6 -> 132.9` (`-15%`) | `177.3 -> 149.5` (`-16%`) |
| RTX 3080 veg / total p50 (`ms`) | `1.22 / 2.07 -> 1.10 / 1.96` | `0.91 / 1.63 -> 1.07 / 1.95` | `1.02 / 1.80 -> 1.21 / 2.13` | `1.97 / 3.47 -> 1.59 / 2.86` | `1.43 / 2.48 -> 1.66 / 2.70` |
| Leaf blade median `L × W` (`mm`) | `99.2 × 74.4 -> 99.3 × 74.5` | `99.3 × 74.5 -> 99.4 × 74.5` | `99.3 × 74.5 -> 99.3 × 74.5` | `99.4 × 74.6 -> 99.4 × 74.5` | `99.5 × 74.6 -> 99.4 × 74.6` |

## Botanical & Regression Checks

- `pipeline::grow::tests::old_tree::broadleaf_and_synthetic_crowns`: **PASSES UNTOUCHED** (`OregonWhiteOak 80: (14.297, 12.938, 35.104, 0, 42, 0, 1.200)`, lowest primary surface `5.00 m`, inside `[14.175, 17.325] m`).
- `crates/telperion-core --lib`: **608 passed, 0 failed** (including `crown_tests` 6/6, `roots_tests`, `suite::sweep`, `wind::physical_tests` 8/8, `wind::contact::tests` 8/8, `incremental_growth_session_and_within_year_unfolding`).
- `crates/telperion-core --no-default-features --lib`: **169 passed, 0 failed**.
- `crates/telperion-core/tests/preset_values.rs`: **5/5 PASS** (canonical writer round-trip verified).
- `crates/telperion-core/tests/catalogue_identity.rs`: **8/8 PASS**.
- `crates/telperion-core/tests/generation_limit_guard.rs`: **2/2 PASS**.
- `crates/telperion-render` `compile_size`: **2/2 PASS**.
- `crates/telperion-ffi` Rust tests (`7/7`) + C++17 `ffi_smoke` (`6/6`, Stage 3 age-28 felled oak `ground_bend=24.47 vs 3.47 deg`, `impact_whip=10.21 vs 4.56 deg`, rebounded to `6.27 deg`, zero threshold changes): **PASS**.
- `npm run build && node scripts/artifact-budgets.mjs && npx vitest run tests/parity.test.ts` (12/12): **PASS**.
- Zero `/element/*` and zero `/traits/wood/*` physiology rows changed.

## Preset-Only Structural Ceiling & Deferred Generator Follow-Up

Across preset-only iterations on `b722185ae`, preset-only tuning reached a confirmed generator ceiling on `seed 7` Bare geometry:

1. **Asymmetric `order == 0` relay continuation (`crates/telperion-core/src/pipeline/grow/propose.rs:353–435`):** When `sympodialAbort` fires on the trunk, `cont_tip` always remains `order == 0` (`is_stem == true`, `share == 1.0`, full `length == l_new`), deflected only by `share * mc.relay_dom_angle_frac * ins` (`relay_dom_angle_frac = 0.34`), while the sister (`order == 1`) is shorter (`length = share * l_new`) and wider (`relay_sis_angle_frac = 0.74`). Because `order == 0` never terminates into symmetric co-dominant `order == 1` boughs, seeds whose `wanderRadPerM` random walk oscillates near vertical (`seed 7`) retain a visible central axis in Bare view (and aggressive low-tropism / high-wander attempts to break it caused `age40-s42` to kink leftward, caught and fixed after Visual QA).
2. **Stature/`W/H`/bole coupling with `order == 1` bifurcation (`crates/telperion-core/src/pipeline/grow/trait_curves.rs:180–192`):** Earlier reviewed configurations showed that lower `sympodialOrderDecay` values can still clear the untouched `old_tree::broadleaf_and_synthetic_crowns` height floor (`0.80 -> 14.340 m`, `0.92 -> 14.725 m`, `0.95 -> 14.297 m` skeleton at Age 80 `s42`), but `iter 796` selected `sympodialOrderDecay = 0.95` as the joint compromise that simultaneously keeps all five specimens inside unrounded `W/H` (`0.9323–1.2978`), clear bole (`24.13–30.98%`), bilateral crown symmetry (`<= 64.9%`), Age 80 `s42` stature (`>= 14.175 m`), and every core/FFI biomechanical test green. At `0.95`, `trait_curves.rs:180–192` multiplies base relay probability by `(1 - 0.95)^(1^2) = 0.05` at `order == 1` — yielding an absolute `order == 1` relay probability of at most `0.36 × 0.05 = 1.80%` (and `<= 0.000225%` at `order == 2`).

**Decision (Parent Option A, confirmed by Astra 6.3 Visual QA):** Ship `iter 796` as the preset-only milestone (all 5 specimens upright and bilaterally balanced `50.7–64.9%`, including `61.6% / 38.4%` on `age40-s42` and `52.4% / 47.6%` on `age80-s42`, within unrounded `W/H` `0.9323–1.2978` and clear bole `24.13–30.98%`, `2.11×`/`1.63×` Clay fill on `seed 7` and `59.0%` on `80s42`, untouched `old_tree_tests` green, `21–50%` faster build time), decline the strict "zero central axis on `seed 7` Bare" clause of review finding S1 with this recorded root cause, and track symmetric decurrent `order == 0 ->` co-dominant crown forking plus decoupled `order == 1` bifurcation as a separate future generator spec.
