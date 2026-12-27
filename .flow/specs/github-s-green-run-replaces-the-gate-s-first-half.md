---
id: github-s-green-run-replaces-the-gate-s-first-half
title: GitHub's green run replaces the gate's first half
after: [the-job-queue-is-deleted]
---

## Goal

A pull request no longer waits for about 12 minutes of tests on the desk that GitHub runs as well. Owner, 27 Dec 2026: "Yes, GitHub's result counts".

## Acceptance Criteria

- **R1:** Every test of the gate's first half runs on GitHub for every pull request that can affect it. Where it did not, GitHub's run is fixed.
- **R2:** `python3 scripts/gate.py --device` is green on its own parts and says nothing of the other suites. The other command likewise.
- **R3:** `AGENTS.md`, the docs and the open specs say: GitHub's green Tests run on the exact head, and `--device` on the desk. Both commands run with `--full` once before a release.
- **R4:** No budget, test or assertion is loosened.

## Boundaries

- No queue, lock or slot counter.
- The first command stays as it is, for the release.

## Decision Context

- **The same tests (measured, 27 Dec 2026).** Two first-half runs of 26 and 27 Dec on the desk hold 1,130 tests each by their JUnit reports. All of them are among the names GitHub ran for #415 at 8373a5ef5, 994 in the core on both sides. The package check, the core without geometry, `npm test` and the typecheck are the same commands.
- **Three holes on GitHub's side, closed here (R1).**
  - `apps/gift/webp.test.ts` skipped one test for want of ffmpeg. The node job installs it.
  - Test inputs under `docs/`, `.flow/` and `*.md` started no run: the generation limits' inventory, fn19's references, `docs/sight.md`, `README.md`, `CHANGELOG.md`, the rehearsal dossiers. `tests.yml` names them, and `ci-key.test.mjs` holds its paths to the keys.
  - The node key missed six test files and what they read. It now takes `scripts` whole, so a change to any script runs the node suite.
- **What only the desk did.**
  - The 120 s and 4 GiB of a test and the processor seconds of the run: measured before a release, not on GitHub.
  - The budget list that only shrinks, the refusal of doc-tests and of a crate in no suite: `--device` keeps all three. A release compares with the last release's tag, since `master` holds the growth by then.
  - A budget entry whose test is gone: `--device` names it when a card part runs, else the release run does. Until then it loosens nothing, and naming it on every pull request would build the whole workspace each time (review S1, declined).
  - The rerun of failed tests first has no counterpart on GitHub.
- **No drawing half for a change that no drawing test reads (host, 27 Dec 2026).** The card's receipts also hold `tests.yml`, the key script and `gate.py`, so a change to those alone re-keys the parts without a need to draw them.
- **Exit code 2 is gone.** It said "nothing failed, but the other half is missing". A suite left without a receipt now ends with 1.
- **The list of CI jobs the gate does not run is gone**, since GitHub's run is itself required.

## Open Questions

None.
