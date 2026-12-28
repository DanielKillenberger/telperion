---
id: a-cut-tree-saved-and-grown-again-has-the-leaves-it-had
title: "A cut tree saved and grown again has the leaves it had"
after: [a-cut-limb-keeps-its-width]
---

# A cut tree saved and grown again has the leaves it had

## Goal

A tree is cut in two ways. At once, the drawn tree is parted where the saw goes. When it is saved and opened again, or grows on, it is built again without what fell. The rebuilt tree then has more leaves than the player saw standing: 5.6 % more on a birch.

Its sawn twigs also lose their cut faces.

After this, a cut tree that is opened again is the tree the player saw: it has the leaves and the cut faces the parted one had.

## What is known

Silver birch of 20 years, seed 7, cut level by a chainsaw at half its height (3.46 m), measured in the core on 28 Dec 2026 with the change "A cut limb keeps its width":

| | leaves |
|---|---|
| parted | 19,113 |
| built again | 20,175 (5.6 % more) |
| parted, stiff wood | 17,467 |
| built again, stiff wood | 18,785 (7.5 % more) |

- With stiff wood limbs spring far less, and the difference stays. So the spring does not explain it; how much it adds was not measured.
- No leaf of the rebuilt tree stands more than 5 cm over the cut. The surplus is below it.
- In the parted tree 1,663 leaves that hang below the cut fall, because the twig or limb that bore them was severed.
- Cut at 1.3 m the same birch keeps 98 leaves parted and 315 built again. The whole tree had only 190 below that height, so the rebuilt one bears some it never had there.
- The Unreal check of a saved tree found the same: 19,850 leaves for 18,939, 4.8 % more, over its bar of 2 %. It stays red until this is built.
- **The faces.** The same check, on the join of `656dbfab1`: all cut faces of the saved birch together measure 205 cm² for 218, 6 % less, over its bar of 5 %. In the core the birch above has 195 cm² parted and 189 built again, 3 % less, and 215 and 206 with stiff wood. The likely cause, not proven: about 35 sawn twigs up to 7 mm get a face when the tree is parted and none when it is built again, because the crown's own trim ends them.

**Where it comes from, read in the code and not proven by a run:** a cut leaves each limb a share of its shoots (`Trim`, `pipeline/grow/trim.rs`), not which ones. Building the tree again lays that share anew along the wood that is left.

## Decision Context

- Host, 28 Dec 2026: the parted tree is right. A severed twig's leaves fall with it, and a saved tree that is opened again must be the tree the player saw. The rebuilt one must not lay shoots anew in place of the lost ones.
- Host, 28 Dec 2026: the faces belong here too. One promise: a saved tree loads as the tree the player saw. This is built first after "A cut limb keeps its width".
- Host: the bar of 2 % stays, and this is not built in "A cut limb keeps its width".

## Acceptance Criteria

- **R1** A tree never cut is identical to the bit.
- **R2** Parted and built again, the birch above keeps the same number of leaves within 2 %, at half its height and at 1.3 m, with its own wood and with stiff wood.
- **R3** The rebuilt tree bears no shoot that the parted one lost, and none it never had: with stiff wood each of its leaves stands where the parted tree has one.
- **R4** A cut tree that is saved and opened has the leaves it had before it was saved.
- **R5** Every twig the saw went through has a cut face on the rebuilt tree as on the parted one, and all faces together measure the same within 5 %.
- **R6** In the years after the cut the tree grows new shoots by its own law, as it does now.

## Boundaries

- No row, no species branch.
- The faces and widths of cut limbs are the earlier change's. Only the twigs' faces are this one's.

## Open questions

- Not checked: whether this is new with today's growth. An earlier Unreal run did not show it.
- Not measured: other species, and what remembering the lost shoots costs in a saved tree.
