# R3 targeted verification: fn-380 Silver birch (code `95c163b8b`, HEAD `60a872bb9`)

N1 is fixed, the commit after `95c163b8b` changes no code, and the crate checks clean. Nothing blocks.

## 1. N1 citation

- `bench/src/presets.rs:110` and `BIRCH-RESULTS.md:17` both read "Martin et al. 2021", matching `fn-373/BENCH-SOURCES.md:23` (Martin et al. 2021, *Nat. Commun.*, `PMC7873216`).
- "Thomas" has no hit in `presets.rs` or `BIRCH-RESULTS.md`. It also has none in tracked files under `bench/`, the fn-373 to fn-380 evidence or the fn-380 spec, apart from the review files themselves.

## 2. Comment-only diff and the results text

- **Diff:** `git diff 95c163b8b..HEAD` touches one file under `bench/`, `crates/` and `src/`: `bench/src/presets.rs`. Two lines changed, both `///` doc comments (the citation and the `lma_c` derivation); no non-comment line changed.
- **§2:** it states that the logs are from `95c163b8b` and that the later commit has "zero code or constant changes", which is true.
- **§1.1:** `lma_c` now reads `0.472 / 13.55 m^2/kg` and names the wood carbon fraction as a proxy for leaf C.
  - 0.472 / 13.55 = 0.03483, and oak's measured 47.1% leaf C (`BENCH-SOURCES.md:46`) gives 0.03476, so both round to 0.0348.
  - The SLA attribution to Lintunen et al. 2011 matches `silver-birch.values:426-427`.

## 3. Build and tree

- **Build:** `cargo check --release --all-targets --all-features` in `bench/` at HEAD exits 0 with 0 warnings, after touching `presets.rs` to force a recheck.
- **Tree:** `git status` shows no modified tracked file and one untracked file, the empty `FABLE-REVIEW-3.md` placeholder.
- **Review file not written:** my write to `FABLE-REVIEW-3.md` was denied, so this review exists only in this reply and the host needs to save it there.
- **My own slip, cleaned up:** a `touch` created an empty `bench/src/lib.rs`; I removed it and reran the check, and the result above is from the clean tree.

## Non-blocking

- §2 says the later commit "fixes only the `Martin et al. 2021` doc-comment citation". It also rewords the `lma_c` derivation in the same doc comment. The claim that matters, no code or constant change, holds.

VERDICT: SHIP
