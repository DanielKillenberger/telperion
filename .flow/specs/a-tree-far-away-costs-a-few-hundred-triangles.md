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
- **R7** (owner, 26 Dec 2026: "ideally we'd build benchmarks around stuff and test it") One command, `npm run bench:game`, draws the game's kind of map with two builds of the package: 3,788 spruces of six models at fixed places, instanced as the README shows, in `WebGLRenderer` at 1920x1080 from 60, 150 and 1,070 m. It gives the card's time for colour and shadow apart (median and 95th percentile), triangles, memory and a picture a view. Where the card's time cannot be had it says so and gives none; where a build run twice differs by more than 5 % it says it is not settled. No CI gate, under 5 minutes and 6 GB, and the caster is chosen in one place, for the shadow spec to add to.

## Boundaries

- No picture, billboard or generic cone stands in for a tree: every step is made from the grown tree's own shoots (owner: distant forests come from the growth, never from stand-ins).
- No species branch and no switch a game has to set.
- The finer steps and the shadow are not part of this.

## Decision Context

- The owner put this, the shadow and the sight spec before the other 1.0 work on 26 Dec 2026, after a game's report. The boundary of 25 Dec that speed work goes into our own renderer stays for `telperion/forest`; the steps come from the core and serve every game that instances the trees itself.
- 26 Dec 2026, host, on the first figures: one rule and one pair of constants for every tree, fitted on the six trees of R1 and checked on a Japanese maple and a weeping willow. From above and in light a far step is no worse than today's coarsest step of the same tree where that one misses the bar, else the bar itself. Every miss is named in the README with its number.
- 26 Dec 2026, host: the maple's 222 (190 in the end) and the willow's 268 (260) triangles are accepted, with no refit and no width of its own for a tree. `TreeStep.far` stays, documented as a thing a game does not need. `ThreeForest` keeps the casters of its shadows exactly.
- 26 Dec 2026, host, asked in the first review round: "exactly" means the separate casters of `shadowLayer`. Without it the documented rule holds, a tree casts the mesh it is drawn with, and such a forest gains far away too. Its shadow's area may change by 10 % at a low sun; it changes by at most 6.
- 26 Dec 2026, host, asked again in the first review round: the spruce of 60 years at 85 % from above and the birch at up to 117 % brightness from above stay as they are.
- 26 Dec 2026, host: the far steps keep the rule for the sun that comes through a group (`lit`), so spruces and pines are too dark against the sun. Solving it from the tree repairs that side and makes the other worse, because the needles of every step catch too much light from the front, and the wrong share hides it. `a-step-s-needles-are-as-bright-as-the-tree-s-from-both` repairs both for all steps; the table is in RESULT.md. No extra triangles for the spruce of 60 years, which gains nothing past 114 leaves.
- 26 Dec 2026, host: R3 accepted after the flight. The change from the last added step to today's coarsest is 9 to 18 % brighter against the sun; named in the README and left to the same spec. On the final steps a spruce of 12 years reaches 24 %, reported to the host the same day (as 26 %) and accepted.
- 26 Dec 2026, builder: a bare tree's far steps have up to 300 triangles, not 200, and stray further in light and from above. Their shape is held, and the README names the figures.
- 26 Dec 2026, host: a leaf with deep lobes covers less in every step than in the tree, because the core counts its plain mesh. It concerns today's steps too and has its own spec, `a-lobed-leaf-s-steps-cover-what-the-tree-covers`.
- 26 Dec 2026, host, after #392 changed every tree: a far step is judged by the mean of a few trees of fixed seeds, since a hundred triangles show one tree more and its neighbour less. One rule sets the picture test's bounds for these steps, which one tree each had set before: the mean of ten seeds on the card, in software the mean of three held to the worst three of the ten and a point, and no single tree off by more than three times the bound. Eight bounds moved out and three in; RESULT.md has the table. The steps that shipped before keep their bars, held on the card by the mean of ten. The README gives the means of ten with their range, and says that the shipped spruce of 60 years is 20 % dark from above in its coarsest step, which is left to `a-step-s-needles-are-as-bright-as-the-tree-s-from-both`.
- Merging follows the owner's standing consent of 23 Dec 2026. Publishing needs the owner's word.

## Open Questions

None. A hundred triangles cover what the tree does with leaves of the same outline, less the vertices inside it.
