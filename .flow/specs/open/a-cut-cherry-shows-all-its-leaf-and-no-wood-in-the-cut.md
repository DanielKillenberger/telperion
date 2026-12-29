---
id: a-cut-cherry-shows-all-its-leaf-and-no-wood-in-the-cut
title: "A cut cherry shows all its leaf and no wood in the cut"
after: [the-yoshino-cherry-is-broad-again]
---

## Goal

A saw leaves the broad Yoshino cherry as clean as it left the narrow one: the leaf it grew is drawn, no wood stands inside the cut, and a stub of short pieces bends as one piece does.

## What is known

Measured on 29 Dec 2026 on the shipped cherry of `the-yoshino-cherry-is-broad-again` against the one before it, with the engine's own checks over more seeds.

| | before | after |
|---|---|---|
| trees whose leaf is drawn whole enough after a cut, 26 years | 7 of 24 | 4 of 24 |
| the worst of them, against the bar of 1 | 2.4 | 5.4 |
| trees with wood more than 1 mm inside one of six cuts, 26 years | 0 of 17 | 5 of 17, up to 10 mm |
| twigs drawn at another width after the cut, 12 years, 24 seeds | 2 of 65 | 4 of 35 |
| stubs of short pieces that bend otherwise than as one, off by over 1 % | 0 of 6 | 2 of 6, by 5 and 14 % |

- In the worst tree 37 % of the leaf is missing in the year of the cut. Ten years on nothing is missing in any tree.
- No single row is the cause: each of the twelve was put back alone, and none cures all four. Putting back `sympodialAbort` keeps the leaf in 14 of 24, `shootMaxM` in 9.
- The engine is the same, so other species with long shoots at wide angles may show the same. Not measured.
- The checks themselves run on the earlier crown, `controls::narrow_cherry`, as the spruce's run on `controls::rising_spruce`. No assertion changed.

## Acceptance Criteria

- **R1:** The cause of each of the four is named from a run.
- **R2:** The checks that use `controls::narrow_cherry` pass on the shipped cherry too, at the bars they have, and that specimen is deleted.

## Boundaries

- The cherry's crown does not change for this, and no bar moves.

## Decision Context

- 29 Dec 2026, builder: written down with the change that showed it, because that change moves rows only.

## Open Questions

- Does the host want this before 0.7.0? `[inferred]` No: it shows only on a cherry that somebody cuts.
