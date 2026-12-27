---
id: the-local-gate-runs-the-two-ci-checks-that-stopped-317-and
title: The local gate runs the two CI checks that stopped 317 and 318
after: [checks-that-name-every-fault-at-once-and-say-what-they-need]
---

## Goal

A pull request that passed `scripts/gate.py` does not fail on GitHub for a check the gate never ran. On 22 and 23 Dec 2026 this happened twice: #317 failed in the `bindings` job's Studio export check, #318 in the C++ harness of the `ffi` job. The first cost 25 minutes (phone friction report, entry 7). When the gate itself fails, its last lines name the true cause.

No product behaviour, budget or accepted value changes.

> **R1 to R4 withdrawn, 27 Dec 2026:** GitHub's green Tests run is now what a pull request rests on (owner), so the local gate need not repeat these two checks. R5 to R9 stand.

## Acceptance Criteria

- **R1:** The gate runs `tests.yml`'s C++ harness commands (build `telperion-ffi`, compile `ffi_smoke.cpp`, run it) when the commit can affect them, decided by the same keys and receipts as its other suites.
- **R2:** The gate runs the Studio export check with `tests.yml`'s commands when `apps/studio/`, `packages/render/` or what that check reads changes, under the same keys and receipts.
- **R3:** Both run outside the test run's 1,560 s budget. Their cost, cold and warm, is measured and stated in `AGENTS.md` beside the package check and the core without geometry. A missing tool fails the gate by name.
- **R4:** Each is proven able to fail the gate, by a fault made on purpose and then restored.
- **R5:** `docs/gpu-tests.md` states the measured memory of a Studio browser run (near 2 GB). (The job queue it was to be declared to is deleted, 26 Dec 2026.)
- **R6:** When cargo fails while the gate builds or lists the tests, a compile error included, cargo's own message is shown and the gate ends without a Python traceback.
- **R7:** With `node` missing the gate says so in one plain line, as it does for nextest and npm.
- **R8:** A rerun that stops at the failed tests names as failed only what it ran; suites it did not run are listed as not run.
- **R9:** The build and listing step prints a line when it starts.

## Boundaries

- No new framework and no copy of CI's commands that can drift unnoticed: follow how the gate already shares the package check.
- `tests/browser/public-library.mjs` belongs to `anyone-can-add-their-own-tree-to-the-library`.

## Decision Context

- Set by the host under AGENTS.md, "Friction reports": the cause is named, the remedy changes no product behaviour.
- Checked on master 3786ef377: `gate.py` names neither check; `tests.yml` lines 198 to 217 hold the harness and line 338 the export check. Not checked: the cost of either on the owner's machine.
- The gate's test run took 1,521 s of its 1,560 s on a busy machine for #317. That budget is not changed here.
- R6 to R9 (host, 23 Dec 2026): provoked on the MacBook on a9b5a23e0, #319's head. An invalid build target ended in "Command '['cargo-nextest', ...]' returned non-zero exit status 96" with cargo's message captured and never shown; that a compile error is hidden the same way is unchecked. A missing `node` ended in a FileNotFoundError traceback. A rerun of 13 failed tests reported five suites as failed, three of which it had not run. Building and listing was silent for about 50 s.

## Open Questions

None.
