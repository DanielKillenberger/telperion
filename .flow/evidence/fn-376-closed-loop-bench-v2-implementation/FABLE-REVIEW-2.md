# Fable 5.2 review, round 2: `fn-376-closed-loop-bench-v2-implementation`

All six R1 findings are closed at `05f633286`. The results doc now reports the run against the frozen bars, lists every delta I could find, and says plainly what the run does not show.

SHIP here means the evidence is accurate and ready for the owner. It does not mean the bench passed. Under the frozen protocol the result is still KILL unless the owner waives it (`BENCH-V2-RESULTS.md` §7.1).

**What I ran:**
- `cargo test --release` in `bench/` passes 6 of 6 in 3.78 s.
- I re-ran `oak`, `spruce` and `perturb` from HEAD. Every non-timing column, the band line, the null-salt line and all 14 shift lines match the raw logs; only timings and peak RSS differ (14.7, 6.1 and 25.1 MiB).
- A script compared all 362 table cells in §4 and §5 with the raw logs: 0 mismatches.
- Three mutation tests on a scratch copy in `/tmp`, described under finding 3.
- I viewed all three sheets and compared six cells pixel-wise with `raw/stills-v22-14m`.
- `flowctl validate` returns valid.

**What I did not run:** the stills render (it needs the GPU queue). The sheets' provenance rests on the log, on `bench/` being identical between `612db620f` and HEAD, and on the pixel comparison.

## R1 findings

| # | Finding | Result | Basis |
|---|---|---|---|
| 1 | Frozen scorecard and disposition | PASS | §4.1 matches `fn-373/BENCH-DESIGN.md:348-358` on every numeric bar and kill line, at oak 40, 120, 200 and 300 and spruce 40. Slenderness 51.1 is PASS against 20 to 60. Heights 20.2 m at 200 and 20.8 m at 300 are both MISS. Added diagnostics sit apart in §4.2. The kill rule against "continue pushing" is an open owner decision in §1.3 and §7.1. |
| 2 | Undocumented deltas and the 14 m camera | PASS | `adapter.rs:363-368` restores `(8.0, 14.0)` and cites `fn-351/LOAD-WOOD-RESULT.md:114`, which reads 14 m. Age-40 sheet cells match the 14 m stills (RMSE 0.008 to 0.014) and not the 18 m ones (0.03 to 0.09). The log shows 360.8 MiB. §2 now lists the salt, the epicormic gate, the solver stops and the foliage sizing. Every constant and trait in `traits.rs` equals the design table or has a §2 row. Stale comments are gone. Largest file is 396 lines. |
| 3 | R2 tests 4 and 6 | PASS | Test 4 asserts `size_of::<Segment>() == 128`, sidecar uniqueness, and a controlled off-main-stem branch with no living apex that stays alive with `bare_years == 0` for 6 sunlit years, then dies in the second bare year under shade. Test 6 runs `run_pass2a_summer` on pipe-only and 3x sapwood arenas. Mutations: reading leaf after litterfall fails test 4 at line 234; never shedding fails it at line 264; pipe-only `s_eff` fails test 6 at line 365. |
| 4 | `gamma` honesty | PASS | Band medians are 27.5, 16.5, 0.0 and 0.0. I printed the per-seed counts: all 12 seeds have zero scarce years after age 120. `paired_abs` uses the null-salt statistic. §1.4, §4.2 ("PARTIAL, juvenile only") and §5 finding 2 all say mature exercise is not demonstrated. |
| 5 | Calibration against validation | PASS | §1.1 gives v2.0's 65.2 cm and 370.5 cm DBH against the kill lines, on seed 1001. §1.2 calls v2.2 a calibrated fit and names the unsourced `p_max` cut, 0.58x oak and 0.76x spruce. Both ratios check against the code. |
| 6 | Prose numbers and provenance | PASS | Every prose number I traced matches its log. All five v2.2 logs post-date `612db620f` (22:02:27); the v2.0 trace carries `5c302ad26`'s timestamp. Zero em dashes. The R1 claims without logs are removed. The oak LAI shortfall (1.3 and 0.8 against 2.5 to 7.7) is in §1.4 and §4.2. |

## Non-blocking corrections

None changes a bar, a table number or the owner's decision.

- **Spruce foliage scale (§2 stills row):** "draws at least 1.56x modelled leaf area" holds for oak, where the scale is 1.30 and the drawn area 1.69x. On spruce the 320,000-instance cap binds and the scale clamps at 4.0. With the preset's 18 mm by 1.5 mm needle, that draws about 0.64x the modelled area. This is my estimate from the preset size; I did not measure `elem_area`. My R1 wording made the same mistake.
- **Spruce is cropped:** the 15.3 m spruce overflows the 14 m frame, so the leader leaves the top of all three leafed cells. §6 should say so.
- **Age-200 frame:** `LOAD-WOOD-RESULT.md:114` names frames for 40, 120 and 300 only. "Exact framing on all four ages" overstates it; 200 borrows the 300 frame.
- **Two untested attributions:** "reflecting juvenile-year stochastic branching divergence" (§5 finding 2) and "stops outer-twig epicormic cascade" as the cause of 146,040 segments (§2). Neither has a log; reword as "consistent with".
- **§5 finding 2:** "only `paired_abs` on spread exceeds 1.30%" is not quite right; the `med_shift` spread values, 2.19% and 1.77%, exceed it too.
- **§7.1:** it names the one-iteration cap but not the other frozen clause, that a kill-line breach on the first run is an immediate KILL. v2.0's 12-seed median was never measured, so that breach rests on seed 1001.
- **Spec wording:** acceptance R1 says "verbatim". That holds only for `5c302ad26`; HEAD is a documented departure, which owner decision 1 already covers.
- **Line references:** `adapter.rs:368` is now 365, and `203-252` is 203-248.
- **Queue claim:** "inside `telperion-heavy 8 --threads 4`" cannot be checked from the raw logs; they carry no queue banner.

## Sheets

Oak at 40 is a central pole with horizontal tiers and reads conifer-like when leafed. At 120 to 300 thin boughs sit on a thick trunk under a sparse crown. §6 says both. The spruce reads as an excurrent spire. The verdict on form is the owner's.

**Friction:** the `flow-next-prose` skill was denied by permissions, so I followed R1's format. My `oak` re-run rebuilt `bench/target` without the `stills` feature. My scratch files in `/tmp` are removed and the worktree is unchanged.

VERDICT: SHIP
