# R2 audit: fn-380 Silver birch (code `95c163b8b`, HEAD `764625e73`)

Every R1 item is fixed and reproduces, but the fix introduced one new wrong citation in the sourced table, so this round does not ship. The repair is two lines of text and changes no number.

## Blocking

**N1. `carbon_fraction = 0.472` is attributed to a paper the repo does not cite.** (`bench/src/presets.rs:110`; `BIRCH-RESULTS.md:17`)
- Both say "Thomas & Martin 2012" and point at `fn-373/BENCH-SOURCES.md:23`.
- That line cites Martin et al. 2021, *Nat. Commun.*, `PMC7873216`, DOI `10.1038/s41467-021-21149-9`, Table 1.
- "Thomas" appears nowhere else in `bench/` or the fn-373 to fn-380 evidence and specs; the only other hit is the R2 dispatch prompt.
- The value and the line pointer are right; only the author and year are wrong. This is the same defect class as R1's B2 (an unchecked attribution on a row labelled sourced).
- Fix: replace the name in both places with "Martin et al. 2021".
- The `presets.rs` edit is comment-only but moves the SHA. Either rerun the three logs (under a minute in total) or state that the logs are from `95c163b8b` and the later commit is comment-only.

## R1 items, all fixed

- **B1:** `working_stress_mpa = 14.0`, stated as the bench MOR / 4.5 rule on an assumed ~63 MPa green MOR, and marked unverified in both the doc comment and §1.3.
- **B2:** `carbon_fraction = 0.472` and `lma_c = 0.0348` (0.472 / 13.55 = 0.03483). `rho_dry = 510` is marked an unverified estimate and no longer attributed to `silver-birch.values`.
- **B3:** a script over `Traits::birch()` finds 44 fields, each in exactly one group (11 + 12 + 21), with none missing or duplicated.
  - Every value printed in §1 equals the code.
  - All 12 inherited fields equal `Traits::oak()`.
  - The dormancy claim for the four interpolation endpoints holds at `traits.rs:185-194`.
  - All seven `silver-birch.values` line citations and `BENCH-SOURCES.md:22` land on the stated content.
- **Code diff:** `af822a853..HEAD` under `bench/` is `presets.rs` only: three values and the doc comment. Oak and spruce rows are untouched.
- **Logs:** all three carry a `telperion-heavy` banner (03:45:01, 03:45:06, 03:45:09). The first shares its second with the commit, so timestamps alone do not order them; reproduction does.
  - Rerun at HEAD: 10/10 tests pass and `cargo check --release --all-targets --all-features` gives 0 warnings.
  - Every non-timing birch column is identical to the log. Runtime was 31.1 ms against 31.0, and peak RSS 4.3 MiB against 5.1.
  - All 36 re-rendered stills hash identically to `raw/stills-final/`.
- **Numbers:** §2 and §3 match the logs digit for digit, including the curve-point and leaf-instance ranges and the 400.4 MiB stills peak. The viewer's birch row and caption match too. No pre-fix value or SHA remains in the results, viewer, code or spec.
- **§3 visuals:** I viewed all four sheets.
  - Birch: seed 1012 arcs about 30° off vertical, seed 1001 leans, and the fine twigs read as ascending feathery sprays.
  - Oak: the age-40 seed 1007 leader reaches the top edge of the 14 m frame.
  - Spruce: all three leaders end in hooked tips, and the upper tiers are separated with the trunk visible between them.
- **Viewer:** `viewer.html` and all eight assets return HTTP 200. The served page equals the file on disk and names `95c163b8b`. The four `v23-*` files are byte-identical to the committed sheets.

## Non-blocking

- §1.1 says `lma_c` is SLA "times" the carbon fraction; it is the carbon fraction divided by SLA.
- The birch `lma_c` uses the wood carbon fraction as the leaf carbon fraction. The oak row uses a measured leaf C of 47.1% (`BENCH-SOURCES.md:46`), which gives the same 0.0348, so a clause in §1.1 would cover it.

The worktree's tracked files are unchanged. My reruns wrote only to `bench/target/` and `/tmp/fn380-r2/`.

VERDICT: NEEDS_WORK
