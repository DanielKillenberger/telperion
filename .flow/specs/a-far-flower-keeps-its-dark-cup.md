---
id: a-far-flower-keeps-its-dark-cup
title: "A far flower keeps its dark cup"
after: [the-yoshino-cherry-is-broad-again]
---

## Goal

A cherry in flower is as bright in its far steps as at full detail, also against a low sun. The coarsest step of its flower was 8 % too bright there (`every_step_keeps_the_cover_and_colour_of_the_finest`), on 9 of 12 trees, with the cherry of 0.7 and the one before it.

## Background, measured on 29 Dec 2026

Yoshino cherry of 20 years, seeds 42 and 1 to 11, the coarsest step at its own distance, sun 20 degrees high before the eye, Apple M3 Max. Each row gives the step one part of the finest flower; "off" is the red channel on the worst tree.

| The step has | off |
|---|---|
| all of its own | +8.5 % |
| the finest's stamens | no change |
| the finest's petals, and a cup open at the top | +6.5 % |
| the finest's stalk and cup | +0.6 % |

- **The cause is the cup.** The calyx under the petals is 3 mm wide and dark red, and is about 14 % of what is seen of the flowers. The three coarsest steps left it out and the fourth left it open under the petals, so petals or the next flower showed in its place.
- The light is not at fault. Light let through, shine, the petal seen edge-on and the shade between flowers were each read alone; all rise with the share of petal in the picture, and with the finest's cup in the step the whole error is gone.
- The step was right in outline: it covered as many pixels as the finest, to 1 %. That is why the measure of its deviation did not see it.

## What was built

Every step's stalk ends in a three-sided cup, closed under the petals. The three coarsest widen straight from the stalk to the petals: 15 triangles where the bare stalk took 6. The next keeps the cup's waist: 21 where it took 18. The finest two lose six triangles without area. No step is drawn from nearer or farther than before.

| step | worst of 12, before | after |
|---|---|---|
| coarsest | +8.5 % | +6.3 % |
| second | +7.3 % | +5.5 % |
| third | +5.5 % | +4.3 % |
| fourth | +3.2 % | +3.0 % |

## Acceptance Criteria

- **R1:** A run names the cause before anything is changed.
- **R2:** `every_step_keeps_the_cover_and_colour_of_the_finest` is green for all its plants, no bar moved, and each of the 12 cherries is under the bar.
- **R3:** Every step of a flower with a stalk draws the closed cup, held by a test in the core; a flower without a stalk draws none.
- **R4:** The time per picture is measured before and after.
- **R5:** The README of `packages/three` gives the cherry's figures for the crown that ships.

## Boundaries

- No parameter, no species branch, no change to a shader or to a bar.
- The steps of `packages/three` are other meshes and are not touched. A forest in Studio draws petals and fruit alone and no stalks (`forest/tree/blossom.rs`), so it does not change either.

## Decision Context

- **Cost (R4).** A cherry of 40 years with 134,760 flowers at 1920 x 1080, median of 40 pictures, read back included, three runs: 20.6 to 23.8 ms where a metre is 100 pixels, 30.2 to 31.4 at 170, 30.5 to 31.0 at 300, 6.7 to 6.8 at 40. The first is the distance at which nearly every flower is drawn in its coarsest step.
- **Cheaper cups were tried.** One triangle for a lid costs 0.7 ms less and leaves +7.5 %; a cup that starts in a point costs 0.7 ms less and leaves +8.7 %. Neither has room under the bar.
- What is left, 6 %, is a three-sided cup being slimmer than a round one. Widening it by the share it lacks was tried and won 0.4 %; it needs a change to the shader and was left.
- **From above, `packages/three`** (R5): its groups of 1.6 m and wider are still 16 to 19 % brighter than the tree, mean of ten trees. That is another fault: the groups of 0.8 m and less are within 4 %, so it grows with the width of the groups and is not the cup.

## Open Questions

- **A cheaper far flower.** The cost of a cherry in full view is its flowers' far steps, not the cup alone: about 24 ms at 1080p on an M3 Max with 135,000 flowers, each 27 triangles in the coarsest step (petals 10, stamens 2, stalk and cup 15). Nine triangles more cost 3.3 ms, six 2.6 ms, and three vertices fewer nothing, so the count of triangles is what to cut. None of these is tried:
  - The flat card that already stands for a flower under 4 pixels, taken from nearer, with the cup's share of dark red in its colour. It would replace all 27.
  - A step for a whole cluster of flowers, between the single flower and the card.
  - A bare stalk of fewer than six triangles where it is thinner than a pixel.
  Each has to pass `every_step_keeps_the_cover_and_colour_of_the_finest` over the twelve trees with its bars as they are.
- Why a wide group of a cherry's flowers is too bright from above in `packages/three`. Not looked for.
