---
id: ci-s-browser-jobs-run-only-when-their-inputs-changed
title: "CI's browser jobs run only when their inputs changed"
---

## Goal

A pull request that cannot change a picture in three.js does not wait for one. Today the jobs `bindings` and `three-newest` in `.github/workflows/tests.yml` run on every pull request and every merge to master, and take 25 to 65 minutes, while every other suite is skipped when its inputs were already proven.

Owner, 26 Dec 2026: "we should have as little waiting as possible".

## Acceptance Criteria

- **R1** `bindings` and `three-newest` each have a key in `scripts/ci-key.mjs` over everything they read: the core and wasm sources, `packages/`, the browser tests they run, the lockfile, the pinned tools and their own workflow steps. A green run saves a receipt and the next run with the same key skips the job, as the other suites do.
- **R2** A test proves the key: changing one file of each kind of input changes it, and changing `scripts/telperion_heavy.py`, a spec or a doc does not. A browser test that reads a file outside the key fails that test or is named in it.
- **R3** `three-newest` follows the newest three.js, which is not in the repository: the version it resolves is part of its key, so a new three.js runs it again.
- **R4** When they do run, each ends in at most 25 minutes, measured on two runs, or the result says what holds it. The far trees brought `bindings` from about 25 to 42 and 55 minutes with three seeds for each young tree. Splitting a job into parts that run side by side, and seeds that share one built tree, come before any smaller test. No bar, seed or species is dropped.
- **R5** A job skipped by a receipt shows as skipped with the reason, and a pull request with skipped jobs can be merged.
- **R6** The result gives the minutes from push to green for a script-only change and for a change to `packages/three`, before and after.

## Boundaries

- No test, species, seed or bound is removed or loosened.
- The local gate is not part of this.

## Decision Context

- Checked on 26 Dec 2026 at 371b7b033: `tests.yml` computes keys for `rust-core`, `rust-render`, `rust-wasm`, `rust-tune` and `node` only. Pull requests #401, #403 and #406, which change only Python scripts and docs, each waited for both browser jobs.
- Runs of one branch cancel each other, so a push during the wait starts the whole time again.

## Friction

- Each proof of a change to the browser jobs waited for the jobs themselves, 53 minutes in one run: fixed by #411, which runs them in parts.
- A file trace of `test:three` ran over an hour on a runner and showed nothing until its end: a one-off, no action.

## Open Questions

None.
