---
satisfies: [R1, R2, R3, R4]
---
# fn-373-closed-loop-bench-stage-0-sourced.1 Implement Closed-loop bench stage 0: sourced physiology, paper design and review

## Description
TBD

## Acceptance
Every R-ID in the parent spec's ## Acceptance Criteria is satisfied; judge this task against the spec's criteria directly.

## Done summary
Completed Stage 0 sourced physiology (`BENCH-SOURCES.md`), closed-loop growth-unit design (`BENCH-DESIGN.md`), and deterministic 0D/allocation/break-even verification (`raw/paper_check.py`).

Resolved all 9 Codex R1 findings (`CODEX-REVIEW.md`), all 7 Codex R2 findings (`CODEX-REVIEW-2.md`), all 8 Fable 5.2 R1 findings (`FABLE-REVIEW.md`), and the 2 final Fable 5.2 R2 text catches (`FABLE-REVIEW-2.md`: bare-limb shedding reading `A_above_summer == 0` before litterfall, and consistent +/-25% height pass floors with break-even ceilings logged in `raw/paper_check.py`; Fable 5.2 explicitly judged no third full review round needed).

stage: impl-review - ran (Codex R1 NEEDS_WORK -> Codex R2 NEEDS_WORK -> Fable 5.2 R1 NEEDS_WORK -> Fable 5.2 R2 15/15 prior findings RESOLVED + 2 text fixes applied, no 3rd round needed) (model: gpt-6-astra, claude-fable-5-2)

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 37164a32c4bdb98a5e5121dae700c69e9cb64134, 27914add3c8e5882918183eaf64f0431a1b72e3a
- Tests: python3 .flow/evidence/fn-373-closed-loop-bench-stage-0-sourced/raw/paper_check.py
- PRs: