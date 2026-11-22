---
satisfies: [R1, R2, R3]
---
# fn-375-closed-loop-bench-v2-design-continuous.1 Design and verify closed-loop bench v2 on paper with Fable 5.2 audit

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Designed and paper-verified Closed-Loop Bench v2 (`BENCH-V2-DESIGN.md` and `raw/paper_check_v2.py`) introducing continuous physiological age `pa` with unified vigor `(1 - pa)^(lambda / (1 - lambda))`, dominant-continuation sympodial relay, unified stochastic bearer foliage capacity with smooth exponential bark attenuation, normalized Darcy hydraulics (`alpha_p = 2.0`, `beta_hyd = 0.75`), sourced leaf dark + fine-root maintenance respiration, and actual ancestor sapwood burden in `break_even_c`.

stage: impl-review - ran (R1 NEEDS_WORK -> R2 NEEDS_WORK -> R3 SHIP; all 7 blocking findings resolved + final nits applied) (model: claude-fable-5-2)
stage: completion-review - skipped(policy: single-task, per-task SHIP covers spec surface)

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: e89f1c064c1955b1f2d3273a64a4bc789c6af0f0, b4a8dc033bf5510caca7af7426e504a5a431ee39, f799e9d5621956f86d9a1ceb0644f621bad68cae, 43cc36ad76aed78b2ae0b1d5958e9a700a503ee3
- Tests: python3 .flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/raw/paper_check_v2.py (0 failures)
- PRs: