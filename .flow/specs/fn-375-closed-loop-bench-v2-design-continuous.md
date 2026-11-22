# Closed-loop bench v2 design: continuous physiological age, sourced respiration, and actual path sapwood cost

## Conversation Evidence

> user (22 Nov 2026): "so you have indication that we could grow 40yo trees in 12ms and 300 yo in 1.56s then why are we moving it to .3?"
> user (22 Nov 2026): "i don't need a timebox imo you can just continue pushing"
> user (22 Nov 2026): "/flow-next:flow are you using this? also use fable 5.2 to review your stuff"

Follows Stage 0 (`fn-373-closed-loop-bench-stage-0-sourced`) and Stage 1 (`fn-374-closed-loop-bench-stage-1-standalone`), where the standalone growth-unit arena proved `12.0 ms` at age 40 and `1.56 s` at age 300 (`14.4 MiB` RSS) at `5,752` segments, while revealing four missing mechanisms in the Stage 0 design (unbounded branching/elongation of outer axes, 3x horizontal hydraulic free ride at `alpha_p = 0.5`, absent leaf/fine-root maintenance respiration, and pipe-only break-even ignoring actual load sapwood).

## Goal & Context

Design and verify on paper the Bench v2 closed-loop growth-unit equations before modifying any bench Rust code. Every mechanism must belong to one continuous botanical tree space (zero species enums or branches, zero binary switches, zero artificial segment or order caps) and satisfy Fable 5.2's independent audit before Bench v2 implementation begins in the next chained spec.

## Acceptance Criteria

- **R1 (Complete zero-deviation design doc `BENCH-V2-DESIGN.md`):** Write `.flow/evidence/<spec>/BENCH-V2-DESIGN.md` specifying all sourced physiological deltas (citing `fn-373/BENCH-SOURCES.md` plus full-text verified `PMC6980561` dark leaf respiration, `PMC7888599` fine-root maintenance respiration, `PMC2802949` Barthélémy & Caraglio 2007 physiological age, and `fn-351/LIMB-SOURCES.md` / `RENEWAL-SOURCES.md`), the complete `Traits` and `ModelConstants` tables with zero hidden constants, continuous physiological age `pa` in `[0, 1]` with unified vigor `(1 - pa)^(lambda / (1 - lambda))`, sympodial relay, determinate carried fine-twig sprays with smooth exponential bark attenuation `exp(-d / d_bark)`, normalized Darcy hydraulics (`alpha_p = 2.0`), actual ancestor sapwood burden in `break_even_c`, saturated phototropism, flat `Vec<Segment>` + flat `Vec<Cohort>` sidecar layout (`< 400` lines/file), strict zero-deviation implementation contract, complete `R2` unit test contract (closing all 5 Stage 1 test gaps plus peak RSS reporting on all CLI modes), and frozen pass/kill bars (including active `gamma` exercise).
- **R2 (Paper verification script `raw/paper_check_v2.py`):** Write and run `.flow/evidence/<spec>/raw/paper_check_v2.py` verifying: (a) exact stock and flow carbon conservation `< 1e-12` with leaf+fine-root maintenance respiration; (b) vertical height ceiling and horizontal limb reach ceiling; (c) continuous PA axis lengths and unshaded structural segment-count upper bounds across Oregon white oak (ages 40, 120, 200, 300), Norway spruce (20, 40, 80), and silver birch (20, 40, 80); (d) 0D oak and spruce carbon-balance trajectories confirming carbon scarcity (`Exud -> 0`) at oak maturity; (e) non-compounding subdivision invariance and 1.3x perturbation sweeps.
- **R3 (Independent Fable 5.2 review -> `SHIP`):** Run `claude-fable-5-2` at high effort inside `telperion-heavy 8 --threads 2` auditing `BENCH-V2-DESIGN.md` and `raw/paper_check_v2.py` for mathematical soundness, conservation, continuous tree-space generality, and absence of hidden switches or contradictions. Resolve every blocking finding until Fable 5.2 returns `SHIP`.

## Boundaries

- Zero edits to `crates/`, `src/`, `harness/`, root `Cargo.toml`, `bench/src/`, or PR #163 in this design spec.
- Work strictly on branch `fn-375-closed-loop-bench-v2-design-continuous` inside `.worktrees/bench`.
- No bench Rust code is written until `fn-375-closed-loop-bench-v2-design-continuous` clears Fable 5.2 `SHIP`.

## Verification

- `python3 .flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/raw/paper_check_v2.py` runs cleanly with zero conservation or assertion failures.
- `.flow/evidence/fn-375-closed-loop-bench-v2-design-continuous/FABLE-REVIEW.md` (and `FABLE-REVIEW-2.md` if needed) records `SHIP` from `claude-fable-5-2`.
- `flowctl validate --spec fn-375-closed-loop-bench-v2-design-continuous --json` passes.
