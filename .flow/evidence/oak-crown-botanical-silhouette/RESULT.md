# Oregon White Oak Botanical Crown Silhouette — Evidence & Results

- **Spec:** `.flow/specs/oak-crown-botanical-silhouette.md`
- **Base commit:** `b722185ae204458425bdaefdd0e788a8e26791f7` (`origin/master`, post PR #238 `decurrent-crown-apical-relax`)
- **Preset modified:** `crates/telperion-core/presets/oregon-white-oak.values` (33 total rows vs `b722185ae`: 27 `/traits/form/*` rows — 21 modified, 5 added [`limbLift`, `apicalRelax`, `apicalRelaxHeightM`, `sympodialOrderDecay`, `crownClearStrength`], 1 removed [`lateralAngleTarget` returning to its `0.68` default] — plus 5 modified `/canopy/*` rows and 1 modified `/element/lobeDepth` row; 0 `/traits/wood/*` physiology rows modified; 0 generator or renderer production code changes)
- **Full-resolution gallery:** `/tmp/telperion-gallery/oak-crown-botanical-silhouette/{before,after}/` (1024×1024 PNGs, 4× MSAA on NVIDIA GeForce RTX 3080)

## Visual Comparison Contact Sheets

- [Age 40 (`seed 42`) Before vs After](age40-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 7`) Before vs After](age40-s7-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 13`) Before vs After](age40-s13-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 42`) Before vs After](age80-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 7`) Before vs After](age80-s7-compare.jpg) (Whole, Clay, Bare)

All 38 rendered full-resolution 1024×1024 PNGs (19 before, 19 after) and all 5 contact sheets were directly visually inspected via `read_file` alongside `.flow/references/oak-quercus-robur/` (`S1-robur-field-november.jpg`, `S1-robur-old-open-winter.jpg`, `S2-garryana-wheatfield-leaf.jpg`, `S2-robur-rapeseed-leaf.jpg`, `S3-garryana-tortuous-limbs.jpg`, `S5-garryana-leaf-rosettes.jpg`).

### Visual Findings

1. **Clay silhouette (monochrome, zero textures):** Replaces the pointed conifer-like flagpole outline and ground-dragging horizontal stick limbs across ALL FIVE specimens (`Age 40 s42/s7/s13`, `Age 80 s42/s7`) with a broad-domed, multi-lobed spreading white oak silhouette. Upper-crown breadth (`crown_profile[7..8]`) rises sharply across every specimen (`+124%` at band 8 on `40s42`, `3.09×` on `40s7`, `+74%` on `40s13`, `2.48×` on `80s42`, and `0.60 -> 0.73` on `80s7`), and apples-to-apples Clay crown ellipse optical fill increases across every single specimen — most dramatically on previously stick-like `seed 7` (`20.3% -> 43.6%` [`2.15×`] at Age 40, `34.9% -> 51.7%` [`1.48×`] at Age 80) — while preserving authentic negative-space sky windows between major limb lobes.
2. **Bare decurrent oak architecture:** Eliminates the continuous central leader flagpole, pointed apex, and ground-level solitary sticks across all five specimens, including `age40-s7` and `age80-s7`. Every specimen develops a clean, stout lower bole (`crown_base_m / height_m = 20.88–29.18%` at Age 40, `30.29–30.69%` at Age 80 — all strictly inside `20–34%` unrounded, up from `3.2–10.3%` baseline) dividing cleanly into gnarled, sinuous, repeatedly-forked spreading primary scaffolds (`apicalControl = 0.35`, `apicalRelax = 1.0`, `apicalRelaxHeightM = 11.0`, `sympodialAbort = 0.56`, `sympodialOrderDecay = 0.92`, `tropism = 0.12`, `wanderRadPerM = 0.72`, `wanderHi = 1.58`).
3. **Whole Daylight & Close-up rosette clustering:** Forked, gently arched outer twigs (`twigReachM = 0.64`, `twigPlagiotropy = 0.62`, `twigDroopHi = 0.28`, `twigForkProb = 0.98`) clothed with mature 5-lobed *Quercus garryana* blades (`99.2–99.4 mm × 74.4–74.6 mm` median, `67.7–128.3 mm` range, squarely inside FNA's `25–120(-140) mm`; `/canopy/size = 1.32`, `/canopy/scatter = 68.0`, `/canopy/upward = 0.14`, `/canopy/shootRadius = 0.014`, `/element/lobeDepth = 0.58`) cluster into rich, volumetric, sun-dappled oak crown lobes over dark-barked gnarled limbs.

## Root-Cause Parameter Changes (`oregon-white-oak.values`)

| Parameter(s) | Before (`b722185ae`) | After (`iter 465`) | Botanical / Structural Mechanism |
|---|---:|---:|---|
| `/traits/form/apicalRelax` / `apicalRelaxHeightM` | `0.0` / `0.0` | `1.0` / `11.0` | PR #238 wire 463: relaxes central pole dominance early enough to break Age 40 `seed 7` into a rounded dome while preserving full Age 80 stature (`15.15 m` wood / `14.725 m` skeleton at `s42`, dead-center inside `[14.175, 17.325] m`) |
| `/traits/form/sympodialAbort` / `sympodialOrderDecay` | `0.18` / `0.0` | `0.56` / `0.92` | PR #238 wire 464: reliably breaks the central trunk leader into co-dominant oak scaffolds (resolving `seed 7`'s pole) while damping higher-order terminal aborts quadratically so mature height and secondary boughs stay vigorous |
| `/traits/form/crownClearFrac` / `crownClearStrength` | `0.19` / `0.0` | `0.42` / `12.0` | PR #238 wire 465: cleanly self-prunes ground-grazing lower limbs to establish a stout `20.88–30.69%` clear oak bole across every seed and age |
| `/traits/form/heightScale` / `shootMaxM` / `paAgingRate` | `36.2` / `0.5` / `0.0047` | `200.0` / `1.59` / `0.004` | Maintains hydraulic conductance and shoot vigor under strong decurrent branching so open-grown stature holds at Age 40 and Age 80 |
| `/traits/form/apicalControl` / `branchReadiness` / `paStepBranch` | `0.53` / `1.18` / `0.315` | `0.35` / `1.72` / `0.25` | Shifts allocation from pole dominance to vigorous multi-scaffold lateral emergence and dense secondary/tertiary crown ramification |
| `/traits/form/tropism` / `tropismHi` / `wanderRadPerM` / `wanderHi` | `0.48` / `0.15` / `0.32` / `0.88` | `0.12` / `0.05` / `0.72` / `1.58` | Removes vertical pole pull on leaders while giving trunks natural white-oak curve (`0.72`) and outer boughs gnarled oak tortuosity (`1.58`, matching `S3`) |
| `/traits/form/insertionRad` / `insertionPaSlope` / `lateralPitchHi` | `0.76` / `0.14` / `0.1` | `0.94` / `0.45` / `-0.1` | Wide oak crotch angles with gently arching-to-horizontal mature lower boughs (`lateralAngleTarget` removed to return to its `0.68` default) |
| `/traits/form/limbLift` / `acrotonyStart` / `fineShootLeafM2` | `0.0` / `0.52` / `0.045` | `0.08` / `0.54` / `0.036` | Balances sunlit outer-bearer foliar allocation and gentle lower-bough lift into a rounded dome |
| `/traits/form/twigDroopHi` / `twigReachM` / `twigPlagiotropy` / `twigForkProb` | `0.24` / `0.78` / `0.34` / `0.9` | `0.28` / `0.64` / `0.62` / `0.98` | Clusters forked, horizontally layered terminal twigs into lush oak crown pads rather than sparse bare whips |
| `/canopy/size` / `scatter` / `sizeVariation` / `upward` / `shootRadius` | `0.725` / `30.0` / `0.2` / `0.0` / `0.007` | `1.32` / `68.0` / `0.24` / `0.14` / `0.014` | Presents full mature *Q. garryana* blades (`99.2–99.4 mm` median, inside FNA `25–120(-140) mm`) in volumetric 3D rosettes |
| `/element/lobeDepth` | `0.7` | `0.58` | Preserves bold 5-lobed oak leaf silhouette with fuller rounded lobe breadth |

## Complete Before vs After Measurement Matrix (All 5 Specimens)

Every metric was measured on `b722185ae` baseline (`Before`) and the tuned preset (`After`, `iter 465`) using identical binaries (`tune`, `generation_stages` via `os.wait4` peak RSS, pure-Python 256×256 Clay crown ellipse optical fill, and `headless` 1024×1024 4× MSAA on NVIDIA GeForce RTX 3080):

| Metric | Age 40 `s42` (Before -> After) | Age 40 `s7` (Before -> After) | Age 40 `s13` (Before -> After) | Age 80 `s42` (Before -> After) | Age 80 `s7` (Before -> After) |
|---|---:|---:|---:|---:|---:|
| Wood height (`m`) | `10.33 -> 8.72` | `17.89 -> 9.79` | `12.47 -> 9.96` | `15.13 -> 15.15` | `21.53 -> 16.40` |
| Total height (`m`) | `10.35 -> 8.76` | `17.92 -> 9.85` | `12.53 -> 10.05` | `15.18 -> 15.24` | `21.53 -> 16.41` |
| Crown width (`m`) | `10.25 -> 11.22` | `17.60 -> 8.92` | `11.75 -> 12.64` | `17.71 -> 22.46` | `31.31 -> 21.99` |
| Crown width / height (`W/H`) | `0.990 -> 1.281` | `0.982 -> 0.906` (`0.9055`) | `0.938 -> 1.258` | `1.167 -> 1.474` | `1.454 -> 1.340` |
| DBH (`cm`) | `40.6 -> 35.4` | `44.4 -> 30.4` | `39.4 -> 36.7` | `87.7 -> 86.9` | `93.2 -> 77.5` |
| Clear bole (`m` / `% height`) | `1.06 (10.3%) -> 2.14 (24.46%)` | `0.68 (3.8%) -> 2.87 (29.18%)` | `0.40 (3.2%) -> 2.10 (20.88%)` | `0.97 (6.4%) -> 4.68 (30.69%)` | `0.70 (3.2%) -> 4.97 (30.29%)` |
| Crown profile `[5,6,7,8,9]` | `[.82,.84,.76,.45,.30] -> [1.07,1.10,1.23,1.01,.70]` | `[.59,.30,.33,.23,.14] -> [.69,.73,.85,.71,.39]` | `[.79,.83,.58,.46,.16] -> [1.15,1.24,1.08,.80,.36]` | `[1.04,.88,.67,.31,.20] -> [1.29,1.38,1.29,.77,.38]` | `[.87,.74,.72,.60,.60] -> [1.27,1.30,1.01,.73,.47]` |
| Clay crown ellipse fill (%) | `50.4% -> 57.3%` (`+6.9 pp`) | `20.3% -> 43.6%` (`2.15×`) | `42.0% -> 49.4%` (`+7.4 pp`) | `57.6% -> 62.2%` (`+4.6 pp`) | `34.9% -> 51.7%` (`1.48×`) |
| Foliage spray instances | `30,711 -> 24,674` | `48,190 -> 17,718` | `31,052 -> 26,679` | `116,994 -> 121,219` | `158,940 -> 105,648` |
| Leaf area (`m²`) | `182.9 -> 147.1` | `287.1 -> 105.6` | `185.0 -> 159.0` | `697.4 -> 723.0` | `947.6 -> 630.1` |
| Wood vertices | `212,666 -> 160,531` (`-25%`) | `211,466 -> 115,341` (`-45%`) | `198,050 -> 166,185` (`-16%`) | `1,034,272 -> 935,400` (`-9.6%`) | `1,088,516 -> 808,850` (`-26%`) |
| Wood triangles | `387,348 -> 292,586` | `385,204 -> 210,478` | `360,408 -> 302,698` | `1,882,288 -> 1,705,328` | `1,985,560 -> 1,472,352` |
| Warm build time (`ms`) | `62.6 -> 38.5` (`-39%`) | `76.9 -> 29.5` (`-62%`) | `57.9 -> 38.8` (`-33%`) | `361.1 -> 287.6` (`-20%`) | `517.5 -> 258.7` (`-50%`) |
| Peak process RSS (`MB`) | `33.4 -> 27.9` (`-16%`) | `35.9 -> 20.0` (`-44%`) | `34.3 -> 28.7` (`-16%`) | `156.6 -> 152.4` (`-2.7%`) | `177.3 -> 141.7` (`-20%`) |
| RTX 3080 veg / total p50 (`ms`) | `1.22 / 2.07 -> 1.05 / 1.90` | `0.91 / 1.63 -> 0.89 / 1.72` | `1.02 / 1.80 -> 1.00 / 1.90` | `1.97 / 3.47 -> 1.69 / 3.06` | `1.43 / 2.48 -> 1.57 / 2.64` |
| Leaf blade median `L × W` (`mm`) | `99.2 × 74.4 -> 99.2 × 74.4` | `99.3 × 74.5 -> 99.2 × 74.4` | `99.3 × 74.5 -> 99.2 × 74.4` | `99.4 × 74.6 -> 99.4 × 74.5` | `99.5 × 74.6 -> 99.4 × 74.6` |

## Botanical & Regression Checks

- `pipeline::grow::tests::old_tree::broadleaf_and_synthetic_crowns`: **PASSES UNTOUCHED** (`OregonWhiteOak 80: (14.725, 13.651, 33.666, 0, 50, 0, 1.590)`, lowest primary surface `5.87 m`, squarely inside `[14.175, 17.325] m`).
- `crates/telperion-core --lib`: **608 passed, 0 failed** (including `crown_tests`, `roots_tests`, `suite::sweep`, `wind::physical_tests`, `wind::contact::tests`, `incremental_growth_session_and_within_year_unfolding`).
- `crates/telperion-core --no-default-features --lib`: **169 passed, 0 failed**.
- `crates/telperion-core/tests/preset_values.rs`: **5/5 PASS** (canonical writer round-trip verified).
- `crates/telperion-core/tests/catalogue_identity.rs`: **8/8 PASS**.
- `crates/telperion-core/tests/generation_limit_guard.rs`: **2/2 PASS**.
- `crates/telperion-render` `compile_size`: **2/2 PASS**.
- `npm run build && node scripts/artifact-budgets.mjs && npx vitest run tests/parity.test.ts`: **PASS**.
- Zero `/traits/wood/*` physiology rows changed.
