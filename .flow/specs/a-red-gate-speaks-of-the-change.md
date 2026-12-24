---
id: a-red-gate-speaks-of-the-change
title: A red gate speaks of the change
after: jobs-share-the-graphics-card-and-survive-a-restart
---

# A red gate speaks of the change

## Goal

When the gate is red, the change is at fault. On 24 Dec 2026 a run for #368 ended red with every Rust test passed, for two reasons that said nothing about the change, and its next run for the first and a third:

1. The test run was "25 s over its 240 s budget", with four heavy jobs on the desk.
2. `src/browser/leaf.test.ts` failed with "WebAssembly.instantiate(): section extends past end of the module (length 1335669, remaining bytes 898810)": it read `telperion.wasm` while something was writing it.
3. `workers/mcp/check.test.ts`, "hands the finished text back where it cannot file", got `status: "running"` where it expected the answer: the 50 ms the check waits ran out while the desk was busy.

## Acceptance Criteria

- **R1:** The budget of the first half's test run counts processor seconds, as the second half's does. It is 1.25 times the median of a few measured runs, rounded up to the minute. A run that is only slow on the clock is green, one that works more is red; a test shows both. A test's own cut-off at 120 s stays.
- **R2:** Every build script that writes a file tests read writes it beside its place and renames it. Tests show that a reader looping over the file never sees a short one, also while the site builds, and they are red with the write in place.
- **R3:** A test in `workers/mcp` that means "it answers" does not depend on the clock: the stand-in Studio's patience cannot run out unless the test is about running out. No retry and no loosened assertion. With the processor kept busy the old tests fail and the new ones pass.
- **R4:** CI's size check blames a pull request only for its own growth. Its base is the newest master run with a `package` artifact, green or not, at or before the master commit the pull request was merged onto; a master run is not cancelled or dropped by a newer one; when that commit has no package yet, the message says how many commits back the base is. Tests cover a cancelled run with a package, one without, and an expired one. The 5 % share and the ceilings stay, and `release.yml` still needs a green run.

## Boundaries

- What the gate checks stays the same.
- The site goes on shipping the module it ships today.

## Decision Context

- Its own small pull request after #369 (host, 24 Dec 2026).
- R2, the writer (builder, 24 Dec 2026): `vite.site.config.ts` copies the binding to `src/browser/telperion.wasm` on every site build, and two tests of the node suite build the site, `tests/public-library.test.ts` and `scripts/studio-bridge.test.mjs`. In the checkout of the red run the file had the unstripped module's size and a time inside that run.
- R1, the figure (builder, 24 Dec 2026): `.flow/evidence/a-red-gate-speaks-of-the-change/RESULT.md`. A neighbour still moves processor seconds, because two threads share a core, but less than the clock.
- R3 was added by the host (24 Dec 2026). The tests about running out call the tool again as its reply asks, without a deadline of their own; Vitest's 60 s stay. Two of them also expected three trees to be grown within 5 ms; they now wait until the page draws.
- R4 was added by the host (24 Dec 2026), after #372, #373 and #374 were red for the growth of #371. The base is looked up from the master commit in the built merge, not from the pull request's head (builder): those three branched before #371, so from their heads the base stays `0976745b` whatever runs kept a package, while the job builds them merged with #371.
- R4, the site (builder): master runs can now finish out of order, so `deploy-site.yml` deploys the newest green commit instead of the triggering run's.

## Open Questions

None.
