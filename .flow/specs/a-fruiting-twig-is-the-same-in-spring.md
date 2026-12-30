---
id: a-fruiting-twig-is-the-same-in-spring
title: A twig of last summer is the same twig until the buds open
after: fruit-stays-on-the-tree-through-the-winter
---

## Goal

From New Year until its buds open a tree shows last summer's twigs. Each should be the twig it was in autumn, as long and as thick. A few in ten thousand were not: a fork of a birch went from 28 to 36 cm, spruce twigs lost up to .1 mm of radius.

## Today

Measured on master 7000c2a55 with the five trees of `a_twig_with_fruit_is_as_long_in_spring_as_in_autumn`, each from 48 seeds, on two days of spring. 43 of the 48 seeds miss a bar of that test; it passes on the one seed it asks. Outside a bar are 408 of 774,656 twigs.

- **One cause.** A tree remembers how long each shoot off a limb was, and lays its twigs again by that. It lays them from where the limb stands and points now, and a limb leans a little differently each year.
  - A shoot's width was worked out from its length and from how far out in the crown it stands *now*. That is every shoot off a limb that came out thinner or thicker.
  - A fork leads by how steeply its joint rises, and a whip's joints follow how it hangs. So the forks came out longer or shorter, and at some joints there was one more or none.
- **Twigs that are missing in spring** went with their limb: 97.6 % of them on limbs that were shed or bear no twig any more at New Year. The rest are forks that were no longer laid, 40 in all, by the cause above.
- **Four trees keep under 85 % of their twigs** (three beeches of 12 years, one birch). All their missing twigs went with limbs.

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
