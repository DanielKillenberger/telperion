---
id: a-fruiting-twig-is-the-same-in-spring
title: A twig of last summer is the same twig in spring
after: fruit-stays-on-the-tree-through-the-winter
---

## Goal

In spring, until its new shoots have their length or as long as last year's fruit hangs, a tree shows last summer's twigs. Each should be the twig it was in autumn, as long and as thick. A few in ten thousand were not: a fork of a birch went from 28 to 36 cm, spruce twigs lost up to .1 mm of radius.

## Today

Measured on master 7000c2a55 with the five trees of `a_twig_with_fruit_is_as_long_in_spring_as_in_autumn`, each from 48 seeds, on two days of spring. 43 of the 48 seeds miss a bar of that test; it passes on the one seed it asks. Outside a bar are 408 of 774,614 twigs.

- **One cause.** A tree remembers how long each shoot off a limb was, and lays its twigs again by that. It lays them from where the limb stands and points now, and a limb leans a little differently each year.
  - A shoot's width was worked out from its length and from how far out in the crown it stands *now*. So most shoots off a limb came out a little thinner or thicker, some by over 2 %.
  - A fork leads by how steeply its joint rises, and a whip's joints follow how it hangs. So the forks came out longer or shorter, and at some joints there was one more or none.
- **Twigs that are missing in spring** went with their limb, all but 40 of 34,526. Seven in ten hung on a limb that was shed when the buds opened, three in ten on one that stands but has no leafy shoot left. The 40 are forks, no longer laid by the cause above.
- **Four trees keep under 85 % of their twigs**, three beeches of 12 years and one birch. All their missing twigs went with limbs.

## Acceptance Criteria

- **R1:** A twig that stands in autumn and in spring has the same length and the same width to a millionth, forks included, on every tree of the test. The test fails without the change.
- **R2:** No bar is loosened. The one on how many twigs are kept stays as it is.
- **R3:** A twig still stands on its limb and goes with it when the limb leans.
- **R4:** What it costs in memory is measured, for one tree and for a forest of 1,024, and a forest that stands before its buds open takes no more than before.

## Boundaries

- No change to how a year's new shoots grow, to which limbs are shed, or to when a tree shows last summer's twigs.
- Every tree's twigs, in every season, move by a rounding, most by a few hundredths of a millimetre. A limb or shoot that stands within a hundred-thousandth of a mark of the growth law may come out on its other side, as it would by that much more light: a joint more, or a thick limb without its needles. It does so in every season alike.
- No new parameter.

## Decision Context

- Host, 30 Dec 2026: find the causes before anyone asks for another bar; if one cause explains them, cure it and leave the bar.
- A grown twig is wood. It goes with its limb, stiff, and does not grow again from where the limb points. So it is laid as it stood in summer and then turned with its limb.
- A year's twigs are laid by the same small numbers the tree remembers them by, in every season. Laid in summer by exact numbers and in spring by rounded ones, a shoot of 7.5 internodes came out with 7 or with 8. Remembering the exact numbers cured that too, but took nearly three times the memory (96 bytes a limb and 48 a shoot, against 36 and 16).
- The way a limb was turned about itself is remembered with it. Taken from this year's limb, a flat spray would turn (review, round 1).

- Owner, 30 Dec 2026: yes, `a_cut_tree_loads_as_it_was_seen` may ignore leaves within .1 mm of the saw, as its twin in the core does. Every other leaf must still have a match of its own in the other tree, both ways.

## Result

- **R1:** met. Over the same 48 seeds no twig's length or width changes at all; before it was 28 % in length and 12 % in width. On the unchanged code the test fails at its first tree: forks 1.4 % longer, wood 1.9 % thinner.
  The branch with the slimmer beech (#589) had a cherry whose fork went from 8 to 16 cm. With this change on it, as it stood before the first review, none of its twigs changed either, over the same seeds.
- **R2:** met. The bars on length and width went from 8 %, .2 % and 2 % to a millionth. The one of 85 % is as it was.
- **R3:** met. `stance.rs` lays the twig in its summer frame and turns it about its foot.
- **R4:** met. On the page nothing is remembered before the buds open or in summer, as before: the tree simply stands. From bud burst until the new shoots have their length, or while fruit hangs, last summer takes:

  | | before | now |
  |---|---|---|
  | oak of 40 years | 26 KB | 57 KB |
  | birch of 40 years | 39 KB | 85 KB |
  | beech of 40 years | 47 KB | 121 KB |
  | spruce of 40 years | 350 KB | 856 KB |
  | spruce of 100 years | 2.1 MB | 4.8 MB |
  | 1,024 trees of 40 years, the four in even parts | 118 MB | 286 MB |

  The rows of one tree are counted from its limbs and shoots; the forest is those multiplied up. A session in Unreal steps with last summer kept, before and now, so there it holds this all year.

**What the rounding moves**, over the 20 trees the website's maker starts from, against master dd7f66232. The two palms are the same to the bit. On the 16 others read leaf by leaf, leaf area stays within a millionth and at most 5 leaves of 390,000 come or go. The angle of a limb reads up to 1.4 degrees otherwise on the willow, the rubber tree and the witch hazel, since it follows the thickest of twigs that are equally thick. Two heavy trees were read only by a sample. The maker reads 1,500 leaves of a tree, so its leaf area reads up to 1.6 % otherwise where one leaf more moves the sample. The shipped readings fit their starts, and all four pins are current. Each rounding was also switched off by itself: with all of them off nothing moves.

**A leaf at the saw.** `a_cut_tree_loads_as_it_was_seen` compares one birch cut on screen and loaded again. With the rounding it keeps 21,835 leaves and loads 21,834. The leaf stands .06 mm from the saw. The screen parts leaves by places stored to about a tenth of a millimetre, the grower by exact ones, so a leaf that near goes either way. It is so on master: of 65 cuts of nine birches one leaf differs in 2 there and in 4 here, each within .06 mm. The test now pairs the leaves of both trees one to one. Only a leaf within .1 mm of the saw may have no partner, today one, and it fails above three.

What is left is the bar of 85 %. Four of the 240 trees miss it, and every twig they lack went with its limb when the buds opened, so it measures how many limbs a year sheds and not whether twigs last.

## Friction

- Each build of the core's tests took five minutes on the shared machine, and more than ten were needed. Tracing from the first build what every twig is laid by, rather than one suspect at a time, kept it at that.

## Open Questions

None.
