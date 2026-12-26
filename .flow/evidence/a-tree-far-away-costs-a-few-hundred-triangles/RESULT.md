# A tree far away costs a few hundred triangles: result

26 Dec 2026, RTX 3080, on the trees of 0.6.1 (master f20519a17).

## What was built

The ladder of steps goes on from an eighth of the tree to four tenths. The added steps draw plainer pieces and choose with more care: which leaf lends a piece its face, how much the sky sees, which run a stick of twigs follows (docs/pipeline.md, "Steps"). `steps.jpg` shows eight trees at every added step: three times tree sharp, tree in the same pixels, step.

## Coarsest step (R1)

| Tree | Groups | Triangles, leaves + wood | Pixels tall |
|---|---|---|---|
| Spruce 12 / 30 / 60 | 1.60 / 4.53 / 9.05 m | 78+12 / 120+18 / 62+18 | 16 / 19 / 21 |
| Birch 40 | 4.53 m | 142+42 | 20 |
| Oak 40 | 3.20 m | 142+30 | 17 |
| Pine 40 | 3.20 m | 62+18 | 16 |
| Maple 40, not fitted on | 1.60 m | 156+60 | 19 |
| Willow 40, not fitted on | 3.20 m | 202+66 | 16 |
| Bare birch / bare oak 40 | 4.53 / 3.20 m | 264 / 252 | 19 / 16 |

## Pictures (R2)

`far-sheet.mjs`, eight sides, groups six pixels wide, % of the tree. Height held to 2 pixels and outline to 2.2 (willow, 2.5 % allowed) everywhere with leaves.

| Tree, step | Cover | Least side | Above | Light with sun | Against | From above |
|---|---|---|---|---|---|---|
| spruce 12, 1.60 m | 100 | 93 | 94 | 103 | 78 | 90 |
| 1.13 | 99 | 98 | 97 | 101 | 82 | 87 |
| 0.80 | 99 | 95 | 101 | 106 | 84 | 91 |
| 0.57 | 99 | 95 | 100 | 99 | 85 | 88 |
| spruce 30, 4.53 | 99 | 95 | 98 | 110 | 88 | 91 |
| 3.20 | 100 | 96 | 100 | 115 | 85 | 90 |
| 2.26 | 100 | 97 | 99 | 106 | 84 | 88 |
| spruce 60, 9.05 | 101 | 95 | 85 | 122 | 86 | 95 |
| 6.40 | 99 | 93 | 94 | 107 | 93 | 94 |
| 4.53 | 99 | 96 | 97 | 115 | 93 | 87 |
| birch 40, 4.53 | 99 | 87 | 96 | 104 | 108 | 117 |
| 3.20 | 101 | 91 | 98 | 105 | 107 | 112 |
| 2.26 | 100 | 92 | 101 | 101 | 108 | 107 |
| oak 40, 3.20 | 103 | 97 | 102 | 109 | 99 | 103 |
| 2.26 | 104 | 102 | 106 | 109 | 106 | 105 |
| 1.60 | 103 | 102 | 104 | 110 | 104 | 105 |
| pine 40, 3.20 | 100 | 98 | 96 | 110 | 82 | 93 |
| 2.26 | 100 | 87 | 97 | 104 | 82 | 90 |
| 1.60 | 99 | 96 | 102 | 101 | 84 | 92 |
| 1.13 | 99 | 97 | 95 | 98 | 85 | 88 |
| maple 40, 1.60 | 86 | 82 | 78 | 92 | 72 | 87 |
| 1.13 | 90 | 84 | 82 | 100 | 86 | 89 |
| 0.80 | 91 | 88 | 82 | 98 | 89 | 89 |
| willow 40, 3.20 | 100 | 98 | 99 | 120 | 132 | 127 |
| 2.26 | 99 | 97 | 99 | 110 | 121 | 115 |
| 1.60 | 100 | 97 | 99 | 107 | 122 | 110 |
| 1.13 | 100 | 98 | 98 | 105 | 112 | 101 |
| bare birch, 4.53 | 102 | 92 | 67 | 73 | 70 | 92 |
| 3.20 | 100 | 95 | 77 | 80 | 72 | 104 |
| 2.26 | 98 | 93 | 90 | 77 | 75 | 102 |
| bare oak, 3.20 | 102 | 92 | 81 | 123 | 85 | 104 |
| 2.26 | 99 | 96 | 85 | 120 | 86 | 105 |
| 1.60 | 99 | 96 | 91 | 116 | 97 | 111 |

`three-steps` holds the same from other angles, on young trees in software and on grown ones with both renderers; the bounds it names tree by tree are the README's. A Yoshino cherry of 40 years is 6 to 22 % brighter from above, a spruce of 9 years up to 25 % darker against the sun, and a birch of 8 years covers 69 % from above in its coarsest step of 56 triangles.

Coarsest step of before, for comparison (with / against / above, then cover from above): spruce 12 102/90/97, 107; spruce 30 105/90/96, 111; spruce 60 114/92/92, 108; birch 102/105/102, 98; oak 111/100/96, 94; pine 94/87/91, 109.

**A correction.** The builder first told the host that the Japanese maple keeps its cover, on the core's own figures. The core counts a leaf as its plain mesh. Drawn with its outline cut out, the maple covers less in every step, today's too: 91 to 95 % at 0.57 to 0.28 m. It has its own spec, `a-lobed-leaf-s-steps-cover-what-the-tree-covers`.

Tried and dropped:

- A bare birch's sticks with the bark of all wood in their box by area, instead of the bark at its mean radius. The white trunk came back, but the bare birch went from 73 to 122 % and the birch in leaf from 104 to 121 % with the sun.
- The longest run of a box as its stick: a pine's trunk went round by a limb, and a bare birch lost its own. The run with the most wood is taken now.

## Light, for the spec that repairs it

`a-step-s-needles-are-as-bright-as-the-tree-s-from-both` builds from this. On an earlier build of the same steps, % of the tree's light with sun / against / from above. "Kept" is today's rule for `lit`; "solved" finds `lit` from the tree by rays from two suns, 26 and 46 degrees high; "half" is between.

| Tree, step | Kept | Solved | Half |
|---|---|---|---|
| spruce 12, 1.60 | 104/81/92 | 116/98/99 | 110/90/96 |
| spruce 12, 1.13 | 105/85/87 | 117/100/97 | 111/92/92 |
| spruce 30, 4.53 | 106/85/92 | 116/96/102 | 111/91/97 |
| spruce 30, 3.20 | 113/84/88 | 124/92/97 | 118/88/92 |
| spruce 60, 9.05 | 114/83/87 | 138/85/94 | 126/84/91 |
| spruce 60, 6.40 | 122/91/93 | 132/99/105 | 127/95/99 |
| birch 40, 4.53 | 101/104/103 | 98/100/107 | 99/102/105 |
| oak 40, 3.20 | 109/103/113 | 109/100/108 | 109/102/110 |
| pine 40, 3.20 | 106/82/99 | 111/88/97 | 109/85/98 |

- The material uses `lit` as `mix(1, lit, 0.5 * distance(eye, sun))`: all of it against the sun, about a third with a sun 39 degrees high behind the eye. One number cannot repair both sides.
- Leaves alone, coarsest step, against the sun, shadows on / off (`light-split.mjs`). Tree: spruce 12 0.0208 / 0.0293, spruce 30 0.0174 / 0.0270, pine 0.0295 / 0.0362. Step: 0.0168 / 0.0182, 0.0146 / 0.0157, 0.0238 / 0.0242. The share of wood seen agrees within 0.5 points.
- Shadow map off and every piece fully lit, spruce 12, with the sun behind (`light-cause.mjs`): 1.09 at 1.60 m, 1.14, 1.13, 1.09, 1.13 at 0.40, 1.15, 1.22 at 0.20 m. Against it 0.96 to 1.12. The needle blades of every step catch too much light from the front, and a `lit` that is too dark hides it. Why they do was not measured.
- More triangles do not help the spruce of 60 years: with 114 leaves it stays near 80 % against the sun.

## Flight (R3)

`flight.mjs`: 3,000 spruces, 1,100 to 100 m, both suns. Between added steps a tree changes in brightness by -2 to +9 %, today's own steps by -6 to +9 %. The last added step to today's coarsest, sun behind / against: age 5 +2/+5, 12 +13/+24, 20 +4/+10, 30 +12/+20, 45 +12/+13, 60 +10/+9 %; the crown also grows by 2 to 7 % there. Whole picture 99.8 to 100 % of before. Largest change from one frame to the next 1.4 and 1.5 %, as before. Sparkle, old to new: 2.29 to 2.14 behind and 2.83 to 2.51 against at 1,100 m, equal at 150 m. The host accepted an earlier build whose largest was +18 %; the change at 12 years was looked at again and is a shade lighter with no change of shape.

## Cost (R4, R5, R7)

`npm run bench:game` alone on the card, 3,788 spruces of six models, 1920x1080, npm's 0.6.0 against the build of the first review round's fixes. Median and 95th percentile, ms:

| From | Pass | 0.6.0 | ms | After | ms |
|---|---|---|---|---|---|
| 60 m | colour | 1.070 M | 0.519 (0.733), not settled | 1.069 M | 0.514 (0.528) |
| 60 m | shadow | 5.508 M | 0.958 (1.070), not settled | 5.461 M | 0.963 (0.966) |
| 150 m | colour | 1.539 M | 0.897 (1.139) | 1.428 M | 0.858 (0.947) |
| 150 m | shadow | 7.073 M | 1.066 (1.068) | 5.791 M | 0.948 (1.061) |
| 1,070 m | colour | 8.298 M | 3.115 (3.367) | 0.729 M | 0.549 (0.565) |
| 1,070 m | shadow | 8.298 M | 0.992 (1.015) | 0.729 M | 0.177 (0.178) |

Meshes 43.5 to 44.3 MB, page 52.2 to 56.5 MB. Against master `f20519a17`, whose spruces are 0.6.1's, an earlier run gave 8.385 M and 3.19 ms before in the far view.

`ThreeForest`, the example forest at 2560x1440 and `"high"`, 12 alternating rounds (`forest-times.mjs`), after against before: looking down 98.6 % ± 2.0, across 90.5 % ± 1.2, from the ground 101.1 % ± 3.1, walking 100.2 % ± 2.3. The two above 100 % are inside their own scatter. With `shadowLayer` shadows draw the same steps as before.

Without `shadowLayer` a tree casts the mesh it is drawn with. Its shadow just past the change to the first far step, the sun 15 degrees high, area against that of today's coarsest step (`low-sun.mjs`): spruce 12 95.1 %, 30 99.2 %, 60 104.2 %, birch 98.2 %, oak 101.2 %, pine 96.1 %.

Building a tree with steps in WebAssembly, medians of 11 alternating: spruce 12 +1.3 %, 30 -0.1 %, 60 -6.3 %, birch -17.3 %, oak +2.5 %, pine +0.2 %. This is the whole build: part of the gain is in the steps that were there before.

Today's steps are byte-identical: all 142 hashes of ten trees, with and without leaves, are among the new 208.

## Not measured

- Trees with flowers or fruit in the pictures. The core's test covers a golden tree in flower.
