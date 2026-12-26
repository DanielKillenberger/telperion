---
id: a-cut-face-shows-the-rings-of-the-years-the-tree-grew
title: A cut face shows the rings of the years the tree grew
after: [a-cut-limb-ends-clean]
---

# A cut face shows the rings of the years the tree grew

## Goal

Where a stem or limb is sawn off, one sees wood: a flat pale face with the tree's own yearly rings, darker heartwood where the species forms it, and the bark as a rim. The rings are not a picture laid on the cut. They are the years this limb really grew, so counting them gives its age and a lean year is a narrow ring. In the years after, the wound begins to close from its edge.

Owner, 26 Dec 2026, with a picture of a birch sawn off at the stem and at one limb: "also being able to have cuts like this".

## What is known

- `GrowthSession::cut` removes wood between years, and the tree answers by its own traits: it sprouts, a side branch takes over, or it dies (`fn-16-environment-and-damage-response`, finished). The segment remembers the wound and forgets it by half each year.
- A search of the sources on 26 Dec 2026 found nothing that colours a cut face as wood or draws rings on it.
- The grower works out each year's sapwood and heartwood. Not known: whether the thickness added in each year is still there for a limb when it is cut, or has to be kept, and what keeping it costs.

## Acceptance Criteria

- **R1:** First, from the code: what a cut looks like today in the Studio, three.js and Unreal, with pictures of a birch, an oak and a spruce, and where a limb's yearly radii can come from. The builder sends both and a proposal with its cost in memory before building.
- **R2:** The number of rings on a cut equals the years that part of the limb has lived, checked against the grower on every shipped preset. Ring widths follow the thickness added each year within the resolution of the picture.
- **R3:** Sapwood, heartwood, pith and bark rim have the species' own colours and proportions, as parameters by degree with a source for each shipped value. No species has a rule of its own.
- **R4:** The face is flat where a saw cut it, follows the limb's true outline, and has no gap to the bark. It holds from 0.2 m to 20 m without flicker.
- **R5:** In the years after the cut, new wood closes over the face from its edge at the rate the limb thickens there; a dead stub does not close.
- **R6:** Same face in our renderer, three.js and Unreal, and on both sides of a cut: what falls has it too.
- **R7:** An uncut tree is byte-identical to the base, and uncut trees cost no more to draw.
- **R8:** Large pictures beside photographs of real cuts for the owner, who judges them.

## Boundaries

- Saw cuts only. Torn and broken wood is a later question.
- No baked ring picture.
- The fall of the cut limb itself belongs to the game or the felling demo.

## Decision Context

- 26 Dec 2026, host: goes with the owner's wish to show cuts in the demo film. Real rings are what a tree that is grown year by year can show and a shaped one cannot.

## Open Questions

- How far the closing of the wound (R5) needs new geometry. The builder says so in R1.
