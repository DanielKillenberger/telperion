---
id: a-distant-crown-in-our-forest-is-as-bright-as-the-full-tree
title: A distant crown in our forest is as bright as the full tree
---

## Goal

In our own forest renderer, a tree's crown from 50 to 200 m is within 10 % of the full tree's brightness, with the sun and against it, for the five measured species, without named exceptions.

## What is known, and how

Measured on a graphics card by the builder of `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` (#384), against full detail, trees without a near place. That spec's `RESULT.md` holds the full tables.

- New Norway spruce, 30 years, against the sun, 50 / 100 / 200 m: .84 / .93 / .97. Master before #384: .89 / .93 / .97.
- Before 0.6.0's faster falloff of `tree_within` was joined in, against the sun: birch 1.16 / 1.16 / 1.12, oak 1.07 / 1.16 / 1.11, beech .90 / .90 / 1.03.
- At 25 m without a near place a crown is far too bright: the new spruce 1.30 with the sun and 1.80 against it.
- Groups also stand for thin twigs that are not drawn, and those are dark against the sun. One value a tree for the twigs' share helped birch and oak by about 5 points and cost beech and spruce 1 to 4, so it was not kept.
- For the spruce at 50 m, the share of the sun behind a group (`lit`) explains 2 of the 5 points it lost. The rest is unexplained. Candidate, untried here: 0.6.0's lean of the needle strips in three.js.

## Acceptance Criteria

- **R1:** The cause of the spruce's 50 m value and of birch and oak against the sun is named from a run, not guessed.
- **R2:** `far_cover`'s brightness bar goes from .8 to 1.2 to .9 to 1.1 for all five species at 50, 100 and 200 m under both suns, and passes.
- **R3:** Cover stays within .95 to 1.05, and the 1,024-tree flight's mean time does not rise by more than 2 %.
- **R4:** Large pictures before and after for spruce, birch and oak, with and against the sun.
- **R5:** The 25 m values are measured again and reported.

## Boundaries

- No species branch and no parameter that only sets a brightness.
- Our own renderer only; the three.js steps have `every-step-of-a-tree-is-as-bright-as-the-tree`.

## Decision Context

- 25 Dec 2026, host: the misses were accepted for #384 because the crowns are clearly closer to full detail than before. Parked: start it when the renderer's shading is free after #383 and #386, before 1.0's pictures are judged.

## Open Questions

None.
