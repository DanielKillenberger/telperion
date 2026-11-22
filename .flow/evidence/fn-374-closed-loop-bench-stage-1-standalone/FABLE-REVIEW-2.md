# Fable 5.2 round 2: fn-374 Stage 1 results

## Verdict: `SHIP`

All four blocking findings are resolved, and `STAGE1-RESULTS.md` now presents the KILL as a protocol outcome rather than a finding about the Stage 0 architecture. One new claim in the revision has no evidence behind it and needs a short wording fix before `fn-374.1` closes; it does not need a third round.

## Blocking findings

| # | Finding | Status | Check |
|---|---|---|---|
| 1 | Results misstate what was tested | `RESOLVED` | §1.1 carries all nine deviation rows from round 1. The disposition says the unmodified Stage 0 set "never completed a recorded 12-seed run". |
| 2 | Protocol not followed as recorded | `RESOLVED` | §1.2 records all four sub-points: Run 1 already tuned, the bundled changes, the 3-seed smoke, and my seed-1001 spot check. |
| 3 | Run 1 not reproducible | `RESOLVED` | §1.2 items 2 and 3 say the code state was overwritten and no Run 1 stills exist. On disk, every file in `raw/stills/` is stamped 18:30, which is Iteration 1. |
| 4 | Root cause wording | `RESOLVED` | §5 separates measured facts from hypotheses. "Bimodal trap" and "single-axis closed-loop model" are gone, and the three competing mechanisms are listed as hypotheses. |

## Checks against the binary and raw logs

- **`bench/` is unchanged.** `git diff ee4fb0d11 HEAD -- bench` is empty and the tree is clean.
- **`raw/iter1-smoke.txt` is a real rerun.** Its deterministic columns match the table originally committed at `ee4fb0d11` exactly, while the timings differ by about 1% (21,822 ms against 22,035 ms at age 300). The §4 table was updated to the rerun's timings and matches the log cell for cell.
- **Run 1 tables match their logs.** §3.1 and §3.2 agree with `raw/oak-12seed.txt` and `raw/perturb-12seed.txt`, including 5,752 segments, 14.4 MiB and ratio 1.035.
- **Unit tests match.** `raw/unit-tests.txt` shows 6 passed in 22.37 s.
- **The verdict table agrees with the frozen bars** in `BENCH-DESIGN.md` §6 for every row I checked: height, DBH, spread, slenderness and timing.
- **Non-blocking notes are recorded:** the R2 test gaps, γ as "not exercised", the flow identity by construction, and the 17.2 to 17.8 MPa post-sag stress.

## Remaining discrepancies

1. **The literal-prototype numbers have no evidence.** §1.1 states that a literal prototype reached 182,027 segments, 4.58 s, LAI 16.21 and DBH 108.6 cm at age 40, and 414 s at age 300. No raw log, commit or seed count backs them; they appear only in this document. Label them as unrecorded bring-up observations.
2. **§1.2 item 1 contradicts §1.1.** Its heading says "Unmodified Stage 0 was never run", while its own sentence says the literal prototype "timed out at 414 s". The accurate statement is that it was run unrecorded and never as a 12-seed suite.
3. **Those numbers undercut §5.2 item 3.** If they are right, a literal 12-seed run costs about two hours single-thread, not minutes, and would breach the 30 s time kill line and the age-40 DBH kill line (65 cm) on its first run. My round 1 "it takes minutes" was an unmeasured estimate. The "cheapest diagnostic" line should carry that cost, or the prototype should be rerun once with a log.
4. **The Iteration 1 visual row reads `FAIL` on an owner's-eye bar.** The owner has not seen the sheets; that reading is the host's and mine. The KILL does not depend on it, since both numeric kill lines are breached.
5. **Iteration 1 peak RSS was never measured.** The `smoke` command does not print it, so the age-300 bar's RSS half (pass below 1 GiB) is open for the committed binary.

No files were modified.
