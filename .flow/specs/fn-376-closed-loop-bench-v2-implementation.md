# Closed-loop bench v2 implementation: verbatim oak & spruce bench, 7-lever perturbations, and PR #163 stills

## Conversation Evidence

> user (22 Nov 2026): "i don't need a timebox imo you can just continue pushing"
> user (22 Nov 2026): "/flow-next:flow are you using this? also use fable 5.2 to review your stuff"

Follows `fn-375-closed-loop-bench-v2-design-continuous` (Fable 5.2 R3 `SHIP`: `BENCH-V2-DESIGN.md` and `raw/paper_check_v2.py`).

## Goal & Context

Implement `.flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/BENCH-V2-DESIGN.md` verbatim inside `.worktrees/bench/bench` (zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163; zero undocumented constants, switches, or species branches; flat `Vec<Segment>` + flat `Vec<Cohort>` sidecar; every `.rs` file `< 400` lines). Verify all 6 strengthened `R2` unit tests, run the 12-seed oak suite (ages 40, 120, 200, 300), the 7-lever 1.3x perturbation check (verifying active `gamma` exercise), the 12-seed Norway spruce age-40 check on the exact same code path, render bare and leafed stills on PR #163's camera frames for both oak and spruce, and pass independent Fable 5.2 (`claude-fable-5-2` at high effort) audit.

## Acceptance Criteria

- **R1 (Verbatim Bench v2 crate):** Implement `BENCH-V2-DESIGN.md` §3, §4, and §5 verbatim in `.worktrees/bench/bench/src/` with flat `Vec<Segment>` + flat `Vec<Cohort>` sidecar (`[f32; 3]` spatial vectors, `f64` stock/accounting fields), zero per-species branches, zero hidden constants, peak RSS (`VmHWM`) reported on every CLI subcommand (`smoke`, `oak`, `spruce`, `perturb`), and every `.rs` source file strictly `< 400` lines.
- **R2 (All 6 strengthened unit tests):** Passing `cargo test --release` inside `bench/` covering all 6 tests in `BENCH-V2-DESIGN.md` §7.2: (1) all three closed-form cantilever sag loads ($FL^2/(2EI)$, $wL^3/(6EI)$, $M_0L/(EI)$) + `settle_fall`; (2) safeguarded mechanical solver under opposing moments; (3) actual Pass 3 graph subdivision invariance (`< 1e-12`); (4) flat cohort sidecar uniqueness + deciduous apex-aborted branch survival (`>= 5 yr`) and post-shade shedding (`2 yr`); (5) normal, forced-deficit (explicitly asserting `deficit_years > 0`), and forced-insolvency stock & flow conservation (`< 1e-6`); (6) monotonic `N_cap(d)` decline (step `<= 1`) and mechanically-loaded `break_even_c` surcharge.
- **R3 (12-seed oak, 7-lever 1.3x perturbations, and 12-seed spruce measurements):** Run committed binary natively single-threaded (`--release`) saving all raw logs to gitignored `raw/` and recording every diagnostic (timing breakdown, `SolveSections` count, `scarcity_year_share`, `solver_leftover_share`, `exud_share`, `Mech%`, post-sag moment/stress delta, peak RSS, `null_noise` salt check, and 7-lever 1.3x perturbations on `alpha_p`, `beta_hyd`, `gamma`, `r_wake`, `pa_step_mult`, `pa_rate_mult`, `relay_pa_frac`) in `.flow/evidence/<spec>/BENCH-V2-RESULTS.md`.
- **R4 (Bare + leafed PR #163 stills for oak & spruce + Fable 5.2 audit):** Render bare and leafed comparison JPEG sheets inside `telperion-heavy 12 --gpu 2 --threads 4` for oak (ages 40, 120, 200, 300; seeds `1001, 1007, 1012`) and spruce (age 40; seeds `1001, 1007, 1012`), inspect every sheet directly, and pass independent Fable 5.2 (`claude-fable-5-2` at high effort) review inside `telperion-heavy 8 --threads 2`.

## Boundaries

- Zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, or PR #163.
- Work in `.worktrees/bench` on the spec's branch with isolated `bench/target/`.
- Raw logs and single-frame PNGs stay in gitignored `raw/`; commit only source, `BENCH-V2-RESULTS.md`, Fable review receipts, and compact comparison JPEG sheets.

## Verification

- `cargo test --release` inside `bench/` passes all 6 unit tests.
- `wc -l bench/src/*.rs` confirms every file `< 400` lines.
- Committed binary reproduces `BENCH-V2-RESULTS.md` tables against saved `raw/*.txt` logs.
- Fable 5.2 audit receipt records `SHIP`.
- `flowctl validate --spec <spec-id> --json` passes.
