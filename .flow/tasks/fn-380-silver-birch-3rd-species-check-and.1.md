# fn-380-silver-birch-3rd-species-check-and.1 Add sourced birch traits, run 12-seed suite, render unified stills, refresh viewer, and pass Fable 5.2 audit

## Description
TBD

## Acceptance
- [ ] TBD

## Done summary
Silver birch (*Betula pendula*) third-species check completed on the exact same zero-branch continuous engine (`95c163b8b`, comment fix `60a872bb9`) with Fable 5.2 R3 `VERDICT: SHIP`. All 44 birch traits are partitioned in `BIRCH-RESULTS.md` (`11` sourced from `silver-birch.values` / `BENCH-SOURCES.md`, `12` inherited oak/shared defaults, `21` bench-calibrated/unverified estimates). On 12 seeds @40: `31.0 ms` (`< 50 ms`), `H 14.8 m`, `DBH 35.5 cm`, `Sprd 8.1 m`, `Leaf 159.0 m^2`, `LAI 3.0`, `Mech 0.3%`, `0/12` collapses, `5.1 MiB` RSS, `MaxEps 5.6e-15`, `10/10` release tests passing, `0` warnings. All 36 unified 3-species stills were rendered from `95c163b8b`, viewed directly, and served side-by-side with PR #163 on `http://127.0.0.1:8766/raw/viewer.html`.

stage: plan-sync - skipped(config: planSync.enabled != true)
## Evidence
- Commits: 437d7a130, af822a853, d2658d6d7, 95c163b8b, 764625e73, 60a872bb9
- Tests: cargo test --release (10/10 pass), cargo run --release -- birch (12 seeds @20 & @40), cargo run --release --features stills -- stills (36 PNGs -> 4 unified sheets), Fable 5.2 R3 audit (VERDICT: SHIP), live viewer HTTP 200 verification
- PRs: