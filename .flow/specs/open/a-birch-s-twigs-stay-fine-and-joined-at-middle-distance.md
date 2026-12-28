---
id: a-birch-s-twigs-stay-fine-and-joined-at-middle-distance
title: "A birch's twigs stay fine and joined at middle distance"
---

## Goal

Fourteen metres from the eye a tree without full detail showed thick straight bars, many of them hanging in the air: each stood for a box of twigs and was laid through its middle. A drawn twig should be one the tree has, on the wood it grows from, and about as wide as it is.

## Acceptance Criteria

- **R1 Joined.** At every size a drawn twig starts on the wood it grows from as that is drawn, but for wood that is free in the tree itself. A core test asks five species and is red on the old engine.
- **R2 Fine.** Where a size is first drawn, a twig strays from the real one by at most 1 pixel in the finest size and 1.25 in the others, tested. The boxes are shares of the tree, so for the finest that is at 14 m for a tree of 13 m, and further off for a taller one: one of 26 m strays by up to 2 pixels at 14 m. A tree that is near and has no full detail does not get this: see "What is not reached".
- **R3 Width.** The gathered twigs and the stouter wood cover what all the wood does. On the mean a twig is drawn at most twice as wide as it is at 14 m in the finest size. Without that size the bare spruce's stay about three times as wide (host, 28 Dec 2026: judged from the picture; see "What is not reached").
- **R4 No jump.** While full detail takes over at 14 m, in steps of a twentieth, a bare birch keeps 0.93 to 1.06 of its cover and no step after the first changes more than 0.16 of it. Tested, red on the old engine.
- **R5 Cost,** measured before and after. Near stand and forest edge at most 5 % more GPU time, from above at most 5 %, tree packets at most 11 % (host, 28 Dec 2026).
- **R6 Pictures** before and after of the birch, a spruce, an oak and a weeping willow at that distance, bare and in leaf.
- **R7** A tree with more gathered twigs than a draw job can number is refused by name.

## Boundaries

- No species case, no new kind of level: the boxes, their solver and their jobs are the ones there were.
- Drawing the finest size for a near tree without full detail is `a-tree-near-by-draws-its-finest-twigs-without-full-detail`.

## Decision Context

- **How.** Each box keeps its longest twig and all it grows from, down to wood of 14 mm radius, with its bends. A fifth size, a sixty-fourth of the tree, stands in front of the four.
- **The finest size travels only in a near tree's packet** (host, 28 Dec 2026). In every packet it cost 34 % more memory (1,278 to 1,713 MB for 1,024 trees), and 9.2 % more time from above.
- **Sizes hand over at 11 to 15 pixels, not 8 to 11** (host, 28 Dec 2026). That brought the view from above from +11.6 to +4.3 %. The stray there is 1.25 pixels for it. Keeping it at 1 would have made the packets 12 % larger. At 69 m no difference is visible.
- **The share in the bare birch walk** stays what it was: 3 of 8 trees became 9 of 24 (host, 28 Dec 2026). Of 40 trees 18 keep it now and 19 did before, so eight trees failed by chance.
- **What is not reached.** A tree at 14 m that waits for full detail, or has no place among the near ones, is drawn by boxes of a thirty-second of its height. For the birch they are 63 pixels wide there and a twig strays by up to 5. It is joined, but not fine: a birch's twigs are drawn 1.6 times as wide as they are, a spruce's three times. Parting its boxes further would be the finest size again, in every packet, which was turned down for its memory. The finest size shows only while full detail comes in.

## Results

`.flow/evidence/a-birch-s-twigs-stay-fine-and-joined-at-middle-distance/RESULT.md`

## Open Questions

- None for this spec. The run with 1,024 trees on a quiet card is still to be made.
