---
id: a-chain-of-short-pieces-bends-in-the-wind-as-one-beam
title: A chain of short pieces bends in the wind as one beam
---

## Goal
A dead or cut limb made of several short pieces bends in the wind like the one limb it is.

## What was found (26 Dec 2026)
The wind solver lets a piece bend only when it is one straight run at least ten radii long. A stub that forks, or that is grown as several short pieces, therefore stands rigid while the wood around it moves. In one count 20 of 1,018 stubs were such chains.

## Acceptance Criteria
- R1: A chain of pieces that carries on as one limb is judged by its whole length, not piece by piece.
- R2: A test grows a tree with such a stub, shows it rigid on today's code, and shows it bending by what a single run of the same length and thickness bends, within a tolerance the builder states with its reason.
- R3: Trees without such a chain sway exactly as before, proven byte for byte.
- R4: The cost of the wind step on the largest shipped tree is measured before and after.

## Boundaries
- No new parameter.

## Decision Context
- Found while the bending of stubs was repaired. The host kept it out of that change on 26 Dec 2026.
- Builder, 27 Dec 2026: the ten radii stand because a piece shorter than five times its thickness does not bend as a beam (`pushing-moves-branches-not-only-twigs`). That is a fact about a limb's length and girth, not about how it is swept, so it holds for the whole chain.
- Builder: the pieces are read as one branch with one hinge. A hinge for each would bend too little: a push turns only the piece it touches.
- Builder: a chain is made of short pieces only, each going on as the thickest run that starts where the last one ends. A short piece that ends in a long fine shoot is left as it is: that shoot is a twig by the rule of 23 Dec 2026.

## Open Questions
- None.
