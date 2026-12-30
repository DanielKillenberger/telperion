---
id: a-shoot-does-not-grow-through-its-tree-s-older-wood
title: "A shoot does not grow through its tree's older wood"
---

# A shoot does not grow through its tree's older wood

## Goal

A young shoot that meets a limb of its own tree does not come out on the other side. Today it does, on whole trees and on cut ones. It is seen best on a stump: a stem stands in the middle of the sawn face, and nothing the saw left could have grown there.

## What was seen on 30 Dec 2026

**On a stump.** Found while the cut tests were asked of 24 seeds (`a-cut-holds-on-every-seed`). Four trees grow something through their own sawn face in the three years after the cut, level across the lower stem: silver birch seeds 4 and 15, Oregon white oak seeds 2 and 22. Measured along the stem's own lean, birch 1 and 18 and oak 9 and 20 join them (oak 9 no longer does since a topped tree's new leader grows with the lost one's share); on oak 20 it is a shoot 5 mm thick that runs through the outermost tenth of the stem, 1 cm under the face.

In the picture of the birch a pencil-thin, leafy shoot stands upright near the middle of the pale face, with nothing at its foot: it began on a side of the stem below the face, ran up inside the wood and came out through the cut. Beside it stands an ordinary side shoot that left the stem at its rim, as it should.

**A leaf on a stump.** Oregon white oak seed 7, 40 years, sawn at 0.7 m: a low limb 1.4 cm thick lies wholly inside the stem, which has grown over it, and still bears shoots there. One of its leaves has its foot 2.4 cm under the sawn face and its blade stands up through the wood.

**On trees never cut.** Counted: side limbs and twigs whose middle runs through a limb over 2 cm thick, at least three of its radii away from their own foot, and at most half as thick as it. Eight seeds each:

| Tree | Shoots through older wood, per tree |
|---|---|
| Silver birch, 9 years | 0 to 1 |
| Oregon white oak, 23 years | 1 to 6 |
| European beech, 25 years | 3 to 10 |
| Scots pine, 25 years | 0 |

On a whole tree it reads as a twig that leaves a limb where none was borne. In a full crown it is hard to find; close by and in winter it shows.

## Cause

Counted on 30 Dec 2026 in the drawn wood of 24 seeds each of the four trees: of 920 shoots of 96 trees that run through older wood, 907 are **twigs laid when the tree is drawn**. The other 13 are limbs the grower grew. The ground turns a twig as it is laid; nothing asked whether wood stands in its way.

The first cause written here, the grower's year, holds only for the 13.

## Cure tried on 30 Dec 2026: right on a standing tree, not finished

A twig ends at its last joint before it meets a limb of its own tree more than twice as thick as itself (`grow/bark.rs`). Its bud died there. A bud that opens into other wood never breaks. Where the wood a twig began in hides more of it than its collar, it is bare as far as the bark. A twig asks only the grown limbs, never another twig, through a grid of the limbs. Growth does not change: the grower's tree is the same to the bit.

| 24 seeds each | Twigs through older wood, before | with it | Limbs through limbs |
|---|---|---|---|
| Silver birch, 9 years | 55 | 0 | 0 |
| Oregon white oak, 23 years | 171 | 6 | 1 |
| European beech, 25 years | 649 | 3 | 12 |
| Scots pine, 25 years | 32 | 0 | 0 |

It costs next to nothing: growing and drawing the oak of 60 years takes 0.2 % fewer instructions, the beech 0.3 % and the birch 3.3 % fewer, for they draw less, and the pine 0.6 % more (release build, `scripts/count_instructions.py`).

It breaks older promises, so it is not merged. Of 326 tests about cuts and some hundred about twigs and leaves, 17 or so turn red, for three reasons:

1. **A twig does not keep its way.** Whether it still has its last joint turns on millimetres, and wood hangs a little differently in winter, in spring and after a cut. So a twig may gain or lose an internode between autumn and spring, or when a saw goes through the tree elsewhere. Asking the limbs that stood before the cut, as thick as they were, helped a little only.
2. **Leaf is lost.** The leaf past the end is not drawn, and on a young tree up to a tenth of the crown goes with it. A limb must not crowd it on its other twigs either: one birch then packed 57,096 leaves on a stub of 3 mm.
3. **A few tests name a tree** that is another one now.

**Proposed next:** decide once a year and remember it. In summer it is noted for each twig that wood ends after how many joints it does, by the twig's key, as `TwigEnd` notes where a cut ended one. The note goes with last summer's memory (`Autumn`), which is made once for a drawing and not every year, and with the record of a cut (`Unfolded`). Winter, spring and a cut tree then read the note and ask nothing. The leaf past the ends is shared by all limbs, so that the crown carries what it grew. A tree drawn out of full leaf with no memory of a summer has no note, and is still open.

**Left in any case:** limbs that grew or thickened into one another, 13 on 96 trees. That needs contact in the grower's year, and changes every tree.

**On the stumps** 46 of 48 trees held with it, where 39 do. Two did not:

- *Oak 22.* A shoot wakes on a side limb close to the stem, grows straight up into the leaning stem and comes out through the face. It is a limb of the grower's own. Letting the bud break only where its bearer comes out of the bark did not cure it.
- *Birch 1.* A twig that begins 28 cm beside the stump passes 8 cm over the face, through the open air. It goes through no wood; the test counts every leaf up to 10 cm over the face.

## Decision Context

- Host, 30 Dec 2026: a spec of its own. The rule that a tree never cut stays the same to the bit is lifted here: trees may change, and pictures decide.
- Host, 30 Dec 2026: until then the stump test keeps its promise. It lists the seeds above by name with this spec's id, and fails when one of them starts to hold, so the list can only shrink.

## Acceptance Criteria

- **R1** No shoot of the four trees above runs through wood more than twice as thick as itself, over 24 seeds each, by the count above.
- **R2** The list of seeds in the stump test is empty and gone.
- **R3** Pictures of the six pilot species before and after, summer and winter, are judged by the host.
- **R4** Growing the 60-year oak takes at most 3 % longer.
- **R5** Saved files from before still open.

## Boundaries

- No species branch. No row, unless how readily a shoot turns is found to differ between species in a cited source.
- Limbs that grow together where they touch are not part of this.
