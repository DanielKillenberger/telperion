---
id: a-rebuilt-sawn-end-leans-as-the-saw-left-it
title: "A rebuilt sawn end leans as the saw left it"
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had, a-sawn-limb-s-foot-is-cut-and-closed-as-a-solid]
---

# A rebuilt sawn end leans as the saw left it

## Goal

A cut tree that is saved and opened keeps the place and the width of each sawn end, but not its lean. The last ring of a rebuilt limb stands square to the wood left below the cut, and on a leaning limb that is another way than the whole limb ran there. A slanted face is then longer or shorter than the one the player saw.

After this, a rebuilt face has the shape of the one that was shown.

## What is known

Measured in the core on 28 and 29 Dec 2026, on 56 level cuts through seven species, parted and built again:

- By the lean alone all faces together differ by 11 % in two of the 56, a spruce and an oak.
- The worst face: an Oregon white oak of 30 years, seed 3, cut at 2.705 m. A limb of 6 cm radius shows 143 cm² when the tree is parted and 241 cm² when it is built again. The cosine between the face and the limb is 0.89 and then 0.53.
- A cut keeps of a limb's drawn end its middle and its girth (`Drawn` in `CutFace`), and not the way it ran.

## Decision Context

- Host, 29 Dec 2026: this goes with the work on the limb's foot, not into the change that found it.
- What a face is sent with may change by this, so it is built with the foot, which touches the same places.

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit.
- **R2** In those two cuts all faces together are within 5 % of those shown, and no face over 10 cm² is more than 10 % off.
- **R3** The oak's face above is within 10 % of the 143 cm² shown.
- **R4** A saved file of an earlier release opens as before.

## Boundaries

- No row, no species branch.

## Open questions

- Whether the renderer needs the lean, or only the core. Not looked into.
