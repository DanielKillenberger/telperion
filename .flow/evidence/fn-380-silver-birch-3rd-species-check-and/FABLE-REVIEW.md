# Audit: fn-380 Silver birch third-species check (code `af822a853`, HEAD `d2658d6d7`)

The code, logs, sheets and viewer all check out, but the audit fails on provenance: two birch constants labelled "sourced" are not, and one is derived by a different rule than the oak and spruce rows. The birch result itself survives the correction, so the fix is small.

## What passes

- **Scope:** `e27aeeab9..af822a853` touches only five files in `bench/src/`. `d2658d6d7` adds only `BIRCH-RESULTS.md` and the four sheets.
- **No species branching:** the only enums are `FineMode` and `SinkKind`, and no `if`/`match` reads a `Traits` field. The species strings in `main.rs` are CLI dispatch and preset ids.
- **Oak and spruce rows:** each 48-line body in `presets.rs` hashes identically to its `b487f3f0a` `traits.rs` counterpart.
- **Size and warnings:** 20 files, largest `light.rs` at 394 lines. `cargo check --release --all-targets --all-features` gives 0 warnings.
- **Numbers:** every figure in §2 and §3 matches the raw logs, and all three logs post-date the commit (03:37:30).
- **Reproduction:** I reran `birch` and `cargo test --release` on the clean tree. All non-timing columns are identical and 10/10 tests pass.
- **PR #163 references:** 16.7 m at age 40 and 9.3 m at age 20 are printed on `fn-351/age-sheets/silver-birch.jpg`.
- **Viewer:** `viewer.html` and all eight assets return HTTP 200. The four `v23-*` files are byte-identical to the committed sheets, and the four `pr163-*` files to their fn-351 sources.
- **Viewer scorecard:** the oak and spruce rows were logged on `b487f3f0a`, not `af822a853`. I reran both suites on `af822a853` and every structural column reproduces.
- **Values-file constants:** `rho_green`, `moe_gpa`, `leaf_per_sapwood`, `sapwood_rings`, `leaf_years`, `height_scale` and `phyllotaxis_rad` match `silver-birch.values` at the cited lines. `lma_c` is that file's SLA (13.55 m²/kg) times the 0.48 carbon fraction disputed in B2.

## Blocking findings

**B1. `working_stress_mpa = 10.5` breaks the bench's own rule and is labelled sourced.** (`bench/src/presets.rs:120`, `:110`; `BIRCH-RESULTS.md:15`)
- The bench derives working stress as green MOR / 4.5 (`fn-373/BENCH-SOURCES.md:22`): oak 57 / 4.5 = 12.7, spruce 40 / 4.5 = 9.0.
- Birch uses "~MOR/6". The same implied MOR of 63 MPa gives 14.0 under the bench rule.
- This is a species-specific safety factor inside a table presented as "exact same engine, sourced traits".
- Neither the value nor a birch MOR appears in `silver-birch.values`, although the §1 heading and the `presets.rs:108` doc comment attribute it there.

**B2. `rho_dry = 510` and `carbon_fraction = 0.480` have no checked source.** (`presets.rs:117`, `:121`; `BIRCH-RESULTS.md:15`, `:18`)
- `rho_dry` is not in `silver-birch.values` or anywhere else in the repo. "Lavers 1983 / Repola 2008" is an unchecked attribution.
- `carbon_fraction` departs from the bench's sourced angiosperm value of 0.472 (`BENCH-SOURCES.md:23`) with no citation, and it feeds `lma_c`.

**B3. §1 does not partition the table.** (`BIRCH-RESULTS.md:9-25`)
- 12 fields are listed as sourced and 19 as calibrated. The other 13 of 44 appear in neither list.
- `carbon_fraction`, `leaf_dark_resp_rate` and `froot_maint_rate` are among them, and they are species-level values, not shared defaults.
- The cited range `presets.rs:138-161` also includes two sourced rows, `height_scale` and `phyllotaxis_rad`.

## Measured impact of B1 and B2

I reran the 12-seed suite in a scratch copy of `af822a853` with the bench-rule values (14.0 MPa, 0.472, `lma_c` 0.0348).

| Age 40 median | Committed | Bench-rule values |
|---|--:|--:|
| H (m) | 14.4 | 14.8 |
| DBH (cm) | 33.7 | 35.5 |
| Spread (m) | 7.9 | 8.1 |
| Leaf (m²) | 139.8 | 159.0 |
| Mech% | 7.1% | 0.3% |
| Runtime (ms) | 28.6 | 31.2 |
| Collapsed | 0/12 | 0/12 |

Every C2 bar still passes, so the G5 conclusion holds either way. The 7.1% mechanical-bound share is mostly a product of the non-standard safety factor.

## Fix options

- **Doc only:** keep `af822a853`, reclassify the three constants in §1 as bench-chosen and unverified, state the MOR/6 deviation with the sensitivity above, and list the 13 inherited fields. This leaves the `presets.rs:108-110` comment wrong.
- **Code:** set the bench-rule values and fix the comment. This changes the SHA, so the logs, sheets and viewer must be regenerated.

Which one is the host's call.

## Non-blocking: §3 against the sheets

- **Birch:** the white trunk, the 3-5 open ascending boughs with gaps and the short-twig caveat are accurate. Two things are missing or unsupported:
  - The stems sweep hard: seed 1012 arcs about 30° off vertical and seed 1001 leans. §3 does not say so.
  - "Drooping carried twigs" is not visible. At 3x the fine twigs read as ascending feathery sprays.
- **Oak:** accurate. The age-40 seed 1007 leader reaches the top edge of the 14 m frame.
- **Spruce:** "straight leader" and "dense conical foliage" are generous. All three leaders end in a hooked tip, seed 1001 bends in its upper third, and the upper crown is separated tufts with the trunk visible between tiers.
- **Queue claim:** the two CPU logs carry no `telperion-heavy` banner, so the "inside `telperion-heavy 8 --threads 4`" statement cannot be checked from the logs.

I changed nothing in the worktree; `FABLE-REVIEW.md` is still the empty untracked file the dispatcher created.

VERDICT: NEEDS_WORK
