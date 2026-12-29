---
id: a-single-leaf-seen-close-keeps-its-stalk
title: A narrow leaf with a notch keeps its stalk in a shoot
after: [a-notched-leaf-turns-about-the-end-of-its-stalk]
---

## Goal

Narrow leaves with a heart-shaped base (`cordation`) hang on their stalks where many of them are drawn as one shoot. Only the first leaf of a shoot had a stalk; the others hung free of the twig.

Who asked: the host, 29 Dec 2026. No shipped tree has such leaves, but the tree space reaches them, and a leaf hanging free of its twig is a broken tree.

## Acceptance Criteria

- **R1** In a shoot of notched leaves every blade that is drawn has a stalk from the twig on which the mask never cuts, on every level the shoot is built with but the card. The test fails without the change.
- **R2** It goes by degree: as the notch opens, the blade lets go of the twig while the stalk grows to its width.
- **R3** Shipped trees stay byte for byte at `cordation` 0. The triangles of one notched shoot are counted before and after.
- **R4** Where a coarser level takes over, the blade does not look cut free of the twig.

## Boundaries

- No new level of detail and no exception for a species.
- A notch deeper than its stalk is long stays allowed (host, 29 Dec 2026). Its lobes then pass through the twig and look like loose scraps in a shoot.

## Decision Context

**The first finding was wrong (host, 29 Dec 2026).** This spec began as "a single leaf seen close keeps its stalk", since the builder had seen the London plane's leaf without one. That picture was of the bare leaf mesh, which no plane tree draws. A tree's own broad leaf keeps one side of its stalk at every level (`retain_petiole`). Listed level by level on 20 shipped trees, the plane, the lime and every other single broad leaf reach the twig on each.

**The date palm is left as it is (host, 29 Dec 2026).** Its leaflets do use the bare mesh and lose their stalk of 1 cm on every level but the finest. 87 % of those stalks end inside the frond's midrib, and a frond from 3.8 m looks the same with the finest level forced.

**Cause.** From the second leaf on a shoot drew no stalk. It pulled the blade's lowest corner to the twig, so the blade tapered down to it. With a notch the mask cuts that part away.

**Built, 29 Dec 2026.**
- A notched leaf keeps one side of its stalk, four triangles, on corners the shoot already stored (`spray/seat.rs`). Over the row's first two hundredths its lowest corner goes back from the twig to its own place, and the stalk grows from nothing to full width. A stalk too thin for its triangles to have an area is left out of them, and the clusters of the middle level take their width from the blades alone, so the first trace of a notch changes nothing else (review, round 1).
- A willow's leaf made 5 by 1 cm on a stalk of 2 cm, `cordation` 0.15: the shoot's finest level has 884 triangles, 160 of them the new stalks of 40 leaves. Its coarser levels have 6, 64 and 120.
- The leaf meshes of 20 shipped trees are the same before and after.
- On a grown tree the coarser levels are often made anew afterwards (`steps.rs`), of the parts seen most, and the stalks are not among them. Drawn at 640 pixels where those levels take over, at 3.5 and 11.5 m, the shoot looks as it does on its finest level. The stalk is a tenth of a pixel wide there.

**Known weak spots.**
- A leaf with so few sections that its shoot already drew whole stalks on the finest level gets the stalk on its next level at once, not by degree. Left so (host, 29 Dec 2026).
- One side of a stalk is a flat strip, and seen on edge it vanishes. Left so (host, 29 Dec 2026).
- The card's width is counted in cells of a grid, so a trace of a notch can move it by a cell, about 0.02 mm on a shoot of leaves 5 mm long.

## Open Questions

None.
