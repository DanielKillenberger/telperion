---
id: a-fruiting-twig-is-the-same-in-spring
title: A twig of last summer is the same twig until the buds open
after: fruit-stays-on-the-tree-through-the-winter
---

## Goal

From New Year until its buds open a tree shows last summer's twigs. Each should be the twig it was in autumn, as long and as thick. A few in ten thousand were not: a fork of a birch went from 28 to 36 cm, spruce twigs lost up to .1 mm of radius.

## Today

Measured on master 7000c2a55 with the five trees of `a_twig_with_fruit_is_as_long_in_spring_as_in_autumn`, each from 48 seeds, on two days of spring. 43 of the 48 seeds miss a bar of that test; it passes on the one seed it asks. Outside a bar are 408 of 774,614 twigs.

- **One cause.** A tree remembers how long each shoot off a limb was, and lays its twigs again by that. It lays them from where the limb stands and points now, and a limb leans a little differently each year.
  - A shoot's width was worked out from its length and from how far out in the crown it stands *now*. So most shoots off a limb came out a little thinner or thicker, some by over 2 %.
  - A fork leads by how steeply its joint rises, and a whip's joints follow how it hangs. So the forks came out longer or shorter, and at some joints there was one more or none.
- **Twigs that are missing in spring** went with their limb, all but 40 of 34,526. Seven in ten hung on a limb that was shed at New Year, three in ten on one that stands but has no leafy shoot left. The 40 are forks, no longer laid by the cause above.
- **Four trees keep under 85 % of their twigs**, three beeches of 12 years and one birch. All their missing twigs went with limbs.

## Acceptance Criteria

- **R1:** A twig that stands in autumn and in spring has the same length and the same width to a millionth, forks included, on every tree of the test, and on one whose limbs age (`paAgingRate`). The test fails without the change.
- **R2:** No bar is loosened. The one on how many twigs are kept stays as it is.
- **R3:** A twig still stands on its limb and goes with it when the limb leans.
- **R4:** What it costs in memory is measured.

## Boundaries

- No change to how a year's new shoots grow, to which limbs are shed, or to a tree drawn after its buds have opened.
- No new parameter.

## Decision Context

- Host, 30 Dec 2026: find the causes before anyone asks for another bar; if one cause explains them, cure it and leave the bar.
- A grown twig is wood. It goes with its limb, stiff, and does not grow again from where the limb points. So it is laid as it stood in summer and then turned with its limb.
- The memory was packed into 16 bits a number. With that one twig in the 48 seeds still changed, and with 32 bits another: a shoot of 7.5 internodes was laid with 7 or 8. The numbers are now kept whole, and none changes. That also ends the limit of 32,767 shoots a limb.

## Result

- **R1:** met. Over the same 48 seeds the largest change of a length or a width is under a millionth; before it was 28 % in length and 12 % in width. On the unchanged code the test fails at its first tree: forks 1.4 % longer, wood 1.9 % thinner.
  The branch with the slimmer beech (#589) had a cherry whose fork went from 8 to 16 cm. With this change on it none of its twigs changes either, over the same seeds.
- **R2:** met. The bars on length and width went from 8 %, .2 % and 2 % to a millionth. The one of 85 % is as it was.
- **R3:** met. `stance.rs` lays the twig in its summer frame and turns it about its foot.
- **R4:** the summer's memory of a spruce of 100 years, 96,362 pieces of limb, takes 13.5 MB instead of about 5. A beech of 100 years takes .35 MB, an oak of 80 years .64, a birch of 60 years .57. It is held from New Year until the buds have opened.

What is left is the bar of 85 %. Four of the 240 trees miss it, and every twig they lack went with its limb at New Year, so it measures how many limbs a year sheds and not whether twigs last.

## Friction

- Each build of the core's tests took five minutes on the shared machine, and eight were needed. Tracing from the first build what every twig is laid by, rather than one suspect at a time, kept it at that.

## Open Questions

None.
