---
id: a-change-to-how-trees-grow-is-checked-over-many-trees-at
title: A change to how trees grow is checked over many trees at once
---

# A change to how trees grow is checked over many trees at once

## Goal

A builder who changes the growth law learns in one run which tests moved by chance and which show harm, and renews the pinned values with one command.

## What is known

From the friction report of `a-crown-s-inner-leaves-do-not-come-and-go-every-other-year` (#392, 26 Dec 2026):

- Eleven core tests judge one tree on one or a few seeds. Each moved, and each took a hand-written survey of 24 seeds on both laws: about two hours.
- Four more tests (one of sight, three that draw) failed the same way. CI has no card, so three of them showed only in the drawing half of the gate, after review: about two and a half hours.
- The pins sit in four test files in three number styles, and no command takes them anew: about 25 minutes.
- `wood_geometry_footprint_stays_bounded_across_all_six_species` stops at the first cap that is over, so each of six costs a round.
- `examples/leaf_years.rs` cannot read stored library families, which still name a retired row; they have to go through `library/hydrate.ts` first.

Three specs in open/ change the grown trees next, so the cost comes again.

## Acceptance Criteria

- **R1:** A shared test helper runs one check over a fixed list of seeds and reports the mean, the worst and how many keep the bar. The tests #392 had to survey by hand use it where they judge a property of the species. No bar moves.
- **R2:** `scripts/check-pins.mjs` gets a flag that writes the pins it checks. Without the flag it never writes.
- **R3:** The footprint test names every cap that is over in one run.
- **R4:** AGENTS.md says that a change to the growth law runs the drawing half of the gate before its first review.
- **R5:** The first half of the gate stays inside its budget, with its time before and after in the pull request.

## Boundaries

- Tests, scripts and docs only; no change to a tree or a picture.
- A test of one named tree that the owner accepted stays a test of that tree.

## Decision Context

- 26 Dec 2026, host: from the friction report; each remedy is named there. The library reader is left out until a second case needs it.

## Open Questions

None.
