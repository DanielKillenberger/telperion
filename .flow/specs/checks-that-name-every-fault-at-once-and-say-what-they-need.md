---
id: checks-that-name-every-fault-at-once-and-say-what-they-need
title: Checks that name every fault at once and say what they need
---

## Goal

A builder who changes the generator or the flowers learns everything a check has to say from one run, before the long suites. The cherry build (#316) lost about three hours to checks that stopped at the first fault, died silently or did not say what they need; its list is `.flow/evidence/cherry-flowers-that-hold-up-close/FRICTION.md`. The owner asked for these fixes on 22 Dec 2026 ("have a neon agent fix those frictions now").

No tree, picture, parameter value, pin value or budget changes.

## Acceptance Criteria

- **R1:** `retire_bit_identity` runs every species and compares all five hashes of each (today `assert_eq!` at lines 543 to 547 stops at the first), then fails once, naming each species and hash that differs with its new value, in a form that can be pasted into the baselines. Proven by a run with two baselines of two species changed on purpose and then restored.
- **R2:** One documented command names every place a new or changed parameter row moves: `docs/generation-limits-inventory.json`, `docs/parameters.md` with `src/browser/parameters.generated.ts`, the digests in `catalogue_identity` and the hashes in `retire_bit_identity`. It runs all of them even when an earlier one fails, prints one short list of what is stale and how each is renewed, and exits non-zero when any is. It reuses the existing checks and generators and never re-pins by itself. Its memory and thread size stand beside it.
- **R3:** `npm run wasm:build` ends by printing the module's size, its ceiling from `artifact-budgets.json` and the bytes left. The ceiling is read from that file, not copied. It informs only; `scripts/artifact-budgets.mjs` stays the check that fails.
- **R4:** `scripts/gate.py` writes its own lines as they happen, also when its output goes to a file or a pipe, and records the failed run before it reads or judges the report, so a gate that dies there leaves its lines and a rerun starts with the failed set. A test in the repository's existing place for script tests covers the order. At the end of a green run, `scripts/gate.py` also prints the CI jobs from `.github/workflows/tests.yml` that the local gate does not run (`fmt`, `native FFI & C++ harness`, `bindings` including Studio export verification, and the `package` tarball check) with the command for each — printing only, without running them or changing what the gate accepts (addition from the coordinating chat, 23 Dec 2026).
- **R5:** The gate says plainly when the per-test memory limit is not enforced on the machine it runs on (it is skipped silently off x86-64 Linux today).
- **R6:** `docs/gpu-tests.md` states the memory the live landscape check needs beside its command (it was killed at 5 GB on 22 Dec; measure it once or state it as a lower bound). `docs/unreal-qa.md` states that a copied Unreal project must be rebuilt before it runs, because its module carries the first project's absolute library path.
- **R7:** An ordinary test states, for each level of detail of a flower, its triangle count and the distance from which it is drawn, so that a change which draws a heavy level farther out fails by name. It needs no graphics card and derives the distances from the same rule the renderer uses. Proven red by raising one level's stated error on purpose, then restored.
- **R8:** The preset and JSON assertions which print a whole family on one line name the first differing paths and their two values instead. Only assertions that really do this today change; the pull request lists them.
- **R9:** `AGENTS.md` says in one line, where it names the two sub-second guards, to run the growth-limit guard with every narrow test of a Rust change.
- **R10:** The pull request names, for every entry of the cherry friction list, what was done or why nothing was.

## Boundaries

- No change to generated trees, pin values, parameter values, budgets, ceilings or what a check accepts. No check is loosened, ignored or retried.
- No new framework. Each fix is the smallest change to the check that has the fault.
- Out of scope: the full `/tmp` (a matter of the owner's machine), a crossing count for flowers as a permanent check, the browser without a graphics adapter, the Unreal project's flower audit time, and the two node tests that fail only on macOS.
- `retire_bit_identity.rs` and the generation-limits inventory are also being changed by `pine-limbs-drawn-as-one-piece`. Touch only the comparing code, not the baselines, and take in master when that one lands first.

## Decision Context

- The silent death of the cherry gate at 23:31 was very likely another builder's `pkill -f scripts/gate.py`, not a fault of the gate. R4 is still wanted, because the lost lines are what made it take eight minutes to understand.
- Claims checked against master at 7cfd2729c on 22 Dec 2026: the five `assert_eq!` lines, `gate.py`'s plain `print` calls and `FAILED_RUN` at line 179, and `package.json`'s `wasm:build`. Checked during the build on 22–23 Dec 2026:
  - R3 ceilings live in `scripts/artifact-budgets.json` (not repository root; coordinating chat correction, 22 Dec 2026).
  - R4 `gate.py` already wrote `FAILED_RUN` before calling `green_suites(suites, expected)`; made atomic (`.tmp` + `os.replace`), enabled `line_buffering=True` on `stdout`/`stderr`, added the R4/R5/unrun-CI tests in `scripts/gate.test.mjs`, and printed the unrun CI jobs at the end (coordinating chat addition, 23 Dec 2026).
  - R7 flower LOD distance rule lives in `crates/telperion-render/src/select/frame.rs` (`pixels_per_metre(height, FIELD_OF_VIEW)`) and `crates/telperion-render/src/shaders/select.wgsl` (`THRESHOLD = 0.5`): `distance = deviation * pixels_per_metre(1080.0, 38.0) / 0.5`.
  - R8 assertions printing a whole family on one line were found in 6 test files (17 sites): `crates/telperion-core/src/params/tests.rs` (9), `crates/telperion-core/src/catalogue/mount.rs` (1), `crates/telperion-core/tests/material_detail.rs` (1), `crates/telperion-core/tests/walk_ends.rs` (1), `crates/telperion-tune/tests/promote.rs` (3), and `crates/telperion-tune/tests/fit.rs` (2).
- The Wasm module has 591 bytes left after #316, so nothing here may add to it.

## Open Questions

None.
