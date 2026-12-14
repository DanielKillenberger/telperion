# Result: `decurrent-crown-apical-relax`

## Summary

Added three continuous, dormant-at-zero `/traits/form/*` parameters (`apicalRelaxHeightM` at wire `463`, `sympodialOrderDecay` at wire `464`, `crownClearStrength` at wire `465`) in `crates/telperion-core/src/pipeline/grow/` without modifying any shipped `.values` preset or pin file. All 12 shipped presets remain bit-identical, and an in-memory tall decurrent clone of `OregonWhiteOak` (untouched `/traits/wood/*`) achieves Age-80 stature inside `15.75 ± 10%`, `28–30%` clear bole, and a broad rounded multi-scaffold decurrent dome across seeds `42` and `7` without branch-run explosion.

## Synthetic Tall Decurrent Oak Verification (Age 80, Untouched `/traits/wood/*`)

In-memory `/traits/form/*` overrides applied on top of `Preset::OregonWhiteOak` (`crates/telperion-core/src/pipeline/grow/crown_tests.rs`, `synthetic_decurrent_oak_family`):

- `heightScale = 180.0`, `shootMaxM = 2.35`, `apicalControl = 0.34`, `branchReadiness = 1.35`, `paStepBranch = 0.25`
- `apicalRelax = 1.0`, `apicalRelaxHeightM = 10.0` (R1)
- `sympodialAbort = 0.98`, `sympodialOrderDecay = 0.97` (R2)
- `insertionRad = 0.68`, `lateralAngleTarget = 0.90`, `lateralPitchHi = -0.06`, `boughUpturn = -0.10`, `limbLift = 0.06`
- `tropism = 0.26`, `tropismHi = 0.06`, `wanderRadPerM = 0.65`, `wanderHi = 1.05`
- `crownClearFrac = 0.39`, `crownClearStrength = 12.0` (R3)

### Full Rendered `species_metrics` (`target/ci/tune`, Age 80)

| Variant | Seed 42 Height | Seed 7 Height | Seed 42 Clear Bole | Seed 7 Clear Bole | W/H (42 / 7) | Stored Runs (42 / 7) | Upper Crown Profile (`6..9`, Seed 42 / Seed 7) |
|---|---:|---:|---:|---:|---:|---:|---|
| Baseline `oregon-white-oak` | 15.18 m | 21.53 m | 0.97 m (6%) | 0.70 m (3%) | 1.17 / 1.45 | 1,013 / 502 | `[0.88, 0.67, 0.31, 0.20]` / `[0.74, 0.72, 0.60, 0.60]` |
| **Synthetic Decurrent Oak (R1+R2+R3)** | **16.01 m** | **15.75 m** | **4.44 m (28%)** | **4.46 m (28%)** | **1.42 / 1.38** | **386 / 386** | **`[1.41, 1.18, 0.87, 0.39]` / `[1.36, 1.23, 0.88, 0.53]`** |
| Ablation: No R1 (`apicalRelaxHeightM = 0`) | 17.23 m | 15.47 m | 4.60 m (27%) | 4.16 m (27%) | 1.39 / 1.25 | 352 / 256 | `[1.32, 0.98, 0.78, 0.41]` / `[1.23, 0.96, 0.72, 0.36]` |
| Ablation: No R2 (`sympodialOrderDecay = 0`) | 5.50 m | 6.62 m | 2.92 m (53%) | 2.89 m (44%) | 1.34 / 1.22 | 1,228 / 567 | Height collapses -66% / -58%; runs jump 3.2× on seed 42 |
| Ablation: No R3 (`crownClearStrength = 0`) | 16.13 m | 15.77 m | 2.67 m (17%) | 2.47 m (16%) | 1.43 / 1.37 | 407 / 396 | Both seeds fail lower-bole clear (`<20%`) |

### Grower Skeleton Metrics (`crown_tests::synthetic_tall_decurrent_oak_hits_stature_dome_and_clear_bole`)

- **Seed 42:** skeleton height `15.27 m` (`[14.175, 17.325] m`), clear bole `4.63 m` (`30.3%`), crown span `19.58 m` (`W/H = 1.28`), upper-third spread `0.270`, upper dome slices `65–80% = 1.28` and `80–95% = 0.84`, structural runs `403`.
- **Seed 7:** skeleton height `15.47 m` (`[14.175, 17.325] m`), clear bole `4.51 m` (`29.2%`), crown span `18.96 m` (`W/H = 1.23`), upper-third spread `0.267`, upper dome slices `65–80% = 1.23` and `80–95% = 0.85`, structural runs `394`.

## RTX 3080 Proof Stills (Seed 42, Age 80)

Rendered via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/tune eval decurrent-oak-r2 --iter 23 --views clay,bare` and inspected visually:

- **Clay view** ([synthetic-decurrent-oak-clay.jpg](synthetic-decurrent-oak-clay.jpg)): broad, rounded multi-scaffold decurrent dome (`W/H = 1.42`, `22.72 m` wide by `16.01 m` tall) above a clean `28%` bare bole (`4.44 m`) with no ground-skirt limbs and a full, spreading upper canopy (`profile[6..9] = [1.41, 1.18, 0.87, 0.39]` vs `[0.88, 0.67, 0.31, 0.20]` on baseline oak).
- **Bare view** ([synthetic-decurrent-oak-bare.jpg](synthetic-decurrent-oak-bare.jpg)): curved, organically wandering lower trunk splitting above the clear bole into thick ascending primary scaffold limbs that fork outward into a broad domed crown with bounded structural run count (`386` stored branch runs vs `1,013` on baseline oak).

![Synthetic tall decurrent oak clay view](synthetic-decurrent-oak-clay.jpg)
![Synthetic tall decurrent oak bare view](synthetic-decurrent-oak-bare.jpg)
