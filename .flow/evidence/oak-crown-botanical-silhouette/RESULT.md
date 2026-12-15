# Oregon White Oak Botanical Crown Silhouette — Evidence & Results

- **Spec:** `.flow/specs/oak-crown-botanical-silhouette.md`
- **Base commit:** `b722185ae204458425bdaefdd0e788a8e26791f7` (`origin/master`, post PR #238 `decurrent-crown-apical-relax`)
- **Preset modified:** `crates/telperion-core/presets/oregon-white-oak.values` (35 total rows vs `b722185ae`: 30 `/traits/form/*` rows — 23 modified, 7 added [`boughUpturn`, `twigRadialScale`, `limbLift`, `apicalRelax`, `apicalRelaxHeightM`, `sympodialOrderDecay`, `crownClearStrength`] — plus 5 modified `/canopy/*` rows; 0 `/element/*` rows and 0 `/traits/wood/*` physiology rows modified; 0 generator or renderer production code changes)
- **Full-resolution gallery:** `/tmp/telperion-gallery/oak-crown-botanical-silhouette/{before,after}/` (1024×1024 PNGs, 4× MSAA on NVIDIA GeForce RTX 3080)

## Visual Comparison Contact Sheets

- [Age 40 (`seed 42`) Before vs After](age40-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 7`) Before vs After](age40-s7-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 13`) Before vs After](age40-s13-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 42`) Before vs After](age80-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 7`) Before vs After](age80-s7-compare.jpg) (Whole, Clay, Bare)

All 38 rendered full-resolution 1024×1024 PNGs (19 before, 19 after) and all 5 contact sheets were directly visually inspected via `read_file` alongside `.flow/references/oak-quercus-robur/` (`S1-robur-field-november.jpg`, `S1-robur-old-open-winter.jpg`, `S2-garryana-wheatfield-leaf.jpg`, `S2-robur-rapeseed-leaf.jpg`, `S3-garryana-tortuous-limbs.jpg`, `S5-garryana-leaf-rosettes.jpg`).

### Visual Findings

1. **Clay silhouette (monochrome, zero textures):** Replaces the pointed conifer-like outline and ground-dragging horizontal stick limbs across all five specimens (`Age 40 s42/s7/s13`, `Age 80 s42/s7`) with a much fuller, broad-domed, multi-lobed spreading white oak silhouette. Upper-crown breadth (`crown_profile[7..8]`) rises sharply across every specimen (`+147%` at band 8 on `40s42`, `3.22×` on `40s7`, `2.28×` on `40s13`, `2.71×` on `80s42`, and `0.60 -> 0.81` on `80s7`), and apples-to-apples Clay crown ellipse optical fill jumps dramatically on previously stick-like `seed 7` (`20.3% -> 50.6%` [`2.50×`] at Age 40, `34.9% -> 53.4%` [`1.53×`] at Age 80) while preserving authentic negative-space sky windows between major limb lobes. On `age80-s7` Clay, the fuller upper dome still sits above a visually prominent, disproportionately long lower-right scaffold (see generator ceiling note below).
2. **Bare crown architecture & observed `seed 7` generator ceiling:** Eliminates the pointed conifer apex and ground-level solitary sticks across all five specimens, establishing a clean, stout lower bole (`crown_base_m / height_m = 21.32–29.49%` at Age 40, `29.06–30.75%` at Age 80 — all strictly inside `20–34%` unrounded, up from `3.2–10.3%` baseline) and `W/H` strictly inside the original `0.90–1.41` band (`0.9017–1.4081` unrounded). On `age40-s42`, `age40-s13`, and `age80-s42`, reducing `tropism` (`0.48 -> 0.03`) and `phototropism` (`0.26 -> 0.17`) while raising tortuosity (`wanderRadPerM = 1.08`, `wanderHi = 1.58`), `boughUpturn` (`0.14`), and `lateralPitchHi` (`0.08`) produces sinuous, upturned spreading oak scaffolds under a rounded dome. On `age40-s7` and `age80-s7`, the preset transforms the bare/clay silhouette from a narrow vertical pole into a broad `50.6%`/`53.4%` Clay dome with a clean `29.49%`/`30.75%` bole, **but Bare view still retains a winding residual `order == 0` central axis extending toward the apex (plus a long, sparsely bifurcated right-hand `order == 1` scaffold on `age80-s7`)**. This residual `seed 7` skeleton structure is a confirmed generator limitation in `propose.rs:353–435` and `trait_curves.rs:180–192` (detailed below), deferred to a future generator spec rather than editing forbidden production code in this preset PR.
3. **Whole Daylight & Close-up rosette clustering:** Forked, gently arched outer twigs (`twigReachM = 0.9`, `twigRadialScale = 0.7`, `twigPlagiotropy = 0.62`, `twigDroopHi = 0.28`, `twigForkProb = 0.98`) clothed with deeply 5-lobed mature *Quercus garryana* blades (`99.1–99.4 mm × 74.3–74.5 mm` median, squarely inside FNA's `25–120(-140) mm`; `/canopy/size = 1.32`, `/canopy/scatter = 68.0`, `/canopy/upward = 0.14`, `/canopy/shootRadius = 0.014`, keeping baseline `/element/lobeDepth = 0.7` so all 5 oak SDF lobes remain crisply resolved) cluster into rich, volumetric, sun-dappled oak crown lobes over dark-barked gnarled limbs.

## Root-Cause Parameter Changes (`oregon-white-oak.values`)

| Parameter(s) | Before (`b722185ae`) | After (`iter 596`) | Botanical / Structural Mechanism |
|---|---:|---:|---|
| `/traits/form/apicalRelax` / `apicalRelaxHeightM` | `0.0` / `0.0` | `1.0` / `12.6` | PR #238 wire 463: relaxes central pole dominance into a broad decurrent dome while preserving full Age 80 stature (`14.84 m` wood / `14.414 m` skeleton at `s42`, inside `[14.175, 17.325] m`) |
| `/traits/form/sympodialAbort` / `sympodialOrderDecay` | `0.18` / `0.0` | `0.55` / `0.95` | PR #238 wire 464: triggers asymmetric sympodial relay forks along the trunk while scaling base relay probability by `0.05` at `order == 1` (`<= 2.75%` absolute at `sympodialAbort = 0.55`) and `0.05^(order^2)` at `order >= 2` as `iter 596`'s selected stature/`W/H`/bole compromise |
| `/traits/form/crownClearFrac` / `crownClearStrength` | `0.19` / `0.0` | `0.42` / `12.0` | PR #238 wire 465: cleanly self-prunes ground-grazing lower limbs to establish a stout `21.32–30.75%` clear oak bole across every seed and age |
| `/traits/form/heightScale` / `shootMaxM` / `paAgingRate` | `36.2` / `0.5` / `0.0047` | `200.0` / `1.59` / `0.004` | Maintains hydraulic conductance and shoot vigor under strong decurrent branching so open-grown stature holds at Age 40 and Age 80 |
| `/traits/form/apicalControl` / `branchReadiness` / `paStepBranch` | `0.53` / `1.18` / `0.315` | `0.35` / `1.72` / `0.25` | Shifts allocation from pole dominance to vigorous multi-scaffold lateral emergence and dense secondary/tertiary crown ramification |
| `/traits/form/tropism` / `tropismHi` / `phototropism` | `0.48` / `0.15` / `0.26` | `0.03` / `0.05` / `0.17` | Weakens upward leader re-straightening so `wanderRadPerM` bends trunks off a rigid vertical pole (`seed 7` still keeps a winding `order == 0` axis in Bare due to `propose.rs:353–435`) |
| `/traits/form/wanderRadPerM` / `wanderHi` | `0.32` / `0.88` | `1.08` / `1.58` | Gives trunks natural curving white-oak movement (`1.08`) and outer boughs gnarled oak tortuosity (`1.58`, matching `S3`) |
| `/traits/form/insertionRad` / `insertionPaSlope` / `lateralAngleTarget` / `lateralPitchHi` | `0.76` / `0.14` / `0.66` / `0.1` | `0.94` / `0.45` / `0.48` / `0.08` | Decouples wide Age 40 young-scaffold emergence (`0.48`) from gently ascending mature outer boughs (`0.08`) so all 5 specimens sit inside `0.90–1.41` `W/H` |
| `/traits/form/boughUpturn` / `limbLift` / `acrotonyStart` / `fineShootLeafM2` | `0.0` / `0.0` / `0.52` / `0.045` | `0.14` / `0.08` / `0.54` / `0.036` | Curls wide outer scaffolds gracefully upward into a rounded oak dome (eliminating sparse flat lateral sticks) and balances outer foliar allocation |
| `/traits/form/twigDroopHi` / `twigReachM` / `twigRadialScale` / `twigPlagiotropy` / `twigForkProb` | `0.24` / `0.78` / `0.0` / `0.34` / `0.9` | `0.28` / `0.9` / `0.7` / `0.62` / `0.98` | Extends forked, horizontally layered outer twigs across the crown perimeter into lush multi-lobed oak pads |
| `/canopy/size` / `scatter` / `sizeVariation` / `upward` / `shootRadius` | `0.725` / `30.0` / `0.2` / `0.0` / `0.007` | `1.32` / `68.0` / `0.24` / `0.14` / `0.014` | Presents full mature *Q. garryana* blades (`99.1–99.4 mm` median, inside FNA `25–120(-140) mm`) in volumetric 3D rosettes while keeping baseline `/element/lobeDepth = 0.7` for crisp 5-lobe SDF separation |

## Complete Before vs After Measurement Matrix (All 5 Specimens)

Every metric was measured on `b722185ae` baseline (`Before`) and the tuned preset (`After`, `iter 596`) using identical binaries (`tune`, `generation_stages` via `os.wait4` peak RSS, pure-Python 256×256 Clay crown ellipse optical fill, and `headless` 1024×1024 4× MSAA on NVIDIA GeForce RTX 3080):

| Metric | Age 40 `s42` (Before -> After) | Age 40 `s7` (Before -> After) | Age 40 `s13` (Before -> After) | Age 80 `s42` (Before -> After) | Age 80 `s7` (Before -> After) |
|---|---:|---:|---:|---:|---:|
| Wood height (`m`) | `10.33 -> 8.70` | `17.89 -> 9.88` | `12.47 -> 9.84` | `15.13 -> 14.84` | `21.53 -> 16.60` |
| Total height (`m`) | `10.35 -> 8.73` | `17.92 -> 9.96` | `12.53 -> 9.87` | `15.18 -> 14.87` | `21.53 -> 16.66` |
| Crown width (`m`) | `10.25 -> 11.11` | `17.60 -> 8.98` | `11.75 -> 13.49` | `17.71 -> 20.94` | `31.31 -> 23.06` |
| Crown width / height (`W/H`) | `0.990 -> 1.273` (`1.2725`) | `0.982 -> 0.902` (`0.9017`) | `0.938 -> 1.367` (`1.3669`) | `1.167 -> 1.408` (`1.4081`) | `1.454 -> 1.384` (`1.3838`) |
| DBH (`cm`) | `40.6 -> 35.0` | `44.4 -> 30.1` | `39.4 -> 36.5` | `87.7 -> 82.7` | `93.2 -> 76.0` |
| Clear bole (`m` / `% height`) | `1.06 (10.3%) -> 2.14 (24.51%)` | `0.68 (3.8%) -> 2.94 (29.49%)` | `0.40 (3.2%) -> 2.10 (21.32%)` | `0.97 (6.4%) -> 4.32 (29.06%)` | `0.70 (3.2%) -> 5.12 (30.75%)` |
| Crown profile `[5,6,7,8,9]` | `[.82,.84,.76,.45,.30] -> [1.00,1.23,1.17,1.11,.53]` | `[.59,.30,.33,.23,.14] -> [.70,.75,.83,.74,.36]` | `[.79,.83,.58,.46,.16] -> [1.28,1.34,1.13,1.05,.46]` | `[1.04,.88,.67,.31,.20] -> [1.34,1.30,1.33,.84,.38]` | `[.87,.74,.72,.60,.60] -> [1.31,1.25,1.02,.81,.43]` |
| Clay crown ellipse fill (%) | `50.4% -> 50.5%` | `20.3% -> 50.6%` (`2.50×`) | `42.0% -> 50.0%` (`+8.0 pp`) | `57.6% -> 59.7%` (`+2.1 pp`) | `34.9% -> 53.4%` (`1.53×`) |
| Foliage spray instances | `30,711 -> 23,717` | `48,190 -> 17,303` | `31,052 -> 26,298` | `116,994 -> 106,674` | `158,940 -> 102,176` |
| Leaf area (`m²`) | `182.9 -> 141.4` | `287.1 -> 103.1` | `185.0 -> 156.8` | `697.4 -> 636.2` | `947.6 -> 609.4` |
| Wood vertices | `212,666 -> 168,688` (`-21%`) | `211,466 -> 111,678` (`-47%`) | `198,050 -> 168,986` (`-15%`) | `1,034,272 -> 866,952` (`-16%`) | `1,088,516 -> 804,529` (`-26%`) |
| Wood triangles | `387,348 -> 306,284` | `385,204 -> 203,400` | `360,408 -> 307,104` | `1,882,288 -> 1,576,368` | `1,985,560 -> 1,461,194` |
| Warm build time (`ms`) | `62.6 -> 34.8` (`-44%`) | `76.9 -> 26.1` (`-66%`) | `57.9 -> 39.3` (`-32%`) | `361.1 -> 235.0` (`-35%`) | `517.5 -> 259.1` (`-50%`) |
| Peak process RSS (`MB`) | `33.4 -> 27.7` (`-17%`) | `35.9 -> 19.4` (`-46%`) | `34.3 -> 27.6` (`-20%`) | `156.6 -> 141.6` (`-9.6%`) | `177.3 -> 141.1` (`-20%`) |
| RTX 3080 veg / total p50 (`ms`) | `1.22 / 2.07 -> 1.09 / 2.05` | `0.91 / 1.63 -> 0.87 / 1.71` | `1.02 / 1.80 -> 0.97 / 1.89` | `1.97 / 3.47 -> 1.77 / 3.38` | `1.43 / 2.48 -> 1.56 / 2.63` |
| Leaf blade median `L × W` (`mm`) | `99.2 × 74.4 -> 99.2 × 74.4` | `99.3 × 74.5 -> 99.1 × 74.3` | `99.3 × 74.5 -> 99.2 × 74.4` | `99.4 × 74.6 -> 99.4 × 74.5` | `99.5 × 74.6 -> 99.4 × 74.5` |

## Botanical & Regression Checks

- `pipeline::grow::tests::old_tree::broadleaf_and_synthetic_crowns`: **PASSES UNTOUCHED** (`OregonWhiteOak 80: (14.414, 13.436, 32.763, 0, 47, 0, 1.590)`, lowest primary surface `5.81 m`, inside `[14.175, 17.325] m`).
- `crates/telperion-core --lib`: **608 passed, 0 failed** (including `crown_tests` 6/6, `roots_tests`, `suite::sweep`, `wind::physical_tests` 8/8, `wind::contact::tests`, `incremental_growth_session_and_within_year_unfolding`).
- `crates/telperion-core --no-default-features --lib`: **169 passed, 0 failed**.
- `crates/telperion-core/tests/preset_values.rs`: **5/5 PASS** (canonical writer round-trip verified).
- `crates/telperion-core/tests/catalogue_identity.rs`: **8/8 PASS**.
- `crates/telperion-core/tests/generation_limit_guard.rs`: **2/2 PASS**.
- `crates/telperion-render` `compile_size`: **2/2 PASS**.
- `npm run build && node scripts/artifact-budgets.mjs && npx vitest run tests/parity.test.ts`: **PASS**.
- Zero `/traits/wood/*` physiology rows changed.

## Preset-Only Structural Ceiling & Deferred Generator Follow-Up

Across 601 `tune` iterations and 4 cross-family review rounds, preset-only tuning on `b722185ae` reached a confirmed generator ceiling on `seed 7` Bare geometry:

1. **Asymmetric `order == 0` relay continuation (`crates/telperion-core/src/pipeline/grow/propose.rs:353–435`):** When `sympodialAbort` fires on the trunk, `cont_tip` always remains `order == 0` (`is_stem == true`, `share == 1.0`, full `length == l_new`), deflected only by `share * mc.relay_dom_angle_frac * ins` (`relay_dom_angle_frac = 0.34`), while the sister (`order == 1`) is shorter (`length = share * l_new`) and wider (`relay_sis_angle_frac = 0.74`). Because `order == 0` never terminates into symmetric co-dominant `order == 1` boughs, seeds whose `wanderRadPerM` random walk oscillates near vertical (`seed 7`) retain a winding continuous central axis in Bare view even at `tropism = 0.03`, `phototropism = 0.17`, and `wanderRadPerM = 1.08`.
2. **Stature/`W/H`/bole coupling with `order == 1` bifurcation (`crates/telperion-core/src/pipeline/grow/trait_curves.rs:180–192`):** Earlier reviewed configurations showed that lower `sympodialOrderDecay` values can still clear the untouched `old_tree::broadleaf_and_synthetic_crowns` height floor (`0.80 -> 14.340 m`, `0.92 -> 14.725 m`, `0.95 -> 14.414 m` skeleton at Age 80 `s42`), but `iter 596` selected `sympodialOrderDecay = 0.95` as the joint compromise that simultaneously keeps all five specimens inside unrounded `W/H` (`0.90–1.41`), clear bole (`20–34%`), and Age 80 `s42` stature (`>= 14.175 m`). At `0.95`, `trait_curves.rs:180–192` multiplies base relay probability by `(1 - 0.95)^(1^2) = 0.05` at `order == 1` — yielding an absolute `order == 1` relay probability of at most `0.55 × 0.05 = 2.75%` (and `<= 0.000344%` at `order == 2`) — which leaves `age80-s7`'s long right-hand `order == 1` scaffold sparsely bifurcated. Sweeps on the `iter 596` neighborhood lowering `sympodialOrderDecay` into `0.65–0.78` or raising `sympodialAbort` into `0.72–0.92` failed one or more of those joint constraints (dropping `H80 s42` to `11.0–13.6 m`, pushing `80s42 W/H` to `1.50–1.62`, or dropping Age 40 clear bole to `10–15%`).

**Decision (Parent Option A):** Ship `iter 596` as the preset-only milestone (all 5 specimens within unrounded `W/H` `0.90–1.41` and clear bole `20–34%`, `2.50×`/`1.53×` Clay fill on `seed 7`, untouched `old_tree_tests` green, `32–66%` faster build time), decline the strict "zero central axis on `seed 7` Bare" clause of review finding S1 with this recorded root cause, and track symmetric decurrent `order == 0 ->` co-dominant crown forking plus decoupled `order == 1` bifurcation as a separate future generator spec.
