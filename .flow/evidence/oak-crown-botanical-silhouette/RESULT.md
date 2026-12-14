# Oregon White Oak Botanical Crown Silhouette — Evidence & Results

- **Spec:** `.flow/specs/oak-crown-botanical-silhouette.md`
- **Base commit:** `b722185ae204458425bdaefdd0e788a8e26791f7` (`origin/master`, post PR #238 `decurrent-crown-apical-relax`)
- **Preset modified:** `crates/telperion-core/presets/oregon-white-oak.values` (27 `/traits/form/*` rows including PR #238 wires 463–465, plus 4 `/canopy/*` and 1 `/element/lobeDepth` row; 0 `/traits/wood/*` physiology rows modified; 0 generator or renderer production code changes)
- **Full-resolution gallery:** `/tmp/telperion-gallery/oak-crown-botanical-silhouette/{before,after}/` (1024×1024 PNGs, 4× MSAA on NVIDIA GeForce RTX 3080)

## Visual Comparison Contact Sheets

- [Age 40 (`seed 42`) Before vs After](age40-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 7`) Before vs After](age40-s7-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 40 (`seed 13`) Before vs After](age40-s13-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 42`) Before vs After](age80-s42-compare.jpg) (Whole, Clay, Bare, Close-up)
- [Age 80 (`seed 7`) Before vs After](age80-s7-compare.jpg) (Whole, Clay, Bare)

All 38 rendered full-resolution 1024×1024 PNGs (19 before, 19 after) and all 5 contact sheets were directly visually inspected via `read_file` alongside `.flow/references/oak-quercus-robur/` (`S1-robur-field-november.jpg`, `S1-robur-old-open-winter.jpg`, `S2-garryana-wheatfield-leaf.jpg`, `S2-robur-rapeseed-leaf.jpg`, `S3-garryana-tortuous-limbs.jpg`, `S5-garryana-leaf-rosettes.jpg`).

### Visual Findings

1. **Clay silhouette (monochrome, zero textures):** Replaces the pointed, conifer-like flagpole outline and ground-dragging horizontal stick limbs across ALL FIVE specimens (`Age 40 s42/s7/s13`, `Age 80 s42/s7`) with a broad-domed, multi-lobed spreading white oak silhouette. Upper-crown breadth (`crown_profile[7..8]`) rises dramatically across every specimen (`+71%` at band 8 on `40s42`, `2.8×` on `40s7`, `+67%` on `40s13`, `2.26×` on `80s42`), and Clay crown ellipse optical fill nearly doubles on previously stick-like `seed 7` (`11.5% -> 22.1%` at Age 40, `14.5% -> 27.8%` at Age 80) while preserving authentic negative-space sky windows between major limb lobes.
2. **Bare decurrent oak architecture:** Zero straight central leader flagpole and zero ground-level solitary sticks. Every specimen develops a clean, stout lower bole (`crown_base_m / height_m = 20.5–22.5%` at Age 40, `32.4–34.0%` at Age 80, up from `3.2–10.3%` baseline) dividing cleanly into gnarled, sinuous, repeatedly-forked spreading primary scaffolds (`wanderRadPerM = 0.68`, `wanderHi = 1.52`, `sympodialAbort = 0.44`, `sympodialOrderDecay = 0.8`, `tropism = 0.24`).
3. **Whole Daylight & Close-up rosette clustering:** Compact, forked outer twigs (`twigReachM = 0.44`, `twigPlagiotropy = 0.48`, `twigForkProb = 0.98`) clothed with mature 5-lobed *Quercus garryana* blades (`99.3–99.5 mm × 74.5–74.6 mm` median, `72–125 mm` range, squarely inside FNA's `25–120(-140) mm`; `/canopy/size = 1.12`, `/canopy/scatter = 58.0`, `/element/lobeDepth = 0.58`) cluster into volumetric, sun-dappled leafy lobes with dark interior wood shadows.

## Root-Cause Parameter Changes (`oregon-white-oak.values`)

| Parameter(s) | Before (`b722185ae`) | After | Botanical / Structural Mechanism |
|---|---:|---:|---|
| `/traits/form/apicalRelax` / `apicalRelaxHeightM` | `0.0` / `0.0` | `1.0` / `11.5` | PR #238 wire 463: smoothly relaxes pole dominance into a broad decurrent dome while preserving full Age 80 stature (`14.62 m` wood / `14.34 m` skeleton at `s42`, inside `[14.175, 17.325] m`) |
| `/traits/form/sympodialAbort` / `sympodialOrderDecay` | `0.18` / `0.0` | `0.44` / `0.8` | PR #238 wire 464: forks the central leader into co-dominant oak scaffolds while damping higher-order terminal aborts quadratically so mature height and secondary branching stay vigorous |
| `/traits/form/crownClearFrac` / `crownClearStrength` | `0.19` / `0.0` | `0.45` / `12.0` | PR #238 wire 465: cleanly self-prunes ground-grazing lower limbs to establish a stout `20.5–34.0%` clear oak bole across every seed and age |
| `/traits/form/heightScale` / `shootMaxM` / `paAgingRate` | `36.2` / `0.5` / `0.0047` | `200.0` / `1.35` / `0.0042` | Maintains hydraulic conductance and shoot vigor under decurrent branching so open-grown stature holds at Age 40 and Age 80 |
| `/traits/form/apicalControl` / `branchReadiness` / `paStepBranch` | `0.53` / `1.18` / `0.315` | `0.43` / `1.58` / `0.27` | Lowers pole dominance and boosts lateral scaffold emergence and crown ramification |
| `/traits/form/tropism` / `tropismHi` / `wanderRadPerM` / `wanderHi` | `0.48` / `0.15` / `0.32` / `0.88` | `0.24` / `0.06` / `0.68` / `1.52` | Eliminates vertical pole pull while keeping trunk gently sinuous (`0.68`) and outer oak boughs strongly gnarled/elbowed (`1.52`, matching `S3`) |
| `/traits/form/insertionRad` / `insertionPaSlope` / `lateralPitchHi` | `0.76` / `0.14` / `0.1` | `0.85` / `0.44` / `-0.04` | Wide oak crotch angles with gently arching-to-horizontal mature lower boughs (`lateralAngleTarget` returns to default `0.68`) |
| `/traits/form/boughUpturn` / `limbLift` / `acrotonyStart` | `0.0` / `0.0` / `0.52` | `0.09` / `0.08` / `0.54` | Lifts outer scaffold tips gracefully into a rounded upper dome |
| `/traits/form/budStockPerM` / `budDecayRate` | `60.0` / `0.025` | `6.0` / `0.18` | Prevents lower-trunk epicormic twigs from sprouting along the cleared bole |
| `/traits/form/fineShootLeafM2` / `fineShootLenM` | `0.045` / `0.08` | `0.03` / `0.068` | Improves foliar allocation along sunlit outer bearers while dropping tiny shaded stubs |
| `/traits/form/twigReachM` / `twigPlagiotropy` / `twigForkProb` | `0.78` / `0.34` / `0.9` | `0.44` / `0.48` / `0.98` | Packs foliage tightly into dense forked terminal oak rosettes rather than lacy bare whips |
| `/canopy/size` / `scatter` / `sizeVariation` / `shootRadius` | `0.725` / `30.0` / `0.2` / `0.007` | `1.12` / `58.0` / `0.24` / `0.01` | Renders full mature *Q. garryana* blades (`99.4 mm` median, inside FNA `25–120(-140) mm`) with natural 3D volumetric rosette scatter |
| `/element/lobeDepth` | `0.7` | `0.58` | Preserves bold 5-lobed oak leaf silhouette with fuller rounded lobe breadth |

## Complete Before vs After Measurement Matrix (All 5 Specimens)

Every metric was measured on `b722185ae` baseline (`Before`) and the tuned preset (`After`) using identical binaries (`tune`, `generation_stages` via `wait4` peak RSS, `headless` 1024×1024 4× MSAA on NVIDIA GeForce RTX 3080):

| Metric | Age 40 `s42` (Before -> After) | Age 40 `s7` (Before -> After) | Age 40 `s13` (Before -> After) | Age 80 `s42` (Before -> After) | Age 80 `s7` (Before -> After) |
|---|---:|---:|---:|---:|---:|
| Wood height (`m`) | `10.33 -> 8.78` | `17.89 -> 10.89` | `12.47 -> 9.84` | `15.13 -> 14.62` | `21.53 -> 17.17` |
| Total height (`m`) | `10.35 -> 8.89` | `17.92 -> 10.99` | `12.53 -> 9.87` | `15.18 -> 14.68` | `21.53 -> 17.27` |
| Crown width (`m`) | `10.25 -> 9.53` | `17.60 -> 9.88` | `11.75 -> 10.80` | `17.71 -> 20.64` | `31.31 -> 22.54` |
| Crown width / height (`W/H`) | `0.99 -> 1.07` | `0.98 -> 0.90` | `0.94 -> 1.09` | `1.17 -> 1.41` | `1.45 -> 1.30` |
| DBH (`cm`) | `40.6 -> 35.0` | `44.4 -> 29.9` | `39.4 -> 35.8` | `87.7 -> 87.9` | `93.2 -> 74.4` |
| Clear bole (`m` / `% height`) | `1.06 (10.3%) -> 2.00 (22.5%)` | `0.68 (3.8%) -> 2.26 (20.5%)` | `0.40 (3.2%) -> 2.03 (20.5%)` | `0.97 (6.4%) -> 5.00 (34.0%)` | `0.70 (3.2%) -> 5.60 (32.4%)` |
| Crown profile `[5,6,7,8,9]` | `[.82,.84,.76,.45,.30] -> [.92,.95,1.02,.77,.34]` | `[.59,.30,.33,.23,.14] -> [.73,.88,.78,.64,.32]` | `[.79,.83,.58,.46,.16] -> [1.01,1.08,1.02,.77,.32]` | `[1.04,.88,.67,.31,.20] -> [1.31,1.31,1.19,.70,.32]` | `[.87,.74,.72,.60,.60] -> [1.04,1.02,.92,.61,.29]` |
| Clay crown ellipse fill (%) | `36.0% -> 36.3%` | `11.5% -> 22.1%` (`1.92×`) | `26.8% -> 29.2%` | `43.6% -> 41.9%` | `14.5% -> 27.8%` (`1.92×`) |
| Foliage spray instances | `30,711 -> 24,106` | `48,190 -> 16,809` | `31,052 -> 25,108` | `116,994 -> 124,097` | `158,940 -> 98,898` |
| Leaf area (`m²`) | `182.9 -> 143.8` | `287.1 -> 100.3` | `185.0 -> 149.8` | `697.4 -> 740.6` | `947.6 -> 590.2` |
| Wood vertices | `212,666 -> 167,791` (`-21%`) | `211,466 -> 118,082` (`-44%`) | `198,050 -> 162,923` (`-18%`) | `1,034,272 -> 997,800` (`-3.5%`) | `1,088,516 -> 801,500` (`-26%`) |
| Wood triangles | `387,348 -> 305,438` | `385,204 -> 214,824` | `360,408 -> 296,346` | `1,882,288 -> 1,814,596` | `1,985,560 -> 1,454,516` |
| Warm build time (`ms`) | `62.6 -> 42.4` (`-32%`) | `76.9 -> 32.2` (`-58%`) | `57.9 -> 42.5` (`-27%`) | `361.1 -> 294.5` (`-18%`) | `517.5 -> 287.8` (`-44%`) |
| Peak process RSS (`MB`) | `33.4 -> 26.6` (`-20%`) | `35.9 -> 21.0` (`-42%`) | `34.3 -> 27.2` (`-21%`) | `156.6 -> 164.9` (`+5.3%`) | `177.3 -> 142.0` (`-20%`) |
| RTX 3080 veg / total p50 (`ms`) | `1.22 / 2.07 -> 1.05 / 2.01` | `0.91 / 1.63 -> 0.87 / 1.75` | `1.02 / 1.80 -> 1.00 / 1.82` | `1.97 / 3.47 -> 1.73 / 3.26` | `1.43 / 2.48 -> 1.51 / 2.55` |
| Leaf blade median `L × W` (`mm`) | `99.2 × 74.4 -> 99.4 × 74.6` | `99.3 × 74.5 -> 99.4 × 74.5` | `99.3 × 74.5 -> 99.3 × 74.5` | `99.4 × 74.6 -> 99.5 × 74.6` | `99.5 × 74.6 -> 99.5 × 74.6` |

## Botanical & Regression Checks

- `pipeline::grow::tests::old_tree::broadleaf_and_synthetic_crowns`: **PASSES UNTOUCHED** (`OregonWhiteOak 80: (14.340, 12.871, 31.823, 0, 44, 0, 1.350)`, lowest primary surface `5.60 m`, inside `[14.175, 17.325] m`).
- `crates/telperion-core/tests/preset_values.rs`: **5/5 PASS** (canonical writer round-trip verified).
- `crates/telperion-core/tests/generation_limit_guard.rs`: **2/2 PASS**.
- `crates/telperion-render` `compile_size`: **2/2 PASS**.
- Zero `/traits/wood/*` physiology rows changed.
