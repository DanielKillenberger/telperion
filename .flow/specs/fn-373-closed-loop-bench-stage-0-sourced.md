# Closed-loop bench stage 0: sourced physiology, paper design and review

## Conversation Evidence

> user (22 Nov 2026): "i agree with you. What's the core idea of how we get there? and also explain how we keep the property of the continuous tree space which needs to be extendable to any other tree species down the line."
> user (22 Nov 2026): "1 yes / 2 yes with one caveat: since models are very strong now (incl. you) flow-next recommends no plan specs => just one task per spec."

Owner approved Choice 2 (hold 0.2.0 on the 16 Nov website bar, keep 0.1.4 on npm and the site, run a kill-gated standalone closed-loop growth-unit bench with Choice 1 as fallback) and handed execution to pane 2 as chained no-plan specs (`ALIGN-2026-11-22.md`, `RULINGS.md`).

## Goal & Context

Stage 0 of the standalone closed-loop bench verifies the ecophysiological inputs and mathematical design on paper before writing a line of Rust or touching `telperion-space`. It prevents the failure mode seen in `fn-372` (unsound crown algebra discovered only after coding) by grounding every physical constant in full-text literature, working out carbon and wood budgets at ages 40, 120, 200, and 300 on paper, freezing pass and kill bars, and passing a read-only `codex` review inside `telperion-heavy`.

## Acceptance Criteria

- **R1 (Full-text physiological table):** `.flow/evidence/<spec>/BENCH-SOURCES.md` records every physiological and mechanical constant required by the closed-loop bench for Oregon white oak (*Quercus garryana*, using checked *Q. robur*/*Q. alba* substitutes only where *Q. garryana* lacks a measurement, explicitly tagged) and Norway spruce (*Picea abies*): annual photosynthetic carbon gain / light response, Beer-Lambert extinction, LMA/SLA, leaf longevity, sapwood-to-leaf ratio, sapwood ring count, live sapwood maintenance respiration, dry wood density, green wood density/MOR/MOE, wood carbon fraction, wood and leaf construction cost, epicormic bud stock and longevity, plus target height/DBH/spread/slenderness ranges. Every entry names its source, URL/DOI, and read depth (`[full text]`, `[secondary]`, `[abstract]`, or `[estimate]`).
- **R2 (Written design and paper arithmetic):** `.flow/evidence/<spec>/BENCH-DESIGN.md` specifies the flat growth-unit arena, the 5-pass closed-loop yearly cycle (0.5 m light lattice, carbon income with path-length + height hydraulic conductance, branch-level full path-cost break-even, frozen annual retirement snapshot + safeguarded mechanical self-weight sizing, non-compounding bottom-up sink-weight allocation + two-sided scale solve, bearer-carried foliage state + dormant-bud release), the unrigged explicit-vs-carried internal control, and the code-verified output adapter into `telperion_core::mesh::TreeMesh` for `telperion_render::Renderer::submit_at` stills. Paper arithmetic works out expected carbon balance, wood volume, DBH, height, crown spread, and leaf area for oak at ages 40, 120, 200, and 300 and Norway spruce at 40 against R1's ranges.
- **R3 (Frozen estimates and kill bars):** Every non-trait model constant is listed explicitly, with the three primary perturbation choices ($\alpha_p$, $\gamma$, $r_{\text{wake}}$) under a frozen 1.3x perturbation stability bar. Frozen numeric pass, iterate (max 1), and kill lines for Stages 1, 2, and 3 are recorded before any bench code exists (`< 50 ms` native single-thread at age 40 for oak and spruce, 12-seed explicit-vs-carried control medians within 5% and paired per-seed control against a null-salt run at ages 40 and 120, source-derived DBH/height/spread/slenderness bounds, and owner eye on stills).
- **R4 (Independent design review):** Independent read-only reviews (Codex + Fable 5.2, per owner request) inside `telperion-heavy 8 --threads 2` audit `BENCH-SOURCES.md`, `BENCH-DESIGN.md`, and `raw/paper_check.py` for conservation laws, unit consistency, hidden per-species tuning, and numerical stability. Blocking findings are resolved and re-verified before Stage 1 starts; unresolvable flaws trigger the Stage 0 kill line before any code is built.

## Boundaries

- Documentation and evidence only: no edits to `crates/`, `src/`, `harness/`, or PR #163.
- No per-species code branches or fitted constants; species enter strictly through the continuous trait vector.
- Stage 1's no-plan spec is minted only if R4 clears.
- Review runs inside `telperion-heavy 8 --threads 2`. Raw review logs stay in ignored `.flow/evidence/<spec>/raw/`.

## Verification

- Verify all arithmetic tables in `BENCH-DESIGN.md` with a deterministic scratch Python check (zero hand-arithmetic drift, addressing `fn-372`'s 5 to 10% hand-math errors).
- Read-only `codex` review receipt stored in `.flow/evidence/<spec>/CODEX-REVIEW.md`.
- `flowctl validate --all` passes.
