---
id: a-shoot-s-leaf-counts-for-what-it-covers
title: A shoot's leaf counts for what it covers
---

## Goal

The crowns of our hinoki, yew, sequoia, red cedar and sugi stand open although the tree counts as much leaf as a real one. Their leaves lie over one another on the shoot: a hinoki's shoot covers 32 % of what its leaves would cover lying apart. The grower counts every leaf in full and takes the crown for full, so the drawn crown is open.

After this a shoot's leaf area is what the shoot covers, and as many leaves are drawn as cover it. The tree grows the wood it grows today, and its crown is as closed as the grower takes it to be. A shoot whose leaves lie apart is drawn as it is today.

The host saw the trial's three sheets on 30 Dec 2026 and chose the fourth way: "The conifers win clearly (hinoki, yew, sequoia, cedar), plane and pine get better too, and no broadleaf gets worse."

## Acceptance Criteria

- **R1:** A shoot's *cover* is its mean outline over all directions, divided by half of one side of its leaf. It is measured on the leaf the grower counts, once for each species, and no row or species name decides it. How finely a leaf is drawn, and the small blades `axillaryFlush` adds, change neither the cover nor the tree. A single flat leaf measures 1 to within one part in a hundred on every leaf of the presets and starts in use, and on the thin, tilted and lobed ones the tests hold (host, 30 Dec 2026).
- **R2:** `fineShootLeafM2` is the leaf as it covers (host). Light, income, building and keeping leaf read it as they do today, and every row keeps its number, so every tree grows the same wood as before, limb for limb. The drawn leaf keeps its size, and as many are drawn as cover that much. A palm's frond is counted by growth and stays as it is.
- **R3:** The leaf that covers changes by degree along any blend of two species, held within one part in a hundred of what the tree grew, with no branch for conifers (host, 30 Dec 2026).
- **R4:** Every shipped preset and every start of the tree maker is shown before and after at 40 years and at its own age, three seeds, teak and hawthorn six. A preset whose picture changes is accepted only when it is as good as before or better. Nothing is merged before the host has seen that sheet.
- **R5:** Hinoki, sugi, red cedar and giant sequoia at 40 years, three seeds, stand within the leaf area over ground published for them where there is one, or the report says by how much they miss it.
- **R6:** Leaf triangles and frame time of the trees that gain most stand beside the Norway spruce, measured when the host says the machine is quiet. A near hinoki costs at most twice the spruce (host), or the host is shown both. Growing the shipped presets takes no longer than today.
- **R7:** Measuring the cover takes at most 20 ms in the browser for each species, not for each tree, lies within .02 of 60 outlines of the same shoot meshed finely, on all 32 trees, and gives the same number on every machine (host). The wasm stays under its size.
- **R8:** Saved trees and links open unconverted, with the wood they had.
- **R9:** The sugi's shoot shows .5 to .7 of its needles from the broad side, as real ones do, by its leaf rows; the red cedar's shoot is looked at the same way (host).

## Boundaries

No crown row is refitted here. How a limb ends is `the-end-of-a-living-limb-grows-on-as-a-shoot`. Overlap between shoots is not touched: the light through the crown already deals with it.

## Decision Context

**One number today.** `Arena::seg_leaf_area` is what a segment shades with (`pass2.rs`, `light.rs`), what it earns with (`limb_account.rs`, `lean_year.rs`) and what it pays for (`pass2.rs::upkeep`, `traits.rs`, `lmaC`).

**What the ratio is relative to.** A leaf of any convex shape has a mean outline of a quarter of its whole surface, which for a flat leaf is half of one side (Cauchy; given for leaves by Lang 1991, as cited in Schraik, Hovi and Rautiainen 2021, Agricultural and Forest Meteorology 296, 108238). Foresters call the shoot's mean outline over its whole leaf surface STAR, and 4 × STAR its clumping; ours is that, against one side of the leaf as we count it. Measured on our shoots as they are drawn, in the trial: Norway spruce 1.00, laurelin, telperion and the ordinary tree .99, willow .99, birch .98, oak .98, maple .98, cherry .95, beech .94, date palm .86, lime .82, plane .80, coast redwood .80, Scots pine .79, teak .77, witch hazel .75, rubber tree .72, hawthorn .72, baobab .64, acacia .57, sequoia .57, sugi .52, yew .39, red cedar .39, hinoki .37, Italian cypress .35. The spruce measures 1 because its needles are thick: what they lose to overlap they win by standing out all round.

**The extinction rows do not hold overlap already.** They are .45 (date palm), .5, .505 and .52 for every preset and start, and no source is recorded for any. One half is the value of flat leaves facing all ways. A value measured under a stand would hold overlap: Bolstad and Gower 1990 give .39 for Norway spruce. None of ours is such a value.

**Four ways were tried**, at 40 years with three seeds, on 32 trees (`.flow/evidence/a-shoot-s-leaf-counts-for-what-it-covers/TRIAL.md`):

1. Overlap taken off the shade alone: the trees overfill. The sugi carries 24 m² of leaf over each m² of ground, the red cedar 32, the yew 17.
2. Overlap taken off shade and off the most a leaf can earn, with leaf paid in full: trees starve. The sugi falls from 16 m to 5 m, hinoki and red cedar die as seedlings, pine and plane lose a fifth.
3. Overlap taken off the shade, and an overlapped leaf stands in dimmer light by the same share, with leaf paid in full. This is the ordered rule done exactly. Broadleaves hardly move. The conifers stay open: hinoki covers 3.2 for 2.5.
4. The leaf area is what is covered, in all four uses. Broadleaves hardly move, plane and lime gain a little, and the conifers close: hinoki covers 5.6, sugi 10.2, sequoia 5.9, red cedar 9.8, with the trunk no thicker than today.

**Why the fourth also pays by cover.** The rows that say what leaf costs and earns are measured on what a scanner sees. Hinoki has 5.8 m² of leaf to the kg (Osone, Hashimoto and Kenzo 2021, PLoS ONE 16, e0254599, table 1), which is .086 kg of carbon to the m², and our row says .09. Its paper treats a hinoki shoot as flat, with nothing hidden. Red cedar is measured by the frond (Edelstein and Ford 2003, Tree Physiology 23, 649 to 662; abstract only). So for scale leaves the m² of the cost row is already a m² of cover, and charging it once more for each hidden scale charges it nearly three times over.

**Where that reason is weaker.** Sugi needles are plucked and measured singly, and its shoot shows .5 to .7 of them (same table). For it, and for a plane or a lime whose blades are measured one by one, the fourth way charges the hidden part of the leaf too little.

**For which species the cost is sourced (host asked, 30 Dec 2026).** Sourced: hinoki (Osone and others) and red cedar, by the frond, from an abstract. Assumed: sugi, and every tree whose leaves overlap on the shoot and are measured one by one, which is rubber tree (.75), acacia (.71) and Scots pine (.90). Yew, sequoia, coast redwood and Italian cypress have no source here either; for the scale leaves among them the hinoki's reason holds. Lime, plane and teak no longer need it: the trial had them with three small leaves at the foot of each leaf, which #533 took away, and they cover .98 to 1. Hawthorn covers .99 now that the blades of its flush, which the grower never counted, are left out.

**The shipped numbers stay, the conifers' are restated.** The first build restated every row as its old value times its cover, under a new name, with a step that converts saved trees. That moved every tree a little: 18 core tests fell (of the nine looked into, all nine but one fail on master too once the seeds are others), and the Italian cypress came out under the row's least value. Kept, the numbers leave every tree its wood, and a tree is drawn with as much leaf as the grower always gave it. The rule in `params/saved.rs` asks for a new name so that an old value can be read as it was meant. Here every old value is read as it stands, so the row keeps its name and nothing is converted.

Where a shoot hides much of its leaf the two differ in the picture. Kept, the leaf piles up on the twigs a tree already has, and gaps stay between them (hinoki, giant sequoia at 40 years). Restated, the tree finds light in the gaps and grows shoots into them, with as much leaf drawn (hinoki 1,005 m² for 1,065). So hinoki, sugi, red cedar, giant sequoia, coast redwood and yew take their number times their cover in their own starts, which ship with a later change. Where their numbers came from is not recorded; they were read as the whole leaf of a shoot, so what they covered was a third to four fifths of it.

**How it is measured.** The shoot is built once more from the leaf the grower counts, each leaf meshed 24 along by 4 across, and looked at from 24 sides on a grid of 128 cells, from fewer the more triangles it has. The leaves lying apart are counted by the same cells as the outline they hide, so a leaf narrower than a cell is missed by both alike (review: against its exact area it counted for half, and for .96 on a grid turned for each side). What lobes and teeth cut away hides nothing, by the mask the leaf is drawn with. The drawn shoot cannot serve. Its coarser levels hide another share, by up to half. Its finest is meshed as the species' rows say, and two columns across make a needle thinner than it is: a Scots pine's then covers .80 where a fine mesh gives .89, a hinoki's .38 where it gives .32. A test also holds that no mesh row changes a tree. Against a mesh of 64 by 32 seen from 80 sides, every tree in use lies within .009; an older hinoki start, since replaced, is off by .028. A mesh of 12 by 4 misses by .026 on a lobed maple or plane, whose lobes it cuts coarsely. One flat leaf the reviewer made up falls outside the hundredth: 1 m long and 8 mm wide, widest near its foot, drawn out to a fine tip, with five shallow lobes. It measures .9874, and .9965 on the fine mesh, because 24 steps along cut its tip coarsely. No preset or start bears such a leaf, and the finding is declined (host). The answer is kept by the parameters that shape the shoot, so a second tree of a species in the same engine neither builds nor looks at anything; each worker is an engine of its own. In headless Chromium on a busy machine (load 13 to 17) the slowest of 33 trees takes 20.5 ms and 24.6 the first time a page asks; it is timed again when the machine is quiet. It runs where the tree is grown: in a worker for the explorer, the library, the portraits, the tree maker, the export and the landscape. The gift page and the page of two trees side by side (`setPair`) grow theirs on the page's own thread, and so does the explorer in a browser without workers; there it adds its time once for a species to a build that holds the page far longer.

**Between a needle and a blade.** Where a blend passes from needles to broad leaves the engine already turns the drawn shoot into single blades at one point (`ElementParams::uses_frond`). There the measured cover steps, from .22 to .97 on the way from spruce to beech, and the leaf drawn with it. What the crown covers does not step. Before this change it did: at three tenths of the way the crown stood bare, and past the switch it was full, with the same wood. A test walks that way and holds the covered leaf to what the tree grew within a hundredth. So R3 speaks of the leaf that covers and not of the ratio, whose step is the switch's. The switch is older than this change and has its own spec, `needle-shoots-turn-into-blades-by-degree`.

## Open

- What a near hinoki costs to draw is decided on the build, in a quiet slot the host gives. Above twice the spruce, its shoot's 5,276 triangles are the cure, not less leaf (host).

## Quick commands

`cargo test --profile ci -p telperion-core --test generation_limit_guard`
