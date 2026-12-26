# Result

One detail factor of the renderer, changeable while it runs. 1 is master's picture, 2 is the default. The fewer leaves a
crown has, the less coarser it is drawn: from 20,000 leaves down to 2,000 the factor goes evenly, by ratio, back to 1. A
tree's flowers and its fruit are counted by themselves. A near tree glides to factor 1 between the height at which it
becomes near and twice that. "Before" is master 21041c759 in every number here, 26 Dec 2026.

## The wood (R4)

1,000 trees of the prototype `be2248fb7`, RTX 3080, the card alone, median of 40 frames, ms, mean of two rounds that agree
within 0.8 ms. Beside it another builder's `test:three` ran on the processor (load 16 to 21), and at the end a core build.

| View | Before, still / turning | Now | Of it leaves and wood | Shadows | Tessellation |
|---|--:|--:|--:|--:|--:|
| High, 1440p | 26.0 / 36.3 | 18.3 / 28.6 | 15.7 | 6.8 | 5.5 |
| Ground, 1440p | 61.2 / 70.5 | 36.9 / 46.3 | 30.7 | 11.3 | 3.5 |
| High, 1080p | 16.9 / 26.2 | 13.3 / 22.4 | 10.8 | 6.7 | 4.3 |
| Ground, 1080p | 33.5 / 41.5 | 22.0 / 30.4 | 15.2 | 11.1 | 3.2 |

The parts are of the turning picture. At 1440p the bar of 16.7 ms is missed by 11.9 ms from above and 29.6 ms from the
ground. The largest pass is the one that draws leaves and wood.

## Triangles (R3)

Millions, 1440p, all passes:

| | Before | Now | `telperion/forest` | Now, no near trees |
|---|--:|--:|--:|--:|
| High | 41.0 | 33.3 | 14.4 | 32.3 |
| Ground | 108.3 | 62.5 | 28.2 | 36.1 |

`telperion/forest`'s counts are the prototype's, from before #388. What is left of the factor, 2.3 and 2.2:

- **From the ground, the near trees.** 16 trees are 23 of the 36 million lit triangles, because near trees keep their
  detail. Without them the factor is 1.3.
- **From above, the shadows and the depth pass.** The two shadow maps are 13.4 million and the depth pass 7.1, against 12.9
  lit. This setting touches neither.

What else would lower it: a coarser tree in the shadow maps (`a-tree-s-shadow-is-cast-by-a-coarser-tree`), no separate depth
pass, and a step between a conifer shoot's 64 and 480 triangles, so that near conifers need not take the 480.

`cost_tests.rs`, lit pass at factor 2: high 73,477 to 42,617 triangles, ground 4,876,937 to 1,267,847; the ceilings follow.
At factor 1 every pass draws master's exact vertices and triangles, and the 224 pictures of the `far_cover` tests (all trees,
25 to 800 m, near, far and gliding) are master's to the bit. `the_detail_factor_spares_crowns_of_few_leaves_and_near_trees`
holds it: at 1 the factor changes no number that reaches the card.

## Species, factor 2 against 1 (R1, R2)

The pictures the default was judged by: [today and factor 2](today-and-factor-2.jpg).

17 kinds at 10, 25, 50, 100 and 200 m, sun behind and ahead, as one of the near trees and as one among many. None
other loses more than R2's 3 % of cover or moves its light by more than 5 %; some gain up to 3.8 % of cover (oak at 25 m, rubber
at 100 m). These do (light is against the full tree, before to now):

| Tree | Where | Light | Cover |
|---|---|--:|--:|
| Spruce, near | 25 m, ahead | -30 % (1.27 to 0.90) | -1.6 % |
| Spruce, near | 25 m, behind | -8 % (1.13 to 1.04) | -1.6 % |
| Spruce, far | 25 m, ahead | -16 % (1.81 to 1.53) | -0.6 % |
| Spruce, far | 10 m, behind / ahead | +8 / +6 % (1.09 to 1.18, 1.28 to 1.36) | +0.3 % |
| Pine | 25 m, ahead | +12 % (1.17 to 1.30) | +3.4 % |
| Acacia | 50 m, ahead | +12 % (1.13 to 1.27) | -1.0 % |
| Oak | 100 m, ahead | -6.4 % (1.04 to 0.97) | -3.7 % |
| Oak | 100 m, behind | -3.5 % (1.01 to 0.97) | -3.7 % |
| Oak | 50 m, behind | -5.3 % (1.03 to 0.98) | +3.9 % |
| Beech, near | 25 m, ahead | -5.6 % (1.00 to 0.95) | +1.0 % |
| Ghost gum, far | 25 m, behind | -5.6 % (1.06 to 1.00) | +5.1 % |
| Myrtle | 25 and 50 m, behind | -5.3 % (1.12 to 1.06, 0.96 to 0.91) | +1.8 % |

A cherry with its last petals, which cover 7 % of what full blossom does, shows 0.24 of them at 100 m where it showed 0.37, and
their green falls to 0.84 of the full tree's. The test holds this stage at factor 2 to 0.8 in colour, the others to 0.9.

At 5 and 10 m near trees do not change: spruce, birch, oak, cherry, lime, palm and frangipani are the same to the pixel, but
for one rounding; the witch hazel, not yet large there, changes a little. The windmill palm is the same at every distance.
Seen in the pictures: at 25 m the shoots at the spruce's tips are plain strokes; at 50 m the leaves of oak and witch hazel are
visibly larger when enlarged.

## Card time of a single tree (R1)

ms at 1440p for the lit pass and the choice of leaves, the card alone, median of 25 frames, mean of both suns (they differ by
0.6 at the most at the factors, by 2.0 with every leaf): every leaf drawn whole / factor 1 / factor 2, as one among many. None takes less than 1.0.

| Tree | 10 m | 25 m | 50 m | 100 m | 200 m |
|---|--:|--:|--:|--:|--:|
| Acacia | 280.4 / 21.41 / 14.35 | 264.1 / 10.88 / 4.63 | 258.5 / 3.42 / 1.56 | 254.4 / 1.24 / 1.10 | 249.4 / 1.08 / 1.06 |
| Beech | 16.3 / 7.40 / 7.23 | 10.4 / 3.92 / 3.22 | 7.3 / 2.28 / 1.51 | 4.9 / 1.30 / 1.14 | 3.8 / 1.07 / 1.06 |
| Birch | 9.6 / 3.51 / 2.98 | 5.4 / 1.93 / 1.66 | 4.2 / 1.34 / 1.20 | 3.7 / 1.10 / 1.06 | 3.6 / 1.06 / 1.04 |
| Frangipani | 4.2 / 1.77 / 1.72 | 3.5 / 1.31 / 1.29 | 3.3 / 1.19 / 1.18 | 3.2 / 1.14 / 1.14 | 3.2 / 1.14 / 1.14 |
| Ghost gum | 16.7 / 4.54 / 3.84 | 15.0 / 2.97 / 1.94 | 11.9 / 1.66 / 1.27 | 9.7 / 1.14 / 1.12 | 9.0 / 1.17 / 1.16 |
| Hawthorn | 97.2 / 4.85 / 3.01 | 75.2 / 1.86 / 1.44 | 74.0 / 1.27 / 1.22 | 93.3 / 1.19 / 1.17 | 93.1 / 1.18 / 1.17 |
| Lime | 153.0 / 21.28 / 21.60 | 132.5 / 20.17 / 9.26 | 87.9 / 6.71 / 2.66 | 74.0 / 1.79 / 1.45 | 68.6 / 1.27 / 1.26 |
| Myrtle | 28.5 / 5.64 / 3.65 | 19.7 / 2.29 / 1.68 | 17.4 / 1.41 / 1.17 | 16.2 / 1.12 / 1.10 | 15.1 / 1.09 / 1.08 |
| Oak | 3.9 / 2.10 / 2.13 | 2.5 / 1.49 / 1.37 | 1.9 / 1.22 / 1.12 | 1.5 / 1.07 / 1.05 | 1.4 / 1.05 / 1.04 |
| Pine | 14.2 / 3.24 / 3.60 | 9.1 / 1.96 / 1.69 | 7.6 / 1.63 / 1.37 | 7.0 / 1.12 / 1.04 | 6.5 / 1.05 / 1.03 |
| Rubber | 9.3 / 4.25 / 4.67 | 6.0 / 3.14 / 2.77 | 4.0 / 1.79 / 1.71 | 2.8 / 1.36 / 1.20 | 2.3 / 1.14 / 1.07 |
| Sargent cherry | 19.4 / 2.24 / 1.77 | 15.0 / 1.40 / 1.39 | 14.4 / 1.33 / 1.20 | 14.1 / 1.19 / 1.24 | 14.1 / 1.14 / 1.06 |
| Spruce | 37.6 / 8.64 / 7.14 | 32.4 / 6.43 / 2.81 | 22.0 / 1.82 / 1.33 | 18.0 / 1.16 / 1.09 | 17.4 / 1.06 / 1.04 |
| Teak | 10.9 / 4.16 / 4.06 | 7.9 / 2.16 / 2.24 | 5.1 / 1.73 / 1.64 | 3.6 / 1.29 / 1.25 | 3.1 / 1.13 / 1.08 |
| Windmill palm | 1.6 / 1.44 / 1.43 | 1.4 / 1.21 / 1.18 | 1.4 / 1.12 / 1.24 | 1.3 / 1.29 / 1.27 | 1.3 / 1.28 / 1.27 |
| Witch hazel | 4.3 / 1.91 / 1.89 | 2.8 / 1.37 / 1.32 | 2.6 / 1.19 / 1.15 | 2.6 / 1.10 / 1.06 | 2.5 / 1.09 / 1.06 |
| Yoshino cherry | 36.2 / 3.05 / 2.30 | 27.8 / 1.70 / 1.58 | 26.7 / 1.42 / 1.41 | 26.4 / 1.17 / 1.09 | 26.4 / 1.09 / 1.07 |

All 17 together, by factor:

| Factor | 10 m | 25 m | 50 m | 100 m | 200 m |
|---|--:|--:|--:|--:|--:|
| Every leaf | 743 | 631 | 550 | 537 | 521 |
| 1 | 101 | 66 | 33 | 21 | 19 |
| 1.5 | 92 | 48 | 26 | 20 | 19 |
| 2 | 87 | 41 | 24 | 20 | 19 |
| 3 | 72 | 32 | 22 | 19 | 19 |
| 4 | 62 | 30 | 21 | 19 | 19 |
| 1, near | 225 | 111 | 34 | 20 | 19 |
| 1.5, near | 223 | 99 | 26 | 19 | 18 |
| 2, near | 221 | 92 | 24 | 19 | 18 |
| 3, near | 218 | 83 | 22 | 19 | 18 |
| 4, near | 215 | 80 | 22 | 19 | 18 |

From 100 m on a tree alone costs much the same at any factor: what a forest gains there it gains by its number of trees. At 10 m some far trees take up to 0.4 ms longer at 2 than at 1 (pine, rubber); a tree that close is near.

## A cherry in blossom that becomes near

Default detail size (580 pixels), sun behind, linear red: 0.612 at 20.5 m and 0.357 at 20 m, at factor 1 and at 2. The
setting moves neither the distance nor the step.

## A slow walk

200 to 15 m in steps of 0.1 m, the largest change between two pictures against its neighbours, factor 1 / 2: spruce 1.18 /
1.22, Sargent cherry 1.14 / 1.14, oak 1.31 / 1.37 (as it becomes near, at 64.7 m). Before the merge: birch 1.20 / 1.30,
pine 1.26 / 1.27.
