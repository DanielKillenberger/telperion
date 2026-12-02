# fn-382-rung-1b-fixed-seed-continuous-parameter.1 Slice 1: Monocot palm physics, Traits::palm(), Traits::lerp(), and continuity cliff fixes

## Description
Add continuous secondary_growth, cauline_frac, and rosette_leaf_cap traits; wire primary section floor and apical rosette cohort transfer with exact carbon conservation; add sourced Traits::palm() (Corner's model); add Traits::lerp() and smooth ring_n/whorl_strength/spray continuity cliffs; prove bit-identical Rung 1A species and 12-seed age-40 palm bounds.

## Acceptance
R1, R2, and numeric grow continuity of R4 pass with unit tests under cargo test --release.

## Done summary
Added continuous monocot traits (secondary_growth, cauline_frac, rosette_leaf_cap), sourced Traits::palm() (3.1 ms age-40, H=16.3 m, DBH=59.4 cm, Leaf=118.0 m2, 0 laterals, MaxEps=3.5e-16), Traits::lerp(), continuous cohort aging (fixing the t=0+ leaf_years slot-blocking cliff), and 23/23 passing tests with <=2% endpoint convergence across all 4 pairs.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 86df0908e503afd42eeb93da6263284e6e673923
- Tests: cargo test --manifest-path bench/Cargo.toml --release, cargo test --manifest-path bench/Cargo.toml --release --features stills
- PRs: