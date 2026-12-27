---
id: the-narrow-checks-catch-what-only-ci-or-the-gate-s-end
title: "The narrow checks catch what only CI or the gate's end caught"
---

## Goal

The friction reports of the leaf pull requests (#350, #352, #356, #376, #377) name small gaps in the local checks. Each one let a fault through until CI or the end of a long gate, or failed a sound change on a busy desk. Close them in one change to tests, scripts and docs. No product behaviour changes.

The entries come from the builders' reports. The builder checks each against today's master first and drops one that no longer holds, saying so.

> **R2 withdrawn, 27 Dec 2026:** GitHub's green Tests run, which runs `test:bindings`, now stands for the gate's first half (owner). The rest stands.

## Acceptance Criteria

- **R1:** The test that refuses the words "needle" and "blade" in shared shaders runs with the guards that start before the gate, and a shader with such a word is refused there. (Reported cost: 25 min, CI alone said so.)
- **R2:** `npm run test:bindings` runs in the first half of `scripts/gate.py`, with its own receipt. (Reported at 35 s.)
- **R3:** In a checkout that never built, the `boundary` test no longer spends its own time limit on compiling its cases; the gate's build step does that.
- **R4:** The two web tests reported at their 60 s limit, and the gift page test at its 300 ms, are judged by processor time or by a bound that does not depend on other work on the desk. What each promises stays the same, and each still fails on the fault it was written for, shown once.
- **R5:** The build of the core without geometry (reported at 12 s, without its tests) is named among the narrow checks of a core change.
- **R6:** `element_steps` is named as the narrow test for the foliage steps and the leaf shaders.
- **R7:** `docs/evidence-retention.md` no longer asks for the `space_hash` example that is gone.
- **R8:** The `species_measure` example prints why it refuses a species.
- **R9:** `npm run test:landscape` passes without a hand-made gifts file: the test serves it.

## Boundaries

- No assertion is loosened, no retry and no ignore is added.
- The gate's declared time budgets stay as they are; when R2 or R3 moves them, the measurement goes to the host first.
- Not here: swapping shader lines without a build, a still option for full detail at a distance, a timing page that takes a species file.

## Decision Context

- Written by the host on 25 Dec 2026 from the friction entries of the merged pull requests. AGENTS.md lets the host spec and build an obvious fix that changes no product behaviour or owner decision.
- Built after the 0.6.0 release job, so that the gate does not change under it.
