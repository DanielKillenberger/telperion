# Result: `decurrent-crown-apical-relax`

## Summary

Added three continuous, dormant-at-zero `/traits/form/*` parameters (`apicalRelaxHeightM` at wire `463`, `sympodialOrderDecay` at wire `464`, `crownClearStrength` at wire `465`) in `crates/telperion-core/src/pipeline/grow/` (plus permutation-invariant coupled blending for `apicalRelaxHeightM` in `crates/telperion-core/src/blend.rs`) without modifying any shipped `.values` preset or pin file. Following Visual QA against `.flow/references/oak-quercus-robur/S1-robur-{field-november,old-open-winter}.jpg`, R2 uses quadratic-order attenuation `(1 - sympodial_order_decay)^(order^2)` so `order == 0` stays untouched, `order == 1` primary scaffolds retain substantial secondary-bough forking, and `order >= 2` is strongly damped against height collapse. All 12 shipped presets remain bit-identical, and an in-memory tall decurrent clone of `OregonWhiteOak` (untouched `/traits/wood/*`) achieves Age-80 stature inside `15.75 ± 10%` (`15.21 m` / `16.01 m`), `28–29%` clear bole, and a muscular, repeatedly-forked, broad-bellied rounded oak dome across seeds `42` and `7`.

## Synthetic Tall Decurrent Oak Verification (Age 80, Untouched `/traits/wood/*`)

In-memory `/traits/form/*` overrides applied on top of `Preset::OregonWhiteOak` (`crates/telperion-core/src/pipeline/grow/crown_tests.rs`, `synthetic_decurrent_oak_family`):

- `heightScale = 200.0`, `shootMaxM = 1.78`, `apicalControl = 0.38`, `branchReadiness = 1.65`, `paStepBranch = 0.25`
- `apicalRelax = 1.0`, `apicalRelaxHeightM = 10.0` (R1)
- `sympodialAbort = 0.50`, `sympodialOrderDecay = 0.85` (R2, quadratic-order law: `order 0 = 1.0`, `order 1 = 0.15`, `order 2 = 0.0005`)
- `insertionRad = 0.86`, `insertionPaSlope = 0.45`, `lateralAngleTarget = 0.68`, `lateralPitchHi = -0.05`, `limbLift = 0.06`
- `tropism = 0.15`, `tropismHi = 0.06`, `wanderRadPerM = 0.85`, `wanderHi = 1.35`
- `crownClearFrac = 0.42`, `crownClearStrength = 12.0` (R3)

### Full Rendered `species_metrics` (`target/ci/tune`, Age 80)

| Variant | Seed 42 Height | Seed 7 Height | Seed 42 Clear Bole | Seed 7 Clear Bole | W/H (42 / 7) | Stored Runs (42 / 7) | Crown Profile (`3..9`, Seed 42 / Seed 7) |
|---|---:|---:|---:|---:|---:|---:|---|
| Baseline `oregon-white-oak` | 15.18 m | 21.53 m | 0.97 m (6%) | 0.70 m (3%) | 1.17 / 1.45 | 1,013 / 502 | `[0.93, 1.16, 1.04, 0.88, 0.67, 0.31, 0.20]` / `[1.06, 1.08, 0.87, 0.74, 0.72, 0.60, 0.60]` |
| **Synthetic Decurrent Oak (R1+R2+R3)** | **15.21 m** | **16.01 m** | **4.20 m (28%)** | **4.64 m (29%)** | **1.54 / 1.17** | **728 / 450** | **`[1.32, 1.39, 1.47, 1.32, 1.35, 0.79, 0.42]` / `[0.70, 0.87, 1.04, 1.15, 1.04, 0.68, 0.32]`** |
| Ablation: No R1 (`apicalRelaxHeightM = 0`) | 17.53 m | 18.35 m | 5.20 m (30%) | 5.27 m (29%) | 1.36 / 1.11 | 546 / 316 | Both seeds overshoot `17.325 m` ceiling and narrow W/H (`1.54→1.36`, `1.17→1.11`) |
| Ablation: No R2 (`sympodialOrderDecay = 0`) | 7.29 m | 8.11 m | 2.69 m (37%) | 2.30 m (28%) | 1.40 / 0.79 | 1,102 / 776 | Height collapses −52% / −49%; runs jump 1.5× / 1.7× |
| Ablation: No R3 (`crownClearStrength = 0`) | 15.20 m | 16.05 m | 2.85 m (19%) | 2.36 m (15%) | 1.56 / 1.17 | 760 / 458 | Both seeds fail lower-bole clear (`<20%`) |

### Grower Skeleton Metrics (`crown_tests::synthetic_tall_decurrent_oak_hits_stature_dome_and_clear_bole`)

- **Seed 42:** skeleton height `14.59 m` (`[14.175, 17.325] m`), clear bole `4.85 m` (`33.3%`), crown span `21.37 m` (`W/H = 1.47`), upper-third spread `0.293`, rounded dome slices `45–65% = 1.47`, `65–80% = 1.25`, `80–95% = 0.83`, `90–100% = 0.40` (`belly >= mid`), structural runs `750`.
- **Seed 7:** skeleton height `15.56 m` (`[14.175, 17.325] m`), clear bole `4.95 m` (`31.8%`), crown span `16.56 m` (`W/H = 1.06`), upper-third spread `0.227`, rounded dome slices `45–65% = 1.01`, `65–80% = 0.99`, `80–95% = 0.65`, `90–100% = 0.29` (`belly >= mid`), structural runs `462`.

## RTX 3080 Proof Stills (Seed 42, Age 80)

Rendered via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/tune eval decurrent-oak-vqa --iter 99 --views clay,bare` and inspected visually alongside `.flow/references/oak-quercus-robur/S1-robur-{field-november,old-open-winter}.jpg`:

- **Clay view** ([synthetic-decurrent-oak-clay.jpg](synthetic-decurrent-oak-clay.jpg)): broad, rounded, wide-bellied mature oak dome (`W/H = 1.54`, `23.4 m` wide by `15.21 m` tall) peaking in the mid-crown (`profile[3..9] = [1.32, 1.39, 1.47, 1.32, 1.35, 0.79, 0.42]`) and arching over gently at the top rather than opening into a V-fan, above a muscular `28%` clear bole (`4.20 m`) with flared buttress roots.
- **Bare view** ([synthetic-decurrent-oak-bare.jpg](synthetic-decurrent-oak-bare.jpg)): organically curving lower trunk dividing above the clear bole into thick, tortuous primary scaffold boughs that arch outward and fork repeatedly into substantial muscular secondary and tertiary sub-boughs (`728` stored branch runs) with no central flagpole and no straight V-broom sticks.

![Synthetic tall decurrent oak clay view](synthetic-decurrent-oak-clay.jpg)
![Synthetic tall decurrent oak bare view](synthetic-decurrent-oak-bare.jpg)
