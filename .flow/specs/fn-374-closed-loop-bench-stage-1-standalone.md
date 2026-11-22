# Closed-loop bench stage 1: standalone oak bench, 12-seed measurements and stills

## Conversation Evidence

> user (22 Nov 2026): "i want you to actually execute on this... flow-next recommends no plan specs => just one task per spec."
> user (22 Nov 2026): "/flow-next:flow are you using this? also use fable 5.2 to review your stuff"

Follows Stage 0 (`fn-373-closed-loop-bench-stage-0-sourced`), whose sourced physiology (`BENCH-SOURCES.md`), mathematical design (`BENCH-DESIGN.md`), and paper arithmetic (`raw/paper_check.py`) cleared Codex R1/R2 and Fable 5.2 R1/R2 reviews.

## Goal & Context

Implement the standalone closed-loop growth-unit bench specified in `.flow/evidence/fn-373-closed-loop-bench-stage-0-sourced/BENCH-DESIGN.md` in an isolated git worktree (`.worktrees/bench`, own `bench/target/`, zero edits to `crates/`, `src/`, `harness/`, or PR #163). Test Oregon white oak across the 12 fixed seeds (`1001..=1012`) at ages 40, 120, 200, and 300, run the 1.3x perturbation check on $\alpha_p$, $\gamma$, and $r_{\text{wake}}$, verify all unit tests and Stage 1 frozen pass/kill bars, render bare and leafed stills on PR #163's camera frames, and present the verdict and stills to the owner.

## Acceptance Criteria

- **R1 (Standalone Rust bench matching `BENCH-DESIGN.md`):** Isolated `bench/` crate in `.worktrees/bench` (zero edits to `crates/`, `src/`, `harness/`, or PR #163; files modular and `< 400` lines each; zero species branches) implementing `Traits`, flat `Vec<Segment>` + `Vec<Cohort>` arena, 0.5 m 9-direction Beer-Lambert light lattice, pure `SolveSections` with safeguarded bracketed mechanical sizing, 5-pass closed-loop yearly cycle (branch-level full path-cost break-even, frozen annual snapshot, summer peak update, unconditional bud decay, continuous `leaf_years`, realizable integer deficit replacement, non-compounding bottom-up sink weights, pure `BuildProposal(s)` + two-sided `s >= 0` solve, commit-only mutation, unified `FinalizeReserveAndExude`), and Pass 5 integrated Euler-Bernoulli sag with `sag/turn.rs` hanging-settle map.
- **R2 (Unit tests):** Passing unit tests inside `bench/` proving: (a) flow and arena-recomputed stock carbon conservation `< 1e-6` on oak 40, oak 300, forced deficit, and forced insolvency; (b) integrated cantilever sag matches closed-form $F L^2/(2EI)$, $w L^3/(6EI)$, and $M_0 L/(EI)$ and never swings past vertical; (c) safeguarded mechanical solver converges under opposing distal/own moments with stress `<= 1.001 * sigma_work`; (d) non-compounding subdivision invariance, disjoint same-year cohort slots, and bare-limb shedding uses `A_above_summer == 0`.
- **R3 (12-seed oak measurements + 1.3x perturbation + Stage 1 diagnostics):** Run seeds `1001..=1012` natively single-threaded (`--release`) at ages 40, 120, 200, and 300, plus 1.3x and /1.3 perturbations on $\alpha_p$, $\gamma$, and $r_{\text{wake}}$ at age 300. Record full results and Stage 1 instrumentation (timing breakdown, `SolveSections` count, pre-vs-post-sag moment/stress delta, pipe-vs-load binding share, exudation share, crown LAI, main-stem path/height tortuosity) in `.flow/evidence/<spec>/STAGE1-RESULTS.md` against every frozen pass/iterate/kill bar in `BENCH-DESIGN.md` §6 (at most 1 allowed iteration if a pass bar misses without breaching a kill line).
- **R4 (Stills on PR #163 camera + Fable 5.2 review):** Adapt sagged bench trees into `telperion_core::mesh::TreeMesh` and render bare + leafed stills at ages 40, 120, 200, and 300 (seeds 1001, 1007, 1012) on PR #163's exact camera frames inside `telperion-heavy 12 --gpu 2 --threads 4` into comparison sheets for owner visual inspection. Run independent Fable 5.2 (`claude-fable-5-2` at high effort) code and results review inside `telperion-heavy 8 --threads 2`.

## Boundaries

- Zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163.
- Isolated worktree `.worktrees/bench` with its own `bench/target/` directory (never shares `target/` with any other checkout).
- Raw run outputs and single-frame PNGs stay in gitignored `.flow/evidence/<spec>/raw/`; commit only `STAGE1-RESULTS.md`, review receipts, and compact comparison JPEG sheets.
- Stage 2's no-plan spec is minted only if Stage 1 clears all numeric bars and owner eye on stills.

## Verification

- `cargo test --release` inside `bench/` passes all unit tests.
- `STAGE1-RESULTS.md` records measured 12-seed tables, 1.3x perturbation tables, and exact PASS / ITERATE / KILL disposition.
- Bare + leafed comparison JPEG sheets viewed by host and presented to owner.
- Fable 5.2 review receipt saved in `.flow/evidence/<spec>/FABLE-REVIEW.md`.
- `flowctl validate --spec <spec-id>` passes.
