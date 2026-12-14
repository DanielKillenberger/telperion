# Result: `decurrent-crown-apical-relax`

## Summary

Added three continuous, dormant-at-zero `/traits/form/*` parameters (`apicalRelaxHeightM` at wire `463`, `sympodialOrderDecay` at wire `464`, `crownClearStrength` at wire `465`) in `crates/telperion-core/src/pipeline/grow/` (plus permutation-invariant coupled blending for `apicalRelaxHeightM` in `crates/telperion-core/src/blend.rs`) without modifying any shipped `.values` preset or pin file. All 12 shipped presets remain bit-identical, and an in-memory tall decurrent clone of `OregonWhiteOak` (untouched `/traits/wood/*`) achieves Age-80 stature inside `15.75 ± 10%`, `26–29%` clear bole, and a broad flat-rounded multi-scaffold decurrent dome with no central spire across seeds `42` and `7` without branch-run explosion.

## Synthetic Tall Decurrent Oak Verification (Age 80, Untouched `/traits/wood/*`)

In-memory `/traits/form/*` overrides applied on top of `Preset::OregonWhiteOak` (`crates/telperion-core/src/pipeline/grow/crown_tests.rs`, `synthetic_decurrent_oak_family`):

- `heightScale = 200.0`, `shootMaxM = 2.30`, `apicalControl = 0.32`, `branchReadiness = 1.35`, `paStepBranch = 0.24`
- `apicalRelax = 1.0`, `apicalRelaxHeightM = 10.5` (R1)
- `sympodialAbort = 0.98`, `sympodialOrderDecay = 0.98` (R2)
- `insertionRad = 1.05`, `lateralAngleTarget = 0.78`, `lateralPitchHi = 0.14`, `boughUpturn = 0.16`, `limbLift = 0.06`
- `tropism = 0.18`, `tropismHi = 0.06`, `wanderRadPerM = 0.72`, `wanderHi = 1.05`
- `crownClearFrac = 0.38`, `crownClearStrength = 12.0` (R3)

### Full Rendered `species_metrics` (`target/ci/tune`, Age 80)

| Variant | Seed 42 Height | Seed 7 Height | Seed 42 Clear Bole | Seed 7 Clear Bole | W/H (42 / 7) | Stored Runs (42 / 7) | Upper Crown Profile (`5..9`, Seed 42 / Seed 7) |
|---|---:|---:|---:|---:|---:|---:|---|
| Baseline `oregon-white-oak` | 15.18 m | 21.53 m | 0.97 m (6%) | 0.70 m (3%) | 1.17 / 1.45 | 1,013 / 502 | `[0.96, 0.88, 0.67, 0.31, 0.20]` / `[0.95, 0.74, 0.72, 0.60, 0.60]` |
| **Synthetic Decurrent Oak (R1+R2+R3)** | **15.27 m** | **14.88 m** | **3.93 m (26%)** | **3.93 m (26%)** | **1.33 / 1.28** | **370 / 364** | **`[1.06, 1.27, 1.31, 1.09, 0.68]` / `[0.95, 1.21, 1.27, 1.13, 0.68]`** |
| Ablation: No R1 (`apicalRelaxHeightM = 0`) | 16.60 m | 15.39 m | 4.34 m (26%) | 3.65 m (24%) | 1.40 / 1.23 | 339 / 261 | `[1.18, 1.36, 1.32, 1.03, 0.65]` / `[1.06, 1.21, 1.19, 0.83, 0.45]` (upper dome collapses on seed 7; leader overshoots +1.33 m on seed 42) |
| Ablation: No R2 (`sympodialOrderDecay = 0`) | 5.87 m | 6.30 m | 2.37 m (40%) | 2.54 m (40%) | 1.04 / 1.02 | 1,374 / 574 | Height collapses -62% / -58%; runs jump 3.7× on seed 42 |
| Ablation: No R3 (`crownClearStrength = 0`) | 15.31 m | 15.15 m | 2.25 m (15%) | 2.14 m (14%) | 1.34 / 1.27 | 375 / 365 | Both seeds fail lower-bole clear (`<20%`) |

### Grower Skeleton Metrics (`crown_tests::synthetic_tall_decurrent_oak_hits_stature_dome_and_clear_bole`)

- **Seed 42:** skeleton height `14.70 m` (`[14.175, 17.325] m`), clear bole `4.25 m` (`28.9%`), crown span `17.55 m` (`W/H = 1.19`), upper-third spread `0.297`, upper dome slices `65–80% = 1.16`, `80–95% = 1.19`, `90–100% = 0.71` (`top/mid = 1.03`, flat-rounded dome with zero central spire), structural runs `382`.
- **Seed 7:** skeleton height `14.68 m` (`[14.175, 17.325] m`), clear bole `4.14 m` (`28.2%`), crown span `16.58 m` (`W/H = 1.13`), upper-third spread `0.285`, upper dome slices `65–80% = 1.13`, `80–95% = 1.12`, `90–100% = 0.54` (`top/mid = 0.99`; vs `0.859 / 1.112 = 0.77` without R1), structural runs `373`.

## RTX 3080 Proof Stills (Seed 42, Age 80)

Rendered via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/tune eval decurrent-oak-r2 --iter 37 --views clay,bare` and inspected visually:

- **Clay view** ([synthetic-decurrent-oak-clay.jpg](synthetic-decurrent-oak-clay.jpg)): broad, flat-rounded multi-scaffold decurrent dome (`W/H = 1.33`, `20.38 m` wide by `15.27 m` tall) above a clean `26%` bare bole (`3.93 m`) with flared root buttress, no ground-skirt limbs, and a full, non-tapering upper canopy (`profile[5..9] = [1.06, 1.27, 1.31, 1.09, 0.68]` vs `[0.96, 0.88, 0.67, 0.31, 0.20]` on baseline oak).
- **Bare view** ([synthetic-decurrent-oak-bare.jpg](synthetic-decurrent-oak-bare.jpg)): clean clear lower trunk dividing at the crown base into multiple wide-spreading, ascending co-dominant scaffold boughs with no pointed central spire and bounded structural run count (`370` stored branch runs vs `1,013` on baseline oak).

![Synthetic tall decurrent oak clay view](synthetic-decurrent-oak-clay.jpg)
![Synthetic tall decurrent oak bare view](synthetic-decurrent-oak-bare.jpg)
