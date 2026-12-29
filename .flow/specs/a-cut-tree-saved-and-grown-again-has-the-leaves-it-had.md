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
- Host, 28 Dec 2026: a cut tree built again keeps the crown's shade until it grows. What it remembers stays small, and a tree never cut stays the same to the bit.
- Host, 28 Dec 2026: the spring is taken out of the cut, since what is saved must equal what was shown and the tree on screen never sprang. A freed limb lifts in the year after. The person may still object.
- Builder: a cut remembers, for the rest of its year, what the leaves were laid by before it: where the leaf hung that shades the rest, the crown's reach, two numbers for how limbs share their leaf, and each limb the cut met as it was whole (`grow/unfolded.rs`). The next year forgets it. Nothing of it is in a saved file, so files from before open the same way.
- Builder: seven causes, each found by a run.
  1. The rebuilt tree laid its leaves anew, by the light and the reach of the smaller crown.
  2. A limb an earlier year had cut was counted as whole.
  3. The grower let freed wood spring up within the cut, into the saw again.
  4. A twig just behind a fresh face was moved or dropped, 135 leaves on the birch.
  5. A leaf went with the nearest point of a limb's line and not with the nearest place on its wood, so beside a fork a few went the wrong way when the drawn tree was parted (`Parting::takes`, and `hang.rs` in C). 38 leaves of the birch.
  6. A twig the crown's own trim ended had no face.
  7. A limb the cut left without a leaf drew none of its twigs, the stubs under the saw included (review round 1, S4). 24 faces over 18 cuts in six species. It keeps the stubs of the twigs the cut met until the next year, as the parted tree shows them. "A cut limb ends clean" had asked for no stub on such a limb; that holds from the next year on, and its test now says so.
- Builder: without the spring a cut end showed a fault of "A cut limb keeps its width". A limb's drawn run goes on past a dead tip into a side shoot that bears leaves. The tree a cut is measured on has no twigs, so there nothing bore any, and the shoot was read as a side limb, 0.3 mm of 1.8 too thin. It is now told which joints bear (`Tree::bearing`).
- Builder: a twig is drawn from ring to ring, first from its foot inside the limb. Built again, the sawn one ended at its wood's own radius, up to half again too thick. It now ends on the line to the ring its internode went on to (`Tree::past`). It ends on a straight line there, and the shown twig on the curve of the whole one.
- Builder, after review round 1: leaves on a limb's own wood are matched by how far from its foot they stood (S2), a twig's width holds on a tree drawn larger (S3), and a cut tree drawn with a part of its leaves says that part of what stands, not of what fell (S5).
- Builder, after review round 2 (S1): out of full leaf, a tree's wood stands higher by the leaf that is not there, and a cut took some of that too, so a cherry at its birthday sank by up to 4 mm when it was built again. A cut now also remembers how the leaf each limb held up bent it, 24 bytes a limb, until the next year (`Unfolded::hung`). The cut itself is still made on the tree as it hangs in summer, which is how a growing tree is cut and picked by its written contract. That part is parked: "A tree cut out of full leaf opens as it was shown".
- Builder, after review round 2 (S4, S7): which limbs are too thick and shaded to bear a leaf is no longer told anew within the year. A cut that took the last leafy limb of an oak made 42 leaves appear on others. A tree left without any leaf keeps its stubs for the year, and a limb without a shoot has none to thin.
- Builder, after review round 3: what is remembered of a limb is the arm its leaf bends it by and the length it had, not the weight and where it hung (S1). A limb that lost leaf of its own still moved, 0.015 mm at most on a cherry of 20 years; now no standing wood of a cherry or a birch moves by more than 0.0003 mm, bare, in part leaf or in full (`no_wood_stirs_in_the_year_of_a_cut_whatever_leaf_hangs`). A test build without `geometry` no longer asks for the cut outline (S8).
- Host: the step test of the two conifers ran into its 120 s on a slow GitHub runner, and that of birch and willow took 91.5 s. Each species has its own test now, with the same trees, seeds and bars.
- Host, 29 Dec 2026: the lean of a rebuilt sawn end goes with the limb's foot: parked, "A rebuilt sawn end leans as the saw left it".
- Builder: a limb that lost any leaf is wounded, however little. A loss under 0.2 % used to round to no wound.
- Builder: the npm package parts a drawn tree and never cuts a growing one, yet carried the code. It would have passed its ceiling of 2,000,000 bytes by 9,480. The core's new feature `cuts` leaves it out there: 1,994,263 bytes, 339 less than the master it was built on, and 1,971,457 joined with 4edca72c8. It is on by default, for C, Unreal and the renderer.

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

## Result

The birch of the Unreal check, 20 years, seed 7, cut at half its height, saved, opened and grown again through the C library:

| | stood | opened again | lost | new |
|---|---|---|---|---|
| master a8883f3d2 | 21,238 | 28,920 | 10,473 | 16,388 |
| this change | 21,276 | 21,276 | 0 | 0 |

- **R1:** the whole mesh of seven shipped species has the same digest as on master f462cafa2.
- **R2, R3:** leaves parted and built again, birch at 3.46 m and 1.3 m: 21,472 of 21,472 and 91 of 91; with stiff wood 19,471 of 19,472 and 180 of 180. Cut again two years later, 27,343 of 27,343.
- **R4:** `a_cut_tree_loads_as_it_was_seen` in the C library: the same count, none lost and none new within a centimetre.
- **R5:** the birch's faces together are within 1 %. Over 18 cuts in six species each face shown was looked for by itself (`every_twig_the_saw_met_shows_its_face`): each is there, or lies inside a thicker limb's face or, on a stub under 2 mm, inside the wood it stands in.
- **R6:** the tests of the years after a cut pass, two of them on other seeds: a stump keeps its face as often as before, 16 of 24 over twelve seeds of birch and oak, and an oak that loses its own does so a year later.
- **Wider:** 56 more cuts: seven species, two seeds, at a quarter, a third, a half and 0.7 of the height. In 40 the same leaves stand to a millimetre.

What still differs, by its cause:

- **The tilt of a sawn end.** Place and width agree, but the rebuilt limb's last ring leans otherwise, and a slanted face is then longer or shorter: one of 6 cm on an oak measures 241 cm² for 143. So all faces together differ by more than 5 % in some cuts: by 11 % on a spruce and on an oak. The birch R5 was measured on stays within 5 %. This is how the earlier change draws an end: it keeps the ring's place and width and not its lean. Keeping the lean too would cure it: parked, as above.
- **A foot hidden in a limb.** A side branch that leaves a limb just at the cut ends inside that limb's own face. Its face is counted on one tree and not on the other, and nobody sees it: 13 % of all faces on one pine.
- **A sawn twig's width.** About 1 in 60 of these faces is 3 to 11 % off, a few tenths of a millimetre, since the shown one follows the whole twig's curve and the rebuilt one a straight line.
- **A drooping limb that only grazes the saw** falls when the tree is parted and stands when it is built again: 247 needles of 14,151 and three faces on one spruce.
- **A needle at a sawn twig's end** may go either way: on a spruce up to 3 in 1,000 stand elsewhere.
- **A twig that leaves its limb just at the cut** is taken when the tree is parted and stays when it is built again, or the other way round: 28 needles on one pine of 547 and on one oak of 14,915.
- **A cherry at its birthday** is not in full leaf and stands a few millimetres higher than in summer, where it is cut when it is built again. What stands keeps still, but near the saw up to 1 leaf in 25 is missing, and up to a third of its thin twigs' faces, by which one cut has 7 % less face.
- **A date palm cut below its crown** keeps its lowest fronds when it is parted (775 leaflets), and none when it is built again. So it was before: the grower takes all fronds from a palm that lost its top.
- **An old oak's limb that runs almost level** is met 0.4 m further along on its own wood. The earlier change draws it a little off where it grew.
- **In the year after,** twigs of a shortened limb take new places along it.

## Friction

- The package's size was looked at last, on the finished change, and stood over the ceiling. About 30 minutes. A line in the narrow checks that names the size and what is left would have told it on the first build. Proposed to the host.
