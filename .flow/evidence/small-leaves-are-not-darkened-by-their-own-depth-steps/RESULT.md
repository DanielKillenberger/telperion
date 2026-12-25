# Small leaves are not darkened by their own depth steps

Measured 24 Dec 2026 on an RTX 3080. A leaf now takes less of the darkening between near surfaces the smaller it is on the screen, by the measure its other fine detail already fades with (`leaf_filter`). One function, `leaf_occlusion` in `common.wgsl`, serves Studio and forest. No new number.

## R1: the cause, by runs

Green, mean of three suns, against the finest level, in percent, with the leaf poses (#356) on top. The compound leaf is the beech with 24 leaflets; steps from the farthest to the nearest.

| Variant | Compound leaf | European beech as shipped, 30 years old |
|---|---|---|
| As it was | -11.9, -8.4, -5.8, -7.1 | -6.7, -6.9 |
| The surface always faces the eye, so no guessed direction | -10.2, -8.0, -5.6, -7.1 | -6.1, -6.7 |
| Without its short sun shadow | -11.3, -7.4, -5.0, -6.4 | -5.7, -5.5 |
| Each leaf takes what stands at its pixel, whatever its depth | -11.7, -8.3, -5.9, -7.1 | -6.6, -6.8 |
| The search finds nothing | -6.2, -2.9, -0.9, -1.8 | -0.8, -1.5 |
| All of it off | -5.7, -1.9, -0.1, -1.2 | +0.2, -0.2 |
| **Built** | **-5.7, -1.9, -0.1, -1.8** | **+0.1, -0.6** |

The spec named the guessed direction. That is refuted. The search itself is the cause: it takes the leaves a few texels away for walls, and a few broad blades for more of them than many small ones.

## R2, R3: the steps

`element_steps` passes with #356 on top, limits unchanged. Farthest steps, green: Scots pine +3.8 %, Norway spruce -1.7 %, date palm (a compound leaf) -5.1 %, European beech +0.1 %. Needles, flowers and the palm read the same before to 0.2 %.

The beech as shipped, 30 years old, is now part of the test. Without #356 on top its farthest step was -6.3 %, over the limit of 6, and is +0.3 % now.

**Found beside it, not cured:** the date palm's farthest step covers 0.914 of its full leaf, where the test's plants must keep 0.95. It did before too, and the palm is not among the test's plants.

## R4: near views

Nine views from 3 to 10 m, 1400 x 1080, before and after. The oak's root foot is the same to the bit. No view has more than 0.2 % of its pixels moved by more than 8 levels of 255; the largest move is 37, on single far twigs' leaves. I saw no difference in any pair I looked at (pine 10 m, spruce 4 m, beech 10 m). `before-after.jpg` shows them.

## R5: walking towards a tree

Brightness of the whole picture after against before, in percent:

| Metres | 3 | 5 | 7 | 10 | 14 | 20 | 28 | 40 | 56 | 80 | 113 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| European beech | 0.01 | 0.05 | 0.14 | 0.29 | 0.41 | 0.30 | 0.16 | 0.09 | 0.04 | 0.02 | 0.01 |
| Norway spruce | 0.43 | 0.75 | 0.77 | 0.62 | 0.42 | 0.25 | 0.10 | 0.04 | 0.02 | 0.01 | 0.00 |

It rises and falls evenly, without a step. Far off the tree fills less of the picture, so the share falls.

## R6: time per picture

Card alone, 1920 x 1080, medians of three rounds taken in turn, in ms.

| View | Before | After |
|---|--:|--:|
| Studio, European beech at 14 m | 8.73 | 8.68 |
| Studio, Norway spruce at 7 m | 14.99 | 15.01 |
| Studio, Scots pine at 10 m | 10.17 | 10.23 |
| Forest, establishing all hero | 6.08 | 5.99 |
| Forest, establishing tiered | 3.73 | 3.69 |
| Forest, establishing tiered wind | 4.94 | 4.92 |
| Forest, wide all hero | 3.35 | 3.31 |
| Forest, wide tiered | 1.15 | 1.15 |
| Forest, wide all mid | 1.77 | 1.76 |
| Forest, wide all far | 1.13 | 1.13 |
| Forest, close hero oak | 3.48 | 3.48 |
| Forest, close hero birch | 9.97 | 9.68 |
| Forest, close hero spruce | 25.54 | 25.48 |

## R7

`leaf_occlusion` is the only place; both leaf shaders call it. Petals, stalks and fruit take the whole darkening, as before: their coordinates do not tell their size (found in review).
