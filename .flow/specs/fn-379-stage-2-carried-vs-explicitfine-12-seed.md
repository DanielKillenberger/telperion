# Stage 2 Carried vs ExplicitFine 12-seed equivalence control

Child 2 of goal spec `fn-377-closed-loop-bench-overnight-goal` targeting **G4** (Stage 2 counted fine-shoot economy validation against an explicit fine-shoot control on the Bench v2.3 continuous engine).

## Context

In `Carried` mode (`fn-376` / `fn-378`), each structural bearer segment carries fine shoots as `(birth_year, shoot_count, leaf_area, wood_vol)` cohorts deposited and sampled at the bearer's midpoint (`s.midpoint_v3()`). Stage 2 tests whether that counted-cohort economy matches an explicit fine-shoot control (`ExplicitFine`) where every fine shoot occupies its own deterministic keyed 3D leaf-centroid midpoint (`0.5 * fine_shoot_len_m`, matching `Carried`'s bearer midpoint convention; host ratification 23 Nov 2026), deposits its own leaf area into the 0.5 m cell-centered `LightField`, photosynthesizes using the light sampled at that point, and undergoes per-shoot break-even turnover. A distal-tip (`1.0 * fine_shoot_len_m`) sensitivity row is also reported alongside the ratified midpoint control so both definitions are transparent.

## Acceptance Criteria

- **C1 (Clean zero-branch ExplicitFine control):** Implement `ExplicitFine` mode cleanly inside `.worktrees/bench/bench/src/` (all `.rs` files strictly `< 400` lines, zero species enums/branches, zero edits outside `bench/` and `.flow/`). Reuse the exact same `Traits`, `ModelConstants`, `LightField`, `mechanics::solve_sections`, `sag_tree`, and Pass 3/4 solver, differing ONLY in explicit per-shoot keyed sample positions (`0.5 * fine_shoot_len_m` ratified leaf-centroid midpoint, plus `1.0 * fine_shoot_len_m` distal-tip sensitivity check) for light deposit, summer gross assimilation, and per-shoot break-even turnover. Include a focused unit test verifying exact conservation (`< 1e-6`), zero-offset identity (`ExplicitFine` with `fine_shoot_len_m = 0` and zero-length bearer matches `Carried` to `< 1e-12`), and non-zero spatial offset behavior.
- **C2 (12-seed oak Stage 2 comparison at ages 40 and 120):** Add CLI command `control` running all 12 oak seeds (`1001..=1012`) at ages 40 and 120 for:
  1. `Carried (salt 0)` (baseline)
  2. `Carried (salt 1)` (null-salt noise baseline)
  3. `ExplicitFine (midpoint, 0.5*L)` (ratified control)
  4. `ExplicitFine (distal tip, 1.0*L)` (sensitivity check)
  Report 12-seed medians, median % shifts, paired signed & absolute per-seed median % differences, conservation errors (`< 1e-5`), and runtime + RSS in verbatim post-commit log `.flow/evidence/<spec>/raw/stage2-control.txt`.
- **C3 (G4 equivalence bar):** At both ages 40 and 120, 12-seed medians of height, DBH, spread, and leaf area match within `5%` AND paired per-seed median absolute differences stay within `max(5%, 2 * null_noise)` (`drift_120` does not diverge `> 2 * drift_40` above `5%`). If any metric exceeds the bar, diagnose the physical root cause honestly and either resolve a genuine mismatch or record the exact finding.
- **C4 (Fable 5.2 audit):** Write `STAGE2-CONTROL-RESULTS.md` matching verbatim post-commit logs, commit, and pass independent Fable 5.2 audit (`claude-fable-5-2` at `--effort high` inside `telperion-heavy 8 --threads 2`) returning `VERDICT: SHIP`.

## Boundaries

- Local bench path only: commit straight onto `fn-376-closed-loop-bench-v2-implementation`; never push, never open a PR, never edit outside `.worktrees/bench/bench/` and `.worktrees/bench/.flow/`.
