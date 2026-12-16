---
id: monotonic-parenchyma-taper
title: Monotonic cambial parenchyma taper across seeds
after: [cambial-storage-parenchyma]
---

## Goal

When PR #249 (`be789d4d5`, across-seed botanical diversity) merged on top of PR #250 (`59046bf3c`, cambial water-storage parenchyma), `parenchyma_tests::the_stem_tapers_into_its_boughs_without_a_neck` began failing on `master` in both `core` and `core without geometry` CI jobs at `focus 0.5: 137 at 0.006809805496487452`.

The failure exposes a genuine monotonicity defect in `solve_sections_into_scratch`: cumulative parenchyma deposition can leave a distal segment with a higher parenchyma-to-wood ratio (`st / ts`) and a wider total cross-section (`ts + st`) than its parent. This spec fixes that invariant in `mechanics.rs` and adds multi-seed regression coverage across seeds `1, 7, 13, 42`.

## Acceptance Criteria

- **R1 — monotonic parenchyma taper and load consistency in `solve_sections`.** When `deposit.awake() || !snapshot.st_prev.is_empty()`, `solve_sections_into_scratch` enforces top-down in parent-first order that no living segment's cumulative parenchyma exceeds `min(ts_i * (st_p / ts_p), max(t_p - ts_i, 0))` above its prior-year parenchyma `st_prev`, without shrinking `st_prev` or structural wood `ts_i`, and keeping `t_final[i] >= t_prev[i] + (st_final[i] - st_prev[i])`. When any segment is capped, `solve_sections_into_scratch` tightens that segment's monotonic upper bound (`st_bound`) and re-solves mechanical loads with the post-cap masses (piecewise constant storage above the cap kink) so opposing counterbalancing branches still meet `sigma_work_pa` under the final deposited mass.
- **R2 — exact carbon conservation.** `d_b_wood` and `c_wood` account for each segment's capped parenchyma increment `(st_final[i] - st_prev[i]) * len * rho_st`, preserving `max_eps_flow < 1e-9` and `max_eps_stock < 1e-9` on storing trees across seeds and deficit scaling.
- **R3 — dormant bit-identity.** When `storageParenchyma == 0` and `snapshot.st_prev` is empty, the top-down pass does not run; all 12 shipped presets grow bit-for-bit identically to `be789d4d5`.
- **R4 — multi-seed regression proof.** `the_stem_tapers_into_its_boughs_without_a_neck` tightens every living segment (including twigs under 2 cm) to `ROUNDING` (`1 + 1e-9`), and a multi-seed regression test verifies monotonic radius, monotonic swelling, bough swell retention (`> 0.5`), tissue soundness, and carbon closure (`< 1e-9`) across seeds `1, 7, 13, 42` for both default features and `--no-default-features`.

## Boundaries

- No new catalogue rows, parameters, or wire changes.
- No changes to presets, renderer, shaders, roots, or completed `.flow/specs/cambial-storage-parenchyma.md`.
- No loosened assertions in existing tests.

## Decision Context

- **Measured root cause on `be789d4d5`.** In `pachycaul(12.0, 0.5)` at seed 42, age 50, segment `137` (birth age 25, `r = 6.810 mm`, `ts = 7.287e-5`, `st = 7.282e-5`, `swell = 1.4140`) stands 0.51% wider (`r_rat = 1.005108`) than its parent `119` (birth age 24, `r = 6.775 mm`, `ts = 7.423e-5`, `st = 6.998e-5`, `swell = 1.3938`). Tracing ages 24–50 shows structural wood stayed strictly monotonic (`ts_rat = 0.9908` at age 50, `<= 1.000000` across all 11 tested seeds), but parent `119` laid down its jump from 1 to 2 shoots at age 25 (`gain ≈ 0.658`), whereas child `137` laid down its jump from 2 to 3 shoots at age 29 (`gain ≈ 1.090`, taller column and larger flux share) while `119` only replaced sapwood turnover, pushing `r_rat` to `1.01186` at age 29 and `1.005108` at age 50.
- **Second failure on other seeds.** Sweeping 11 seeds on `be789d4d5` also exposed a main-stem swell inversion on seed 13 at `pachycaul(8.0, 1.0)` (`bole` segments `187 -> 204 -> 220`, `swell` rising `2.5055 -> 2.5101 -> 2.5147`, ratio `1.001861`) caused by smaller parenchyma-free primary birth cores under PR #249's inter-annual climate variation.
- **Why coupled fixed-point mechanical re-solve with top-down cap inside `solve_sections_into_scratch`.** `Deposit::gain` is already strictly decreasing collar-to-tip within any year; the inversion is solely a multi-year integration artifact. Capping `st_final[i]` top-down in strict parent-first arena order (`p < i`) by `min(ts_i * (st_p / ts_p), max(t_p - ts_i, 0))` floored at `st_prev[i]` eliminates both the twig radius overshoot and the bole swell inversion. Because removing storage from a branch can reduce its counterbalance against an opposing limb (Round 1 review S1), whenever any segment is capped the solver records a monotonically non-increasing per-segment upper bound `st_bound[i]` and re-solves with piecewise constant storage mass `st_bound[i]` above `t_kink`, exiting only when `!any_capped` so every segment's mechanical section is solved against final deposited masses. If a slow-converging multi-level opposing chain still tightens a cap after 8 gentle fixed-point passes (Round 2 review S1), only each still-tightening segment is frozen at `st_prev` (Round 3 review S2), guaranteeing finite termination (`<= 7 + n_base` passes) while preserving normal parenchyma deposition and swelling on unrelated branches. Dormant and uncapped trees run one pass with zero extra allocations, and `deficit.rs` convex beta-scaling preserves taper monotonicity.
- **Rejected alternative.** Loosening `parenchyma_tests.rs`'s `1.005` twig tolerance would hide a real geometric and bole-swell defect and violates `AGENTS.md`.
- **Botanical checks (`AGENTS.md`, 2026-12-15).** Zero parameters added; enforces the existing hydraulic-column taper law of cambial parenchyma without restricting organ expression or across-seed macro-structure divergence.

## Open Questions

None.

## Digest

- `[inferred]` R4 tightens the twig radius check from `1.005` to `ROUNDING` (`1 + 1e-9`) and checks monotonic swelling on every living fork as well as the bole.
- Thesis: cap each segment's yearly parenchyma accumulation top-down in `solve_sections_into_scratch` to its parent's storage ratio and section so multi-year growth histories never invert taper or swelling.

| | Criterion | Proof |
|---|---|---|
| R1, R4 | monotonic radius and swell across seeds `1, 7, 13, 42` | `parenchyma_tests` (default + `--no-default-features`) |
| R2 | carbon balance `< 1e-9` | `parenchyma_tests` (`max_eps_flow`, `max_eps_stock`) |
| R3 | dormant zero bit-identity | `a_dormant_deposit_leaves_every_shipped_tree_bit_for_bit`, `crown_tests` |
| Guards | generation-limit inventory synced | `generation_limit_guard` |

In: `mechanics.rs`, `parenchyma_tests.rs`, `docs/generation-limits-inventory.json`, this spec. Out: catalogue, presets, renderer, completed `cambial-storage-parenchyma.md`.
