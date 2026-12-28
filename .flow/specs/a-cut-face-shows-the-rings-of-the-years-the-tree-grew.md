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

## Accepted on 27 Dec 2026

Owner, on the page of cuts: "those cuts are absolutely awesome!" The look is accepted as shown, for saw, axe, break, slanted cut, notch and split, and does not change any more. The one exception is the broken oak, whose splinters may become less even.

This settles R8, and R11 as far as the owner's eye goes: birch and beech were held against measured colours, the other ten species have none and stand as accepted.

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
- Later work, not in this landing: the face in three.js and Unreal (moved, see Decision Context), on the piece that falls (the rest of R6) and in our forest view; the wound closing over with a raised lip, and the face staying in view when a shoot takes the sawn end over (R5 is a flat rim today); choosing a tool from the Studio or a web page, which cut as with a chainsaw while Rust chooses freely.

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

- 27 Dec 2026, builder: the fifteen rows of a sawn face are wire 467 to 479, 489 and 490, after the redwood bark's 466. (28 Dec 2026: the last two were 480 and 481 until the ferns took those.)
- 27 Dec 2026, builder, from the review: a cut's number comes from its place, its year and its plane, so two cuts in one year differ; and a tool whose numbers make no sense is refused by name before anything is cut.
- 27 Dec 2026, host: the engine half of R6, three.js and Unreal, moves to the spec "Games cut trees and see real wood in every engine". The tool stays an argument of the cut and not a setting of the tree, and `timber.wgsl` reads only values a mesh material can carry. Checked, builder: both hold. Besides plain numbers the wood asks for one list, the outer edges of the limb's years, through `timber_edge(k)`; an engine has to bind it as a small texture or buffer.
- 27 Dec 2026, host: the tool's marks are geometry, made once in Rust for every engine, and no longer relief in the shader. Only a saw's strokes and a blade's lines stay there. The look stays as accepted; both land in one pull request. The figures are in the evidence of "Games cut trees and see real wood in every engine".

- 28 Dec 2026, host: "a cut tree keeps the height its flare and roots were laid out by. A stump must be what stood there before the cut." And: the cut asks where the wood is drawn, and the coat is laid by the wood that is left. Built by the builder in a pull request after the landing: a cut remembers how high the tree stood, how much wood it had and how long each stem was, and the foot, the roots, the leaf bases and the fibre are laid out by that. Only the foot of the nine accepted cuts changed.
- 28 Dec 2026, builder: a leaf base or a strand of fibre the saw met goes with the wood above, so up to a hand's breadth below the cut can be bare.
- 28 Dec 2026, host: closed. What is left of R5 (the raised lip, and a face that stays when a shoot takes the end over) and of R6 is named under Boundaries.

## Open follow-ups

- Flicker: of nine stems at 5 m, two go a little over the limit of 20 levels (21 and 22). The test holds one named stem.
- Many breaks at once: an oak with 38 broken faces takes 7.7 ms a frame more than with plain ones (1920 x 1080 from 5 m, a Mac). That was with the relief in the shader. As geometry, 90 sawn faces on a spruce make a frame of 20.7 ms; forty broken ones were not measured again.

## Open Questions

None. How far R5 needs new geometry is answered in Decision Context.

## Friction

Eight entries, each with what became of it (builder's proposal, accepted by the host on 28 Dec 2026):

- No `node_modules` in the worktree: the machine's setup, no work here. The edits were tested later in a checkout that has them.
- Three device tests off by 1e-8 on Apple's GPU, on the base too: left, since the gate runs them on another machine. For whoever next touches those tests.
- Few measured wood colours: proposed to the owner as work of its own, a table of measured values with sources. Ten species stand as accepted by eye.
- The compile ceiling came as a surprise: proposed, a printed count for each shader in `compile_size`.
- No photographs for an hour: proposed to the owner, a folder of licensed photographs for all such work.
- A shell guard refused harmless commands: the machine's setup.
- Chrome refused a line every native check passed: proposed, a check in `every_shader_parses_and_validates` that refuses `|` beside `<<` without brackets. The line itself is mended.
- Two pairs of Studio files differ only in case, so a Mac cannot serve it: proposed, rename one of each pair.
