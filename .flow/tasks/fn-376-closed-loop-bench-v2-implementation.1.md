---
satisfies: [R1, R2, R3, R4]
---
# fn-376-closed-loop-bench-v2-implementation.1 Implement Bench v2 verbatim, run 12-seed oak/spruce & 7-lever sweeps, render stills, and pass Fable 5.2 audit

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Implemented closed-loop growth-unit bench v2 (`bench/src/`, 16 modules, max 396 lines, 128-byte `Segment` + flat `Vec<Cohort>` sidecar, zero species branches, zero edits outside `bench/` and `.flow/`). Passing `6 / 6` strengthened R2 unit tests (`cargo test --release`), full 12-seed oak (`46.7 ms` age 40, `4,008.1 ms` age 300, `13.4 MiB` RSS, `<= 4.1e-14` conservation), 12-seed spruce (`31.4 ms` age 40, `6.4 MiB` RSS, all frozen bars pass), 7-lever 1.3x perturbation suite (`0 / 12` collapses across 168 age-300 runs), and 30 bare + leafed PR #163 stills stitched into three comparison sheets. Audited by Fable 5.2 across R1 (`NEEDS_WORK`, 6 blocking closed) and R2 (`SHIP`, `FABLE-REVIEW-2.md`). Open owner decisions on frozen kill-rule waiver and visual form recorded in `BENCH-V2-RESULTS.md` §7.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 5c302ad26, 18bd1290a, 364f66860, 72ec5b27d, 5ab4eb24c, 612db620f, 05f633286, 01c16234b
- Tests: cd bench && cargo test --release (6/6 passed), cd bench && cargo run --release -- oak (12 seeds, ages 40/120/200/300), cd bench && cargo run --release -- spruce (12 seeds, ages 20/40), cd bench && cargo run --release -- perturb (null-salt + 7 levers x1.3 and /1.3 on 12 oak seeds @300), cd bench && cargo run --release --features stills -- stills (30 PNGs -> 3 sheets)
- PRs: