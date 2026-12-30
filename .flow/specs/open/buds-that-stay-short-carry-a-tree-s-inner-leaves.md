---
id: buds-that-stay-short-carry-a-tree-s-inner-leaves
title: Buds that stay short carry a tree's inner leaves
after: [a-twig-s-leaves-stand-at-its-joints-and-the-joints-show]
---

## Goal

Where a bud gets little light, or sits low on last year's shoot, it does not grow out: it stays a stub of a few millimetres that opens a tuft of leaves each year and gets a little longer each time. A birch bears most of its leaves this way. Today every bud becomes a long shoot or nothing, so the leaves a birch should carry on such stubs stand crowded on the joints of its long shoots. Bare, the stubs and the buds at their ends are what makes a winter twig look alive.

## Acceptance Criteria

- **R1:** A bud's outcome is one answer by degree, from a long shoot through a short one to a bud that sleeps. It follows what the grower already knows: the light at the bud, its place on its bearer's year and the strength of its bearer.
- **R2:** One new row says how readily a species' weak buds stay short, from none (0, every tree as it was) to a birch's share. No species name in the code.
- **R3:** Each year a short shoot lives it grows by its own small length, so a stub's length is its age. Given light it can grow out into a long shoot, and it dies when its light goes, by the laws long shoots have.
- **R4:** In leaf its leaves stand together at its end; bare, a bud closes it. Both stand at a joint of the bearer, by the law that places leaves now.
- **R5:** With them the stopgap in `foliage_pack/seat.rs` goes: a joint of a long shoot bears what the species' leaf arrangement sets there, one leaf or a pair, and the rest of the leaf area is on short shoots. With the row above 0 no leaf is left over at a joint, and the cap in that file is deleted, not left behind.
- **R6:** The leaf area and the number of leaves of a tree stay as they were, within 1 %.
- **R7:** A stub and its bud are one small shared mesh, laid by an instance, made for near trees alone and freed with them. The spec reports the memory for 16 near trees and the time of a frame before and after. Far trees pay nothing.
- **R8:** The value of each preset has a source that was opened, or is marked as fitted by eye on a photograph.
- **R9:** Close pictures of a birch, a beech and an oak, in leaf and bare, stand beside photographs.

## What the sources say

- **Birch:** short shoots bear two or three leaves each (Kull 2003, PMC4242242).
- **Beech:** papers on its long and short shoots are found (Suzuki 2003, PMC4257506; Cochard 2005) and give no number taken over here yet.
- **Willow:** no source found for short shoots in *Salix babylonica*. Floras describe alternate leaves along long shoots, and catkins on short leafy shoots at their sides (VicFlora). It starts at 0.
- **Oak and maple:** not settled yet; each is looked up before its value is set.

## Boundaries

- The strength of long shoots and the joints stay as they are.
- Spines on short shoots belong to the work on thorns; they can stand on the same stub later.

## Decision Context

- A short shoot is a count on its bearer's year, as leafy shoots are carried, not a shoot with points of wood (host, 30 Dec 2026).
- Birch and beech first; every other species stays at 0 until it has a source (host, 30 Dec 2026).
- It starts once the joints are merged.
