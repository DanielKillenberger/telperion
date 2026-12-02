# fn-382-rung-1b-fixed-seed-continuous-parameter.1 Slice 1: Monocot palm physics, Traits::palm(), Traits::lerp(), and continuity cliff fixes

## Description
Add continuous secondary_growth, cauline_frac, and rosette_leaf_cap traits; wire primary section floor and apical rosette cohort transfer with exact carbon conservation; add sourced Traits::palm() (Corner's model); add Traits::lerp() and smooth ring_n/whorl_strength/spray continuity cliffs; prove bit-identical Rung 1A species and 12-seed age-40 palm bounds.

## Acceptance
R1, R2, and numeric grow continuity of R4 pass with unit tests under cargo test --release.

## Done summary
TBD

## Evidence
- Commits:
- Tests:
- PRs:
