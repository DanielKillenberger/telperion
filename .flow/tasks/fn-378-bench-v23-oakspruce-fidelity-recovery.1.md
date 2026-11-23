# fn-378-bench-v23-oakspruce-fidelity-recovery.1 Implement Bench v2.3 fidelity & speed pass, measure 12-seed + perturb + stills, pass Fable 5.2

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Bench v2.3 fidelity recovery landed on a single zero-branch engine (all 18 Rust files < 400 lines, `size_of::<Segment>() == 128`, 8/8 release tests passing including naive light reference equivalence and 2-segment 3D wind lever-arm hand-formula check). On post-commit 12-seed oak (`ba41da31a` / `2e3c7d145`), every frozen Stage 1 bar and Bench v2.3 target passed (`25.4 ms` @40, `3,185.8 ms` @300, `26.8 MiB` RSS, `3.6e-14` max conservation error, `H 11.9/20.3/22.0/23.4 m`, `DBH 42.3/123.4/175.1/213.8 cm`, `Sprd 21.5/23.0/24.1 m`, `300/120 = 1.124`, `LAI 3.0/2.3`, `Mech 0.2%`, `scarce 121..200 = 3.5 yr`, `Exud 8.5%`, `Left 0.2%`, `0/12` collapses across all 14 perturbation cases). On 12-seed Norway spruce @40, every bar passed mid-range (`35.3 ms`, `H 12.4 m`, `Sprd 6.1 m`, `DBH 31.3 cm`, `Leaf 194.6 m^2`, `LAI 6.7`). Fable 5.2 R2 audit returned `VERDICT: SHIP` (`FABLE-REVIEW-2.md`).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: c37fef1ba, 053ef53c4, 1e864e702, ba41da31a, 1b3de2a27, 10dcd6427, 2e3c7d145
- Tests: cargo test --release (8/8 pass), cargo run --release -- oak (12 seeds), cargo run --release -- spruce (12 seeds), cargo run --release -- perturb (14 cases x 12 seeds), cargo run --release --features stills -- stills (30 PNGs -> 3 sheets), Fable 5.2 R2 audit (VERDICT: SHIP)
- PRs: