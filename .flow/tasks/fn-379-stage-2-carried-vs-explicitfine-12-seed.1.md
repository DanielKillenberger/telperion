# fn-379-stage-2-carried-vs-explicitfine-12-seed.1 Implement ExplicitFine control, run 12-seed Stage 2 comparison, and pass Fable 5.2 audit

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Stage 2 Carried vs ExplicitFine 12-seed equivalence control completed (`b487f3f0a`) with Fable 5.2 R2 `VERDICT: SHIP`. Under the ratified leaf-centroid midpoint control (`0.5 * fine_shoot_len_m`) on the cell-centered light lattice (`+0.5` cells in `x, y`), every G4 bar passed at both ages 40 and 120 (`Age 40` paired abs `<= 3.32%`, `Age 120` paired abs `<= 2.98%`, `Carried` 2.0x faster @40 and 1.55x faster @120). Distal-tip sensitivity (`1.0 * L`, narrow 0.08-1.19 pp misses on 3 cells) and the Stage 3 production origin-anchored lattice requirement are recorded transparently, and all post-commit G2/G3 oak, spruce, and 14-case perturb rechecks pass (`0/12` collapses, `9/9` release tests).

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 9a2c435bf, b547c3e11, d8985f19f, b487f3f0a, 0e9e07a44
- Tests: cargo test --release (9/9 pass), cargo run --release -- control (12 oak seeds @40 & @120, mid + tip), cargo run --release -- oak (12 seeds recheck), cargo run --release -- spruce (12 seeds recheck), cargo run --release -- perturb (14 cases x 12 seeds recheck), Fable 5.2 R2 audit (VERDICT: SHIP)
- PRs: