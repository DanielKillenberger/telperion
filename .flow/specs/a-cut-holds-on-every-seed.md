---
id: a-cut-holds-on-every-seed
title: "Cuts hold on the seeds asked"
after: [a-cut-tree-saved-and-grown-again-has-the-leaves-it-had]
---

# Cuts hold on the seeds asked

## Goal

What the tests promise about a cut is true of any tree, not only of the seeds they were written with.

Six core tests about cuts and limb ends each grew one or a few trees. Asked again with every seed shifted, five of them failed on master on some sets, and one failed on a ninth set. So users meet these faults on ordinary trees.

## Causes and cures

| What was seen | Cause | Cure |
|---|---|---|
| **A1.** A sawn face shows the rings of another limb beside it | The piece of wood under the face was picked by how near it stood and how thick it was | It is the piece the drawn limb runs along at that height. Just below a fork it is the piece below, not the one that begins there |
| **A2.** A sawn dead limb changes its rings, width and end when the tree is grown again | The grower cut dead wood along its straight axis, the shown tree along the drawn, rounded one | Dead limbs are cut where they were drawn, as living ones are, and keep the width they were drawn with |
| **A3.** A limb cut right at a fork ends open or thinner than drawn | The joint got a face only if the axis itself went on. A side limb that carried the axis on left it without one | The joint also gets a face when the stoutest limb on it was cut off, and a drawn limb ends at its face |
| **A4.** An end cut just past a joint faces along a crumb of wood 0.05 mm long | The last ring of the end was the joint itself | A ring less than a sliver, 0.1 mm, before the end does not count |
| **B.** Shoots are lost, or come back, at the foot of a limb | A side limb is drawn from a foot hidden in its bearer. A saw that met only that hidden length counted as a cut of the limb | A limb is asked from where it leaves its bearer. #541 built the same with the limb's own radius for the reach; the bearer's radius is the true one |
| **B, twigs.** A whole side twig, 120 leaves in the case traced, is gone when the tree is grown again | The same hidden foot, asked of the twigs by a rule of their own | Twigs are asked as limbs are |
| **B2.** A needle floats at a cut end | It stood between the saw and the shortest stub that is drawn, up to 1 mm | What stands past the place the saw met goes |
| **C.** A thorny limb ends blunt | A side bud at the very tip takes the limb on. While it has hardly grown it was no part of the limb, and too short for a point of its own | It carries the limb on from its first day, and its own end is the point |
| **E.** Leaves on the wood left of a cut limb are laid anew, 2 to 6 fewer or more | The light of each length was read at a place counted from the limb's first joint. A saw through the first stretch moves that joint, by 13 cm in the case traced | The place is counted from the limb's foot, which no cut moves |
| **F.** The face of a fallen stem is open by a square millimetre | A tool's marks can cross the bark twice. The small ring left by a dip was closed as if it went the same way round as the limb, so its patch faced backwards | The longest way round tells for all the rings of an end. The fault is older. It showed when a face took the marks of its own wood (A1) |

Not cured here, each with its own spec: a shoot that grows through older wood (`a-shoot-does-not-grow-through-its-tree-s-older-wood`), flowers on bark the saw only grazes (`a-flower-on-bark-the-saw-grazes-goes-with-it`), a topped spruce that raises no leader (`a-topped-spruce-raises-a-new-leader-on-every-seed`).

**Not every seed yet.** On nine other sets of 24 seeds the dead limbs' rings and the thorny ends hold on all. One cherry in 17 cut at 2.5 m, and a birch now and then, still has an end by a joint or a fork that is drawn otherwise once grown again (`a-cut-end-by-a-fork-is-as-wide-as-drawn`).

## Decision Context

- Host, 30 Dec 2026: all six are cured and each test asks 24 seeds at the bar it had. No bar moves, no seed is chosen, no retry.
- Host, 30 Dec 2026: the stump test follows the stem by its wood number and measures along the stem's lean. A stem that has died back has no sawn face any more; for it the same test asks that its end is closed.
- Host, 30 Dec 2026: seeds that miss for a fault with its own spec are listed by name in the test with that spec's id. A listed seed that holds fails the test, so a list can only shrink.
- Host, 30 Dec 2026: a leaf laid within 0.1 mm of the saw may stand on the cut tree and not on the one grown again. The grower ends a twig at a joint that lies less than 0.1 mm below the saw, and it asks the twig's straight line where the drawn one is a curve. Two of a tree's leaves may differ so, and none beyond the 0.1 mm. Of the 144 cuts asked, two trees have such leaves, one of them one and the other two. The trees the tests named before are still asked as they were, beside the 24 seeds.
- Builder: what the width test asks was made exact where 24 seeds showed it asked something wrong. An end cut within the wood that bears it is told by its foot. One whose whole ring lies in that wood shows nothing. A stub shorter than 1 mm is drawn 1 mm long, so its width is taken where the saw came in. An end 1 mm on, over a joint, is the same limb under the next number. A saw that takes under 0.2 mm of a tip may leave the tip whole. A palm's leaf base is no limb. The bars, 2 % of a stem's width and 5 % of a thinner limb's, are as before.
- Builder, from the reviews: the trees the width test named before are asked just as before, but for a palm's sawn leaf bases. Those now carry the number of the wood they stand on, and the old question took one for the trunk.
- Builder, from the second review: which piece of wood a face shows goes by a sliver of the wood before the tree's scale, as the grower's does.
- Builder, from the first review: a stem that has lost its sawn face passes the stump test only if no living wood carries its number.
- Builder: the needle survey over 24 spruces asks for more than 1,000 needles, since some of them bear as few as 2,457. The spruce named before keeps its 5,000 and an exact match.
- Builder: GitHub ends a test at two minutes and at 1 GiB, so the longest surveys are split by species, height or seeds. Together they ask what they asked in one.

- Host, 30 Dec 2026: title and changelog say what the table shows. Cuts hold on the seeds asked; the known ones that miss are named in the open spec.
- Builder: which wood a face shows is looked up among the pieces sorted by place, not among all of them. Five species cut at three heights each give the same faces to the bit, and a beech of 30 years is cut in 10 to 12 ms, where master took 14.5.

## Acceptance Criteria

- **R1** The six tests ask 24 seeds each and pass, with the stump list and no other exception.
- **R2** `a_limb_the_saw_grazes_falls_as_it_was_shown` passes as it is on master.
- **R3** A tree never cut is identical to the bit, but for the thorny limb ends of C.
- **R4** Saved files from before still open. Shown and grown again are the same tree.
- **R5** `dist/telperion.wasm` stays under 2,000,000 bytes.
