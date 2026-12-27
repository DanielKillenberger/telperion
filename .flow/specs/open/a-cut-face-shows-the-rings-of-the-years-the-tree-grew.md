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

## Paused on 27 Dec 2026

The host paused this work so that 1.0 comes sooner; it goes on after the species run. Open are: the owner's look at the page (birch's warmth, axe and break); the review, whose first round on 8d61f5494 ended NEEDS_WORK from all three reviewers and whose findings stand in RESULT.md, none of them answered yet; the new splinters, which follow the rays, the years in which growth changed and the twist of the grain, are built and on the page, but `cut_rings` (24 levels of change at 5 m where 20 are allowed) and `faces::wood` (49 years counted along the grain where 46 are the most) fail with them, and their cost is not measured; and the wire numbers, to be renumbered from 467 once #437 and the redwood bark have landed, since the redwood bark's own row is 466.

## Acceptance Criteria

- **R1:** First, from the code: what a cut looks like today in the Studio, three.js and Unreal, with pictures of a birch, an oak and a spruce, and where a limb's yearly radii can come from. The builder sends both and a proposal with its cost in memory before building.
- **R2:** The number of rings on a cut equals the years that part of the limb has lived, checked against the grower on every shipped preset. Ring widths follow the thickness added each year within the resolution of the picture.
- **R3:** Sapwood, heartwood, pith and bark rim have the species' own colours and proportions, as parameters by degree with a source for each shipped value. No species has a rule of its own.
- **R4:** The face is flat where a saw cut it, follows the limb's true outline, and has no gap to the bark. It holds from 0.2 m to 20 m without flicker.
- **R5:** In the years after the cut, new wood closes over the face from its edge at the rate the limb thickens there; a dead stub does not close.
- **R6:** Same face in our renderer, three.js and Unreal, and on both sides of a cut: what falls has it too.
- **R7:** An uncut tree is byte-identical to the base, and uncut trees cost no more to draw.
- **R8:** Large pictures beside photographs of real cuts for the owner, who judges them.

Owner, 27 Dec 2026, on the first pictures: "Yes, but make the birch warmer. And also there needs to be a way to make these look less like a computer generated cut. Make it imperfect and textured by whatever cut it. Should also prep for stuff like axe felling the tree where we figure out the color of the exposed wood from this algorithm?" The host's design for it, as criteria:

- **R9:** One function gives the wood's colour at any point inside the tree, from its distance to the pith, the ring it lies in, sapwood or heartwood, and the way the surface runs to the grain. A saw cut, a slanted cut, an axe notch, a break and a split log all ask it. A cut along the grain shows lines and a cut across it rings, with no case for either.
- **R10:** The tool shapes the surface and the wood gives the colour. Saw, axe and break are values and not branches in the renderer. The relief is cheap, the same each time for one seed and different on every cut, and the bark's edge is slightly torn.
- **R11:** Fresh birch is a warm cream to light reddish brown, fitted to photographs with a known white. The other eleven species are checked the same way.
- **R12:** A notch cut by any two planes into a trunk gets the right wood from the same function. Felling itself is not in this work.
- **R13:** A tree with no cut costs nothing more. The cost of forty cuts is measured.

## Boundaries

- The renderer cuts limb ends. A notch is shown in a test scene only.
- No baked ring picture.
- The fall of the cut limb itself belongs to the game or the felling demo.

## Decision Context

- 26 Dec 2026, host: goes with the owner's wish to show cuts in the demo film. Real rings are what a tree that is grown year by year can show and a shaped one cannot.
- 27 Dec 2026, builder, R1: the grower did not keep a limb's yearly radii. It now keeps one byte per limb and year, 1.5 KB to 1.3 MB a tree at the presets' own ages, for every tree, since any limb may be cut in any year. Host approved this course in advance. Figures in RESULT.md.
- 27 Dec 2026, builder: an uncut tree is drawn by its old shader, and the face lives in a second one used only by cut trees. One shared shader changed up to 0.5 % of an uncut picture's values.
- 27 Dec 2026, builder: a sawn end no longer narrows. This changes cut trees only.
- 27 Dec 2026, builder, provisional: birch wood is set between the books (nearly white to light reddish brown) and the more orange photographs. The owner judges it in R8.
- 27 Dec 2026, builder, R5: it needs new geometry, a raised lip around the face, and the drawn tree must treat a shoot at a sawn end as a side shoot. Today the shoot carries the limb on and the face is lost.
- 27 Dec 2026, builder, found: a cut through a fork must be one plane through all its limbs. Built the same day: limbs that touch end on the saw's plane, and each spot of merged wood belongs to the limb whose wood was there first.

- 27 Dec 2026, builder, R9: `timber.wgsl` is written for a point in the limb and lives with the other shared shaders, so three.js and Unreal can take it over.
- 27 Dec 2026, builder, R10: the mesh follows the tool's surface and does not only shade it, since a break seen from the side is all outline. `CutTool` has eleven numbers; one at zero leaves its part out.
- 27 Dec 2026, builder, R10: the pith no longer sits in the middle. A ray from the middle of a face therefore passes the first few years by, and `cut_rings` allows for up to six.
- 27 Dec 2026, builder, provisional, R11: measured birch boards are a pale cream, photographs of cut ends are more orange. The colour follows the photographs, as the owner asked for a warmer one.

## Open Questions

None. How far R5 needs new geometry is answered in Decision Context.
