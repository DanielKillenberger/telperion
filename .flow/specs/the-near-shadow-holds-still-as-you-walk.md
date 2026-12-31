---
id: the-near-shadow-holds-still-as-you-walk
title: The near shadow holds still as you walk
---

## Goal

On the landscape page flecks of light on the reeds and leaves at one's feet jump as one walks, though no plant there changes. Found while the trunks and crowns were made to hold still (`trunks-and-crowns-change-without-a-jump-as-you-walk`), whose counts leave out what lies below the trees.

## Acceptance Criteria

- **R1** [host] What a tree casts into the near shadow map does not follow its distance from the eye. Tested along 30 m of a walk.
- **R2** [host] At place 62 of the walk over the river no patch on the bank jumps in one picture, where 38 or 18 did.
- **R3** [host] Frame time and the card's memory are no worse than before on a MacBook.

## Boundaries

- The far shadow map stays as it is: it already goes by its own texel.
- No list of leaves is added or changed.

## Decision Context

### Cause

A tree casts with a share of its leaves, as many as the shadow map can tell apart. For the near map that share went by the map's texel, 5.3 cm, or by one pixel at the tree's own distance if that was wider. From 83 m off the pixel is the wider one. So with each step such a tree cast with a few leaves more, and a leaf more or less there is a fleck of light more or less at one's feet, where the map is looked at from two metres away.

Found by holding one thing at a time, the picture held at place 62 while detail walks on for 5.4 steps of 0.3 m, 40 pictures. The second build has the first review's fixes of the trunks' change:

| Held | Patches on the bank that jump |
|---|---|
| Nothing, first build | 38 |
| The whole near shadow | 0 |
| Slots, groups of leaves, wood or leaf shapes, each | 38 |
| Nothing, second build | 18 |
| The map's place | 18 |
| The map's depth | 18 |
| How many leaves each tree casts with | 0 |

### Cure

The near map's share goes by its texel alone. A tree's distance has no say in a map that lies on what is near the eye.

It costs more leaves drawn into the near map for trees from 83 m on. The map reaches 78 m straight ahead and some 100 m into its corners, and further trees throw their shade into it, so these are few.

### Results

The walk over the river on a MacBook at 1280x720, still air, 109 places, both with the trunks' and crowns' change (pull request 614) under it:

| | Before | After |
|---|---|---|
| Below the trees: patches over 3 of 255 in a quarter of a second | 16 | 0 |
| Below the trees: jumps in one picture | 30 | 1 |
| Largest of them | 8.1 | 2.8 |
| Among the trees: patches over 3 of 255 | 42 | 21 |
| Among the trees: jumps in one picture | 6 | 3 |

- The film of the bank at place 62: 18 patches jumped, none does now, and the largest change fell from 6.6 to 1.0.
- Flecks on limbs and near leaves were the same fault: of the six jumps among the trees those at 46, 63, 84 and 91 are gone. One at 70 came, on a trunk, which other walks had shown before.
- The count among the trees differs by some from walk to walk, as many patches lie close to 3; one walk each.

Cost on the same MacBook, the landscape page beside master's, three walks a load, two loads of each in turn:

| | Master | This |
|---|---|---|
| Frame, mean | 51.6 to 51.7 ms | 51.0 to 51.2 ms |
| Card's memory | 3,409 to 3,414 MB | 3,378 to 3,411 MB |

## Open Questions

- Why some flecks went on and off several times, though the share only grows as one comes nearer, was not found. With the cure they are gone.
