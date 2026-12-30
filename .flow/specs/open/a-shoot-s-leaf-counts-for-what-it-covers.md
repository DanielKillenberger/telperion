---
id: a-shoot-s-leaf-counts-for-what-it-covers
title: A shoot's leaf counts for what it covers
---

## Goal

The crowns of our hinoki, yew, sequoia, red cedar and sugi stand open although the tree counts as much leaf as a real one. Their leaves lie over one another on the shoot: a hinoki's shoot covers 37 % of what its leaves would cover lying apart. The grower counts every leaf in full, finds the crown full, and stops.

After this a shoot's leaf area is what the shoot covers, so a tree of overlapping leaves grows shoots until its crown is as closed as its light allows. A shoot whose leaves lie apart counts as it does today.

The host ordered the trial on 30 Dec 2026. **No engine build starts before the host has seen its sheet and answered the question under "Open".**

## Acceptance Criteria

- **R1:** A shoot's *cover* is its mean outline over all directions, divided by half of one side of its leaf. It is measured from the shoot the tree draws, once for each species, and no row or species name decides it. A single flat leaf measures 1 to within one part in a hundred, tilted, cut or lobed. `[inferred: the hundredth]`
- **R2:** `fineShootLeafM2` states the leaf area a shoot covers, and the drawn shoot carries that area divided by its cover. Light, income, building and keeping leaf all read the one number, as they do today.
- **R3:** The cover changes by degree along any blend of two species, with no step and no branch for conifers.
- **R4:** Every shipped preset and every start of the tree maker is shown before and after at 40 years and at its own age, and the host judges them. A preset whose picture changes is accepted only when it is as good as before or better. Where the drawn leaf should stay as large as it is, the preset's row is restated as its old value times its cover.
- **R5:** Hinoki, sugi, red cedar and giant sequoia at 40 years, three seeds, stand within the leaf area over ground published for them where there is one, or the report says by how much they miss it.
- **R6:** Leaf triangles and frame time of the trees that gain most stand beside the Norway spruce, measured when the host says the machine is quiet. A near hinoki costs at most twice the spruce (host, 29 Dec 2026), or the host is shown both. Growing the shipped presets takes no longer than today.
- **R7:** Measuring the cover costs under a tenth of a second for each species, or it is kept with the shoot. The wasm stays under its size.

## Boundaries

No crown row is refitted here. How a limb ends is `the-end-of-a-living-limb-grows-on-as-a-shoot`. Overlap between shoots is not touched: the light through the crown already deals with it.

## Decision Context

**One number today.** `Arena::seg_leaf_area` is what a segment shades with (`pass2.rs`, `light.rs`), what it earns with (`limb_account.rs`, `lean_year.rs`) and what it pays for (`pass2.rs::upkeep`, `traits.rs`, `lmaC`).

**What the ratio is relative to.** A leaf of any convex shape has a mean outline of a quarter of its whole surface, which for a flat leaf is half of one side (Cauchy; given for leaves by Lang 1991, as cited in Schraik, Hovi and Rautiainen 2021, Agricultural and Forest Meteorology 296, 108238). Foresters call the shoot's mean outline over its whole leaf surface STAR, and 4 × STAR its clumping; ours is that, against one side of the leaf as we count it. Measured on our shoots: Norway spruce 1.00, laurelin, telperion and the ordinary tree .99, willow .99, birch .98, oak .98, maple .98, cherry .95, beech .94, date palm .86, lime .82, plane .80, coast redwood .80, Scots pine .79, teak .77, witch hazel .75, rubber tree .72, hawthorn .72, baobab .64, acacia .57, sequoia .57, sugi .52, yew .39, red cedar .39, hinoki .37, Italian cypress .35. The spruce measures 1 because its needles are thick: what they lose to overlap they win by standing out all round.

**The extinction rows do not hold overlap already.** They are .45 (date palm), .5, .505 and .52 for every preset and start, and no source is recorded for any. One half is the value of flat leaves facing all ways. A value measured under a stand would hold overlap: Bolstad and Gower 1990 give .39 for Norway spruce. None of ours is such a value.

**Four ways were tried**, at 40 years with three seeds, on 32 trees (`.flow/evidence/a-shoot-s-leaf-counts-for-what-it-covers/TRIAL.md`):

1. Overlap taken off the shade alone: the trees overfill. The sugi carries 24 m² of leaf over each m² of ground, the red cedar 32, the yew 17.
2. Overlap taken off shade and off the most a leaf can earn, with leaf paid in full: trees starve. The sugi falls from 16 m to 5 m, hinoki and red cedar die as seedlings, pine and plane lose a fifth.
3. Overlap taken off the shade, and an overlapped leaf stands in dimmer light by the same share, with leaf paid in full. This is the ordered rule done exactly. Broadleaves hardly move. The conifers stay open: hinoki covers 3.2 for 2.5.
4. The leaf area is what is covered, in all four uses. Broadleaves hardly move, plane and lime gain a little, and the conifers close: hinoki covers 5.6, sugi 10.2, sequoia 5.9, red cedar 9.8, with the trunk no thicker than today.

**Why the fourth also pays by cover.** The rows that say what leaf costs and earns are measured on what a scanner sees. Hinoki has 5.8 m² of leaf to the kg (Osone, Hashimoto and Kenzo 2021, PLoS ONE 16, e0254599, table 1), which is .086 kg of carbon to the m², and our row says .09. Its paper treats a hinoki shoot as flat, with nothing hidden. Red cedar is measured by the frond (Edelstein and Ford 2003, Tree Physiology 23, 649 to 662; abstract only). So for scale leaves the m² of the cost row is already a m² of cover, and charging it once more for each hidden scale charges it nearly three times over.

**Where that reason is weaker.** Sugi needles are plucked and measured singly, and its shoot shows .5 to .7 of them (same table). For it, and for a plane or a lime whose blades are measured one by one, the fourth way charges the hidden part of the leaf too little.

## Open

- A hinoki with this much leaf may cost up to about three times the spruce near by (TRIAL.md, a busy machine). A cheaper near shoot would then have to come with it.
- The host's rule was that an overlapping leaf is still paid for in full. The third way does that and does not close the crowns; the fourth closes them and pays by cover. Which one is built is the host's decision.

## Quick commands

`cargo test --profile ci -p telperion-core --test generation_limit_guard`
