---
id: a-tree-far-away-costs-a-few-hundred-triangles
title: A tree far away costs a few hundred triangles
---

## Goal

A game that draws its whole map at once can use our trees there too. The steps of a tree go on getting coarser until a tree some 15 to 20 pixels tall costs one to two hundred triangles, and each of them is still made from that grown tree.

## What is known

- A game tried 0.6.0 with `buildThreeSteps`: 3,788 spruces of 11,273 trees on one map, WebGL2, 1920x1080, RTX 4090. Seen whole from 1,070 m the map took 1.047 ms of colour with our spruces and 0.169 ms with its own trees, 8.14 against 0.607 million triangles. It went back to its own trees for that view. These are its figures, not repeated here.
- Counted by the host on the published 0.6.0, coarsest step, leaves + wood: spruce of 12 years 1,002 + 1,140 (groups of 0.40 m), 30 years 672 + 996 (1.60 m), 60 years 570 + 1,316 (3.20 m), birch of 40 years 1,932 + 1,226 (1.60 m).
- The cause: `COARSEST` in `crates/telperion-core/src/pipeline/steps.rs` lets no group be wider than an eighth of the tree. A spruce of 30 years, 13.8 m tall, is about 16 pixels tall from 1,070 m at 1080p with a 45 degree view; six pixels are then about 5 m, and its coarsest group is 1.6 m.
- In the coarsest steps wood is more than half of the triangles of every spruce counted.

## Acceptance Criteria

- **R1** The ladder goes on past an eighth of the tree. A spruce of 12, 30 and 60 years, a birch and an oak of 40 and a pine of 40 each have a step of at most 200 triangles, leaves and wood together, for the size at which it is drawn. If a species cannot get there and keep R2, the builder brings the figures and pictures before going on.
- **R2** Drawn where its `error` spans six pixels, each new step keeps what the README promises of a step: height within 1.5 % or two pixels, outline within 2.5 % or two pixels, area covered within 5 %, brightness within 10 %, the exceptions already named aside. Measured from eight sides and from above, with the sun behind and against.
- **R3** Going from one step to the next shows no jump in motion: a flight from 1,100 m down to 100 m over 3,000 spruces, pictures at every change looked at by the host.
- **R4** The steps that exist today are byte-identical. `buildThreeSteps` and `ThreeForest` take the new ones without a change to a game's code. `ThreeForest` is measured before and after in the four views of its README table and is slower in none.
- **R5** Cost of the same kind of view as the game's, on this desk's RTX 3080: 3,788 spruces of six models in one picture from 1,070 m at 1080p, before and after, in triangles and milliseconds. Building the added steps costs at most 5 % more time for a tree with steps.
- **R6** The README's text on own instancing names the new coarsest step and its triangles.

## Boundaries

- No picture, billboard or generic cone stands in for a tree: every step is made from the grown tree's own shoots (owner: distant forests come from the growth, never from stand-ins).
- No species branch and no switch a game has to set.
- The finer steps and the shadow are not part of this.

## Decision Context

- The owner put this, the shadow and the sight spec before the other 1.0 work on 26 Dec 2026, after a game's report. The boundary of 25 Dec that speed work goes into our own renderer stays for `telperion/forest`; the steps come from the core and serve every game that instances the trees itself.
- Merging follows the owner's standing consent of 23 Dec 2026. Publishing needs the owner's word.

## Open Questions

- Whether covering what the tree covers with a hundred triangles needs leaves of another outline at that size. Unknown; the builder measures before choosing.
