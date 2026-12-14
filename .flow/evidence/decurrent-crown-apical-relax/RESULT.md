# Result: `decurrent-crown-apical-relax`

## Summary

Added three continuous, dormant-at-zero `/traits/form/*` parameters (`apicalRelaxHeightM` at wire `463`, `sympodialOrderDecay` at wire `464`, `crownClearStrength` at wire `465`) in `crates/telperion-core/src/pipeline/grow/` without modifying any shipped `.values` preset or pin file. All 12 shipped presets remain bit-identical, and an in-memory tall decurrent clone of `OregonWhiteOak` (untouched `/traits/wood/*`) achieves Age-80 stature inside `15.75 ± 10%`, `26–29%` clear bole, and a broad domed crown across seeds `42` and `7` without branch-run explosion.

## Synthetic Tall Decurrent Oak Verification (Age 80, Untouched `/traits/wood/*`)

In-memory `/traits/form/*` overrides applied on top of `Preset::OregonWhiteOak` (`crates/telperion-core/src/pipeline/grow/crown_tests.rs`, `synthetic_decurrent_oak_family`):

- `heightScale = 130.0`, `shootMaxM = 1.30`, `branchReadiness = 0.95`
- `apicalRelax = 1.0`, `apicalRelaxHeightM = 11.0` (R1)
- `sympodialAbort = 0.98`, `sympodialOrderDecay = 0.95` (R2)
- `lateralAngleTarget = 0.95`, `lateralPitchHi = 0.35`, `tropism = 0.65`
- `crownClearFrac = 0.38`, `crownClearStrength = 11.0` (R3)

### Full Rendered `species_metrics` (`target/ci/tune`, Age 80)

| Variant | Seed 42 Height | Seed 7 Height | Seed 42 Clear Bole | Seed 7 Clear Bole | W/H (42 / 7) | Stored Runs (42 / 7) | Upper Crown Profile (`6..9`) |
|---|---:|---:|---:|---:|---:|---:|---|
| Baseline `oregon-white-oak` | 15.18 m | 21.53 m | 0.97 m (6%) | 0.70 m (3%) | 1.17 / 1.45 | 1,013 / 502 | `[0.81, 0.69, 0.45, 0.40]` |
| **Synthetic Decurrent Oak (R1+R2+R3)** | **15.09 m** | **15.59 m** | **3.95 m (26%)** | **4.19 m (27%)** | **1.52 / 1.45** | **508 / 493** | **`[1.18, 0.94, 0.70, 0.40]`** |
| Ablation: No R1 (`apicalRelaxHeightM = 0`) | 17.37 m | 18.32 m | 4.45 m (26%) | 4.71 m (26%) | 1.29 / 1.15 | 325 / 250 | `[0.87, 0.73, 0.53, 0.30]` |
| Ablation: No R2 (`sympodialOrderDecay = 0`) | 6.11 m | 6.14 m | 2.35 m (39%) | 1.98 m (32%) | 1.56 / 1.52 | 357 / 465 | Height collapses -60% |
| Ablation: No R3 (`crownClearStrength = 0`) | 15.09 m | 15.59 m | 3.41 m (23%) | 1.98 m (13%) | 1.52 / 1.44 | 507 / 492 | Seed 7 fails lower-bole clear |

### Grower Skeleton Metrics (`crown_tests::synthetic_tall_decurrent_oak_hits_stature_dome_and_clear_bole`)

- **Seed 42:** skeleton height `14.48 m` (`[14.175, 17.325] m`), clear bole `4.18 m` (`28.9%`), crown span `21.06 m` (`W/H = 1.45`), upper-third spread `0.220`, structural runs `525`.
- **Seed 7:** skeleton height `14.87 m` (`[14.175, 17.325] m`), clear bole `4.22 m` (`28.4%`), crown span `20.19 m` (`W/H = 1.36`), upper-third spread `0.210`, structural runs `503`.

## RTX 3080 Proof Stills (Seed 42, Age 80)

Rendered via `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ ./target/ci/tune eval decurrent-oak-probe --iter 32 --views clay,bare` and inspected visually:

- **Clay view** ([synthetic-decurrent-oak-clay.jpg](synthetic-decurrent-oak-clay.jpg)): broad, rounded decurrent dome (`W/H = 1.52`, `22.95 m` wide by `15.09 m` tall) above a clean `26%` bare bole (`3.95 m`) with no ground-skirt limbs and no central spire.
- **Bare view** ([synthetic-decurrent-oak-bare.jpg](synthetic-decurrent-oak-bare.jpg)): ascending multi-scaffold primary boughs radiating smoothly from the crown base with clean secondary branching and bounded structural run count (`508` stored branch runs vs `1,013` on baseline oak).

![Synthetic tall decurrent oak clay view](synthetic-decurrent-oak-clay.jpg)
![Synthetic tall decurrent oak bare view](synthetic-decurrent-oak-bare.jpg)
