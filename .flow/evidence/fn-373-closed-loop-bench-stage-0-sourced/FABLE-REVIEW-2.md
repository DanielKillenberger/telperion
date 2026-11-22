Verdict:
NEEDS_WORK

All fifteen prior findings are closed, but I found one new event-order hole that would wrongly shed leafy oak branches if built as written. The height pass floors also need settling before the bars freeze. Both are text edits and I don't think they need a third full review round.

I ran `paper_check.py` (exit 0, every §5 table and check reproduces) and read the render, core and sag sources for the two code claims. I edited nothing and ran no cargo builds.

## Checklist

| Finding | Status | Note |
|---|---|---|
| Fable 1 | RESOLVED | `c_est` cancels out of `f_k`, so a sink's share depends only on `e_k^γ · ρ_lat^order`, never on chain depth. |
| Fable 2 | RESOLVED | Pure `BuildProposal(s)`, `Cost(0) = 0`, two-sided solve to `s_sat`; under-funding omits the flush and leaves the apex alive. |
| Fable 3 | RESOLVED | `c_be(L_path)` gates replacement, apex retirement and every sink; I recomputed 0.1516 by hand. |
| Fable 4 | RESOLVED | Snapshot frozen once, peak before litterfall, decay unconditional; same class of hole reappears in step 5 (below). |
| Fable 5 | RESOLVED | Geometric main stem, DBH across z = 1.3 m, primary limbs, epicormic order 1. |
| Fable 6 | RESOLVED | DBH bars are exactly ±25% of White's ranges; spread names its ruling source; height does not follow the stated rule (below). |
| Fable 7 | RESOLVED | Per-shoot light, income and break-even, plus the null-salt run and paired bar. |
| Fable 8 | RESOLVED | Knots are traits; constants table present. |
| Codex 1 | RESOLVED | No second retirement; seed sizing uses a zero-aging snapshot. |
| Codex 2 | RESOLVED | Integer `K` over a deterministic sort; one finalizer on every solvent exit. |
| Codex 3 | RESOLVED | Descendant closure; buds decrement only at commit; best affordable state retained. |
| Codex 4 | RESOLVED | Bracketed solve returns the `F ≥ 0` side, so the returned section carries its final load. |
| Codex 5 | RESOLVED | `Q_eff` coefficients give `FL²/2EI`, `wL³/6EI` and `M₀L/EI`; the settle map matches `sag/turn.rs`. |
| Codex 6 | RESOLVED | One cohort per bearer and year; replacement and expansion slots are disjoint. |
| Codex 7 | RESOLVED | Parent `terminal_alive` cleared on continuation commit. |

The stills adapter claim (Fable warning 10) also holds: `TreeMesh` and `Foliage` have all-public fields, and `submit_at`, `set_family` and `parameters()` are public.

## Remaining blocking flaw

**Bare-limb shedding reads leaf area after litterfall (Pass 2, step 5).**
- Step 4 drops every cohort when `leaf_years = 1`, and replacement is recorded only after step 5.
- Read in order, no oak subtree has living foliage at step 5, so any subtree without a living apex is detached in its second year, even if it is leafy and profitable.
- This hits twigs whose apex aborted and, at the height ceiling, whole top branches, since apexes retire at break-even while their bearers still pay.
- Spruce is unaffected and no conservation test sees it.
- Fix: test `A_above_summer == 0`, which is already computed for the peak update.

## Settle before the bars freeze

**Height pass floors are tighter than the stated ±25% rule, and the design's own law lands on them.**
- The rule gives floors of 7.5, 16.5, 21 and 21 m; the table has 9, 20, 24 and 26 m.
- By my arithmetic, a full-sun top apex stops paying at 31.0 m at age 300 on a straight path, 28.6 m at path/height 1.15 and 26.6 m at 1.3.
- That ceiling is a paper estimate; the real path ratio is unknown until Stage 1.
- The 0D sketch's 29.2 m omits this law, so a healthy tree may spend the stage's one iteration on height.
- Fix: apply the rule to height or state why not, and add the ceiling to `paper_check.py`.

## Pins for the Stage 1 spec (non-blocking)

- **DBH:** the 0D sketch already sits above the pass top at 40, 200 and 300 (50.7 vs 50, 193.1 vs 190, 244.9 vs 240 cm).
- **Sag:** Pass 5 levers must be 3D with `fall` measured from straight down; `settle` is private to `telperion-space`, so the bench reimplements it.
- **Adapter:** the types are reached as `telperion_core::surface::*` and `telperion_core::foliage::*`, not the cited file paths. The curve builder and `build_element` are crate-private, so the adapter fills cluster bounds and errors itself and takes the element from `mesh::drawn`.
- **Leader:** upward steering is keyed on `order == 0`, so a relay leader after an abort climbs by phototropism alone; log main-stem path/height.
- **Unspecified cases:** `C_avail == 0` has no commit path, `dormant_buds` for new segments is unstated, and `null_noise` is undefined.
- **Paper check:** the subdivision assert compares two identical calls, so it tests nothing.
