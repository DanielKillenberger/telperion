---
satisfies: [R1, R2, R3, R4]
---
# fn-374-closed-loop-bench-stage-1-standalone.1 Implement Closed-loop bench stage 1: standalone oak bench, 12-seed measurements and stills

## Description
TBD

## Acceptance
Every R-ID in the parent spec's ## Acceptance Criteria is satisfied; judge this task against the spec's criteria directly.

## Done summary
Implemented the standalone closed-loop oak bench in `.worktrees/bench/bench` (isolated `[workspace]` and `bench/target/`, zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163), passed all 6 unit tests (`cargo test --release`), rendered 24 bare and leafed stills on PR #163 camera frames into `sheet-oak-bare.jpg` and `sheet-oak-leafed.jpg`, and recorded the Stage 1 KILL protocol verdict and full deviation table in `STAGE1-RESULTS.md`.

stage: impl-review - ran (R1 NEEDS_WORK -> R2 SHIP; 4 blocking doc findings resolved + 5 final wording fixes applied) (model: claude-fable-5-2)
stage: completion-review - skipped(policy: single-task, per-task SHIP covers spec surface)

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: ee4fb0d11a58d6bd2977dd8934372155bcc94d60, 56437f0b512da7d9c58628122862a1dcb1037c2f, 08e7bdd3ab4a05cd276a91831cce85d45b79b47c
- Tests: cargo test --release (inside bench/: 6 passed, 0 failed)
- PRs: