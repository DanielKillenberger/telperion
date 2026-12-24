---
id: distant-crowns-keep-their-cover
title: Distant crowns keep their cover
---

## Goal

A tree seen from afar covers as much of the sky as it does close up. Today the Studio and the forest draw fewer and larger leaves with distance, and simpler ones, and the crown's cover drifts: at 80 to 320 px the oak loses 15 to 22 % and the spruce gains 11 to 45 %. `thinning` and `prefix_lod` fail on the owner's RTX 3080 for it.

## Acceptance Criteria

- **R1:** One rule says how much larger the kept leaves of a thinned crown are, for every tree, in the Studio, the forest and its shadows. It is counted in the core with the leaves, in at most 10 ms for the shipped oak, and waits for no graphics card.
- **R2:** `thinning` and `prefix_lod` measure cover directly, with every limit as it was, and pass on the RTX 3080. With the old rule they fail for the oak and Ordinary.
- **R3:** Every simpler shape of every shipped leaf hides 95 to 105 % of the sky the full leaf hides, at the full leaf's length.
- **R4:** The far view of a cut leaf covers the share of its mesh that the leaf does, so no lobe is filled in and none is lost.
- **R5:** Oak, Ordinary, beech and spruce at 80, 160 and 320 px are each within 10 % of the full crown's cover, or the numbers say where not.
- **R6:** The owner's chat has seen the stills (today, new, full crown) and agreed to the look.
- **R7:** No leaf moves because a simpler shape changed.

## Boundaries

- No tolerance loosened, no test ignored or retried.
- The fade between two leaf shapes in the forest is a pull request of its own, on the leaf-length branch.
- No species branch and no new parameter.

## Decision Context

- **23 Dec 2026, the owner's chat:** "Leaves keep the crown's cover, by one rule for every tree", and tests that measure cover directly.
- **24 Dec 2026, the owner's chat:** the small leaves' losses are mended in the same pull request, by the method #339 used for flowers.
- **The rule.** Leaves that hide each other cover less than their area, and fewer, larger ones hide each other less. The core counts how many leaves share a cell four leaf radii wide. Kept leaves are enlarged by `share^(overlap/2 - 1/2)`, where `overlap` is 0.10 for each e-fold of leaves in a cell, fitted to 36 crowns.
- **Leaves choose their own samples.** Alpha to coverage leaves the same quarter of a pixel open for every cut leaf, so leaves over one another all miss the same spot. Each leaf now starts from a sample of its own.
- **Leaves are placed by their finest shape** (R7), so what a leaf looks like from afar cannot move it.

## Open Questions

None.
