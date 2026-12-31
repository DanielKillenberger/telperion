---
id: a-twig-s-leaves-stand-at-its-joints-and-the-joints-show
title: A twig's leaves stand at its joints, and the joints show
after: [twigs-differ-in-strength-and-show-their-joints]
---

## Goal

A twig seen close shows where its leaves sit: a narrow ring at each joint, and the leaf at the joint. Today a broad leaf stands at a random place between two joints, and the drawn swellings are more than a centimetre long at a spacing that has nothing to do with the leaves, so a twig still reads as a wire (host, 29 Dec 2026, on the first trial: "as a long spindle between joints ... like bamboo or bone").

## Acceptance Criteria

- **R1:** A leaf, a pair of leaves and an axillary flower stand at a joint of their shoot. A joint takes what the arrangement sets there and two more; what is over keeps the place between two joints it had, as a stopgap until short shoots bear it (host, 30 Dec 2026; `buds-that-stay-short-carry-a-tree-s-inner-leaves`, R5).
- **R2:** Joints lie as far apart as the tree says: its leaves for a metre of shoot over the leaves its arrangement puts at one joint, one for alternate and two for opposite ones, or an internode length the engine has that says the same. One number for a tree and no new row. A tree that needs more than one goes back to the host first.
- **R3:** The joints are no comb: their spacing varies a little along the shoot.
- **R4:** Each joint is drawn as a ring a few millimetres long whose height follows the shoot's own thickness, in the drawn surface alone; the wood's own radius does not change.
- **R5:** The packer that places leaves and the shader that draws rings agree on every joint; a test puts both side by side.
- **R6:** No memory is added for the joints, and the other bounds are those of the spec before: 5 % on wood and time, the same leaf area, no change at the far steps.
- **R7:** Close pictures of an oak, a beech and a birch, in leaf and bare, stand beside photographs, and the twigs no longer read as wires.

## Boundaries

- No buds here; they are a question of their own.
- Colour and light stay as they are.
- `twigs_taper_from_their_bearer_to_a_living_tip` stays word for word.

## Decision Context

- "It is also the botanical truth: a leaf stands at a node, never at a random place between two. Leaves may shift for it." (host, 29 Dec 2026)
- A list of the leaves' places for each run would add 21 % to a birch's wood, 4 % to an oak's and 3 % to a beech's (measured, 29 Dec 2026). Rejected for that.
- The drawn rhythm to replace is `shoot_shape` in `crates/telperion-render/src/shaders/shoot.wgsl` and its twin `shape` in `crates/telperion-core/src/pipeline/surface/curve/tessellate/shoot.rs`.
- The near mesh has too few rings for a ring a few millimetres long, but can be given more at chosen places, as it is at branch sockets (read in the code, not tried).
- A joint's own leaves are those nearest to it, turned about it by where each stood. Setting the joints by the leaves instead would need the list above.
- With every leaf at its nearest joint and no cap, a birch bears six or more large leaves in a bunch, worse than leaves between joints (host, 30 Dec 2026).
- A leaf over the cap could go to the next joint of its shoot that has room instead. It looks airier on a birch, but a cut then moves leaves far along the twig: the birch cut again in a later year keeps its leaves on 7 of 24 trees, 19 with the cap. The cap stays (host, 30 Dec 2026).
- The first build of the joints made a birch a quarter slower to grow and an oak more: every shoot walked through the empty places of a full year. Each year's joints are listed once now, limbs are shared among threads by their leaves, and a leaf's rotation is rounded with a quarter of the conversions; the trees are the same bit for bit (30 Dec 2026).
- Carrying a leaf's span along to the next leaf, or a joint's place, saved one hundredth or less of a birch's build and was left out: leaves stand in no order within a span, so each still looks for its own joint (measured, 30 Dec 2026).
- Scars fade by the wood's thickness alone: the drawn pieces carry no age.
- A scar on one side moves its ring and leaves it level; the slope goes into the bark's normal. Tilted with the scar, rings a fifth of a mark apart ran through each other and faced inward, up to 0.9 pixels off. The card holds the slope in the 24 bits beside a ring's sky, so no memory is added (review round 3, 30 Dec 2026).
- **Where each number comes from:** birch 2 cm, Liu et al. 2019 (PMC6801603). Japanese maple 3 cm, plant patents US20200375078P1 and USPP18501P2. Teak 8 cm, within the 4.5 to 16.5 cm of Moldenke's revision of *Tectona* (1955). By eye, with no figure found: beech 2.5 cm, oak, willow, small-leaved lime, London plane and rubber tree 2 cm. A plant patent gives 7.6 to 8.9 cm for three-year nursery trees of the plane's American parent (USPP34623), which a grown plane's twigs do not reach.
- The drawing test of a curve's second slices looks at the ordinary tree at 40 years, not 30. "Host decision, 30 Dec 2026: the tree at 40 stands because the difference at 30 was measured to be the deferred float32 boundary case, and the test at 40 bounds it in absolute terms." At 30 the view the test picks here is 44 by 33 pixels, where the card draws 3,000 vertices and the reference 2,997. They part at one stretch, points 6,248 to 6,252 of run 921, whose count of pieces is the root of its sag rounded up: 0.999997862 in 64-bit numbers, so one piece, and 1.0000010 in the card's 32-bit ones, so two. Master c5b9d279c, without joints, gives the same 3,000 and 2,997 at the same stretch when it is given that camera; by itself it picks the view of 40 by 30, where both agree. At 40 years the two agree exactly, 8,622 vertices and every index, and the test asks for that.
- A twig cut among the last three or so short internodes of a year is drawn without them, while its leaves stand by the twig's old length: they are off by less than one internode there, and nowhere else. The drawing holds no length a twig had before its cut, and a word for it on each run costs every tree memory for a stub few will look at. Setting the leaves by the cut end instead makes a birch cut again shed more (14 of 24 trees kept their leaves, for 19). Left so (measured, 30 Dec 2026).
- A cut twig or limb keeps the places its shoot went on through until the year is out, and its leaves stand by those. Without them the joints moved when the saw took the rest, and of 72 cut birches (24 seeds at 3.0, 3.46 and 3.6 m) 24 lost or moved leaves under the saw; with the length alone 10, with the places 1, with the next line's rule 0. A cut birch of 20 years holds 11 to 25 KB for it, an uncut tree nothing (measured, 30 Dec 2026).
- A saw within a tenth of a millimetre past a twig's own joint ends the twig at that joint. Of 97 birches cut .04 mm over one, 12 lose or move a leaf, 44 leaves in all. Keeping the shoot's further points there as well was tried and moved none of them back, so it was left out (review round 7, 30 Dec 2026).
- A leaf takes a joint of its own limb's wood only. One at the foot of a limb stood at the last joint of the wood below, and went when its limb was cut. On the 12 shipped trees, at up to 15 years, 0 to 11 leaves a tree move for it: willow 11 of 45,120, birch 4 of 40,850, beech 6 of 13,274, Laurelin 7 of 11,714, none on seven. They move by at most 3 cm, on Laurelin 7 cm. "A leaf belongs on its own limb's wood, so the few leaves that move on uncut trees are an improvement" (host, 30 Dec 2026).
- A year's last rings end .08 mm short of one another. Ends that met were one or two rings by the rounding of a shoot's length, and the card and the core did not always agree. Shorter by a share of its length, a ring would still meet its neighbour on a shoot of some metres (review rounds 5 and 6, 30 Dec 2026).
- **Most birches miss the bar of `three birch` on master too.** It asks for an outline within 2.38 pixels of the full tree's. Over 25 seeds, the worst of eight sides in pixels, for the full tree turned by .01 radian and for its step of .28 m:

  | | turned | step | added by the step | over the bar, turned / step |
  | --- | --- | --- | --- | --- |
  | master dd7f66232 | 1.64 | 2.49 | .85 (± .07) | 5 / 18 of 25 |
  | with the joints | 1.61 | 2.45 | .83 (± .05) | 5 / 20 of 25 |

  The joints add nothing that can be told from chance, the test passes as it stands, and nothing is built for it here (host, 30 Dec 2026).
- `the_sun_reaches_a_maples_steps_as_the_maple` asks the mean of 24 maples. It asked one, which reads .90 of its own sun with the joints, a hair past the tenth allowed. Over seeds 1 to 24 the mean moves from .941 to .934, and 21 of 24 keep the bar, as many as before. The bar of a tenth stays, for the mean; no tree may go past 2.1 times the old bar of a single one; how many keep that bar is printed. "Yes, the pine's rule for the maple too (recommended)" (owner, 30 Dec 2026), for the maple alone. It turns red with either fault put back:

  | 24 maples of 15 years | Sun beyond | Sun behind | Worst tree | Within the old bar |
  | --- | --- | --- | --- | --- |
  | with the joints | .934 | 1.071 | 1.29 | 21 |
  | fault: a group counts its own leaves alone | .815 | 1.030 | 2.08 | 0 |
  | fault: a group lets all the sun through | 1.169 | 1.152 | 2.70 | 0 |

- A flower stayed on bark a saw had taken, where the plane passed just under the fork a limb leaves from. Master had the fault too. It is repaired here, in `left_by_the_saws`.
- How a shoot of one internode bends at its foot is a spec of its own, `a-shoot-of-one-internode-bends-at-its-joint` (it was R8 here; host, 30 Dec 2026).

The [31 December recovery](../evidence/a-twig-s-leaves-stand-at-its-joints-and-the-joints-show/RECOVERY.md) records the join with whole leaves and crowded twigs and checks the maker readings against the new joint spacing.
