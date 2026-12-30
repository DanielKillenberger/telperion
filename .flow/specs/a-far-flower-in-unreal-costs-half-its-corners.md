---
id: a-far-flower-in-unreal-costs-half-its-corners
title: A far flower in Unreal costs half its corners and looks the same
after: [trees-in-unreal-bear-their-fruit]
---

## Goal

Nine cherries in full bloom or in fruit draw much faster in Unreal, and nobody can tell from the picture. The flowers were by far the dearest part of them.

Asked for by the host, 30 Dec 2026, after seeing the prototype beside today's flower at 5, 15 and 40 m, also enlarged: "I cannot tell them apart. Accepted; build it as you describe, with the checks you list."

## Acceptance Criteria

- **R1:** A flower's coarsest level draws each petal as one triangle that covers what the two it had did, all from one shared foot, on a stalk and calyx that are one flat strip. Whether a flower takes this form follows from its petals: each must be two triangles on one edge from its foot. A corolla grown together and a cone keep the core's level. No species is named.
- **R2:** While no petal can show, but for the fortnight of R4 on either side, a tree that bears fruit draws a mesh without petals, with the same box and the same level distances. It never does so on a day a petal can show. A tree that flowers all year keeps its petals.
- **R3:** On the day the mesh changes, the two meshes give the same picture, pixel for pixel but for noise.
- **R4:** Changing the mesh stops no frame for several trees at once: one tree changes a frame, and a tree has its petals a fortnight before and after they can show.
- **R5:** In open bloom at 15 and 40 m, white highlights and hue hold against the level it replaces: mean colour within 2 of 255, and the share of bright pixels within a point.
- **R6:** In motion, with the eye walking and wind in the crown, the flowers do not flicker more than before.
- **R7:** The time of nine cherries of 40 years is measured before and after, in bloom and in fruit, at 15 and 40 m.
- **R8:** `[inferred]` The check "stopped after a fast season, it settles on the day itself" fails only where the fruit hangs wrong. It counted a stand between two near days as a fault, which the plugin means to do. It waits for the fruit to settle, not for a number of frames, and fails if it never does.

## Boundaries

- The plugin alone. The core's levels, the browser and three.js are unchanged.
- Shadows stay as they are, and so do the nearer levels. No Nanite.
- Leaving out flowers smaller than two pixels is a change of its own.

## Decision Context

**What a flower costs.** Measured 30 Dec 2026 on an RTX 3080, Unreal 5.9, 1920 × 1080, nine Yoshino cherries of 40 years with 1.1 million flowers, by trial builds of the far level:

| corners of a far flower | ms a frame for all flowers |
|---|---|
| 18 | about 30 |
| 28 | about 52 |
| 33 | about 58 |
| 45 (today's with fruit) | about 77 |

So a corner on every flower costs about 1.7 ms. The number of triangles and of pixels matters little: the material moves each corner by the wind, the season and the stalk.

**The prototype**, whole frames in ms:

| | before | after |
|---|---|---|
| bloom, 15 m | 103 to 105 | 70 |
| bloom, 40 m | 111 to 113 | 70 to 74 |
| ripe fruit, 15 m | 103 to 105 | 58 |
| ripe fruit, 40 m | 111 to 112 | 50 to 56 |
| no flowers at all, 15 m and 40 m | 25 to 31, 17 to 20 | |

**As merged** (R7), whole frames in ms, measured by the host on 30 Dec 2026 from 15:56 to 15:59 at a load of 3 to 11, on the same card, scene and size:

| | before | after |
|---|---|---|
| bloom, 15 m | 100 | 74 |
| bloom, 40 m | 111 | 72 |
| fruit, 15 m | 101 | 53 |
| fruit, 40 m | 109 | 50 |
| no flowers and no fruit, 40 m | | 14 |

This is not yet fast. `far-flowers-and-fruit-in-unreal-are-drawn-in-groups` goes on with it.

**R6 is missed by a hair.** A box around the crown flickers 0.2 to 0.4 % more than with the old flower. Measured on 30 Dec 2026 on one cherry in full bloom, 16 to 14 m away, 1280 x 720, 37 frames, mean over the box in steps of 255, new against old:

| | from frame to frame | from the mean of the two frames beside it |
|---|---|---|
| the eye walking | 9.585 against 9.564, 0.22 % more | 8.276 against 8.258, 0.22 % more |
| standing, in wind | 9.512 against 9.474, 0.40 % more | 8.136 against 8.102, 0.42 % more |

Each side ran twice, with the same figures to three digits. Over the whole picture it is slightly less. It cannot be seen, and the host lets it stand for 0.8.0 (30 Dec 2026).

**Tried and dropped.** A flat face of five corners for the whole flower: cheaper still, but its petals no longer catch the sun one by one. Petals of one triangle with a foot each: four corners more for the same picture.

**Changing the mesh of a tree of 123,000 flowers** makes that one frame about 20 ms longer. Nine trees in one frame made it 120 to 170 ms longer; one a frame, 10 to 25 ms each over nine frames. Hence R4. Measured at a load of 16 to 17. A tree has its petals from a fortnight before they show to a fortnight after, so a season that runs, forwards or backwards, waits for them only where it takes fewer frames for that fortnight than there are trees: at a year in 20 seconds and 60 frames a second those are 46. A season set back into bloom in one step asks all at once, and each tree then waits its turn, a frame a tree, without its petals.

**How large the one triangle is.** The petals grow until they cover, on average over all directions, what the two-triangle petals did. That is the measure the core's coarser levels are grown by. On the cherry it makes no visible difference to the two sizings tried before, the petal's surface and its area seen square on.

**What brightened the cherry.** At 15 m every build so far had 1.4 to 1.7 points more bright pixels than the level it replaces, over the point R5 allows. Neither the sizing nor the dropped stamens was the cause: with the stamens kept the picture was the same. The build gave each end corner the average of its own normal and the dropped middle's, so a petal shaded flat. With its own normal at each corner the excess is 0.9 points and the mean colour within 0.9 of 255 where the near tree draws the far flower too; from the distance it now waits for, 0.5 points and 0.6 (30 Dec 2026, `yoshino-cherry` of 40 years with fruit, brightness over 60, 70, 80 and 90 %).

**From how far.** Petals of one triangle move a cherry's outline by 0.33 cm, and the core's level had left out 0.28 cm. The level waits until the larger of the two spans the pixels it is allowed, as every other level does. Adding the two would hold it back to twice the distance: the near tree at 15 m then never draws it.

**The fruit check.** It failed in 2 of 5 runs. In 48 logged stops the fruit always hung 0.00 days off the day asked for. Five times it hung between two days 3.4 to 4.4 days apart, and it stayed so: the plugin lays no third day where two so near already give the asked one. It was never late.

**What the browser could take from it.** Not built, and not measured there. Its far flower is the core's coarsest level: 36 corners and 27 triangles for a cherry without fruit. The same form has 17 corners and 9 triangles. `a-flower-a-few-metres-away-costs-less-and-looks-the-same` has already found that the count of triangles decides on an M3 Max, and that its colour needs the calyx: a flat strip in place of the whole stalk and calyx should be judged by its check of cover and colour first. The petals of one triangle each are new to it.

## Open Questions

None.
