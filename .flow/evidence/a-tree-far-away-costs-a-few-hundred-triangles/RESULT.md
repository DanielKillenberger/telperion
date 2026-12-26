# A tree far away costs a few hundred triangles: result

26 Dec 2026, RTX 3080, on the trees of master 71bc095c3 (#392), which grows every species but the date palm a little differently. What was measured on 0.6.1's trees (f20519a17) says so.

## What was built

The ladder of steps goes on from an eighth of the tree to four tenths. The added steps draw plainer pieces and choose with more care: which leaf lends a piece its face, how much the sky sees, which run a stick of twigs follows (docs/pipeline.md, "Steps"). `steps.jpg` shows eight trees at every added step: three times tree sharp, tree in the same pixels, step.

## Coarsest step (R1)

| Tree | Groups | Triangles, leaves + wood | Pixels tall |
|---|---|---|---|
| Spruce 12 / 30 / 60 | 1.60 / 4.53 / 9.05 m | 78+12 / 118+18 / 64+18 | 16 / 19 / 21 |
| Birch 40 | 4.53 m | 136+42 | 20 |
| Oak 40 | 3.20 m | 130+30 | 17 |
| Pine 40 | 3.20 m | 68+18 | 16 |
| Maple 40, not fitted on | 1.60 m | 130+60 | 19 |
| Willow 40, not fitted on | 3.20 m | 194+66 | 16 |
| Bare birch / bare oak 40 | 4.53 / 3.20 m | 264 / 234 | 19 / 16 |

## Pictures (R2)

`far-sheet.mjs`, eight sides, groups six pixels wide, % of the tree. Height held to 2 pixels and outline to 2.2 (willow, 2.5 % allowed) everywhere with leaves.

| Tree, step | Cover | Least side | Above | Light with sun | Against | From above |
|---|---|---|---|---|---|---|
| spruce 12, 1.60 m | 99 | 92 | 92 | 109 | 81 | 89 |
| 1.13 | 99 | 94 | 97 | 106 | 86 | 88 |
| 0.80 | 100 | 98 | 100 | 104 | 86 | 93 |
| 0.57 | 98 | 93 | 101 | 98 | 85 | 89 |
| spruce 30, 4.53 m | 100 | 94 | 97 | 114 | 91 | 98 |
| 3.20 | 101 | 98 | 99 | 114 | 83 | 89 |
| 2.26 | 100 | 97 | 101 | 107 | 87 | 91 |
| spruce 60, 9.05 m | 99 | 93 | 84 | 118 | 82 | 80 |
| 6.40 | 100 | 95 | 93 | 111 | 92 | 89 |
| 4.53 | 101 | 97 | 100 | 114 | 91 | 87 |
| birch 40, 4.53 m | 98 | 90 | 95 | 102 | 109 | 99 |
| 3.20 | 101 | 93 | 97 | 101 | 102 | 112 |
| 2.26 | 100 | 97 | 102 | 100 | 107 | 108 |
| oak 40, 3.20 m | 103 | 98 | 108 | 106 | 104 | 100 |
| 2.26 | 104 | 102 | 105 | 109 | 104 | 101 |
| 1.60 | 104 | 102 | 106 | 110 | 102 | 103 |
| 1.13 | 104 | 103 | 105 | 109 | 105 | 104 |
| pine 40, 3.20 m | 102 | 99 | 102 | 109 | 86 | 90 |
| 2.26 | 101 | 96 | 96 | 98 | 83 | 85 |
| 1.60 | 99 | 91 | 99 | 97 | 83 | 89 |
| 1.13 | 100 | 95 | 100 | 94 | 83 | 88 |
| maple 40, 1.60 m | 83 | 80 | 73 | 99 | 72 | 84 |
| 1.13 | 89 | 86 | 78 | 101 | 89 | 88 |
| 0.80 | 89 | 85 | 84 | 100 | 92 | 92 |
| willow 40, 3.20 m | 100 | 97 | 97 | 116 | 123 | 117 |
| 2.26 | 101 | 97 | 96 | 108 | 121 | 109 |
| 1.60 | 99 | 94 | 96 | 108 | 121 | 108 |
| 1.13 | 99 | 98 | 99 | 101 | 112 | 102 |
| bare birch 40, 4.53 m | 104 | 98 | 70 | 72 | 66 | 94 |
| 3.20 | 100 | 94 | 73 | 81 | 72 | 102 |
| 2.26 | 99 | 94 | 89 | 78 | 79 | 99 |
| bare oak 40, 3.20 m | 102 | 91 | 82 | 126 | 88 | 107 |
| 2.26 | 102 | 95 | 86 | 124 | 84 | 110 |
| 1.60 | 100 | 97 | 91 | 118 | 92 | 110 |
| 1.13 | 100 | 96 | 98 | 120 | 101 | 113 |

Every tree above is the shipped seed's. A hundred triangles are right on average and not for each tree, so `three-steps` was read over ten seeds as well: the mean of the ten, lowest to highest over the added steps, and the single trees in brackets.

| Tree | Cover | Least side | Above | Light with sun | Against | From above |
|---|---|---|---|---|---|---|
| norway-spruce at 9 | 99-100 (98-101) | 94-97 (90-98) | 97-99 (91-107) | 100-103 (97-112) | 89-91 (76-97) | 89-93 (84-97) |
| yoshino-cherry at 8 | 98-99 (97-101) | 91-96 (80-98) | 97-100 (88-104) | 96-99 (91-106) | 98-100 (92-105) | 101-114 (93-123) |
| silver-birch at 8 | 102-103 (98-107) | 88-97 (82-103) | 87-103 (67-109) | 103-106 (96-110) | 97-107 (88-112) | 101-105 (94-113) |
| oregon-white-oak at 12, bare | 96-98 (93-101) | 85-90 (76-94) | 68-85 (52-91) | - | - | - |
| norway-spruce at 25 | 99-100 (98-101) | 94-97 (89-98) | 99-100 (96-103) | 108-111 (102-119) | 88-90 (84-96) | 88-90 (83-99) |
| scots-pine at 40 | 99-100 (98-102) | 93-97 (89-99) | 99-101 (92-109) | 98-111 (94-123) | 88-89 (84-93) | 91-94 (84-102) |
| oregon-white-oak at 40 | 104-104 (103-106) | 99-101 (95-102) | 106-107 (102-111) | 108-112 (98-119) | 101-105 (88-126) | 104-106 (94-113) |
| silver-birch at 40 | 100-100 (97-103) | 92-94 (86-97) | 94-99 (80-108) | 101-106 (94-119) | 101-108 (96-124) | 103-105 (93-117) |
| yoshino-cherry at 40 | 99-100 (98-101) | 95-97 (91-99) | 100-101 (97-105) | 99-101 (92-110) | 98-99 (94-105) | 105-114 (98-122) |
| norway-spruce at 12 | 99-100 (97-101) | 94-96 (88-99) | 97-100 (92-103) | 101-109 (96-115) | 81-85 (78-90) | 88-90 (82-94) |
| norway-spruce at 30 | 100-100 (98-101) | 91-97 (88-99) | 99-100 (97-103) | 112-112 (103-125) | 88-89 (82-96) | 91-97 (87-108) |
| japanese-maple at 40 | 86-90 (83-92) | 82-88 (79-90) | 76-84 (70-85) | 99-99 (91-112) | 79-90 (68-95) | 87-90 (83-95) |
| weeping-willow at 40 | 100-100 (99-102) | 96-99 (94-100) | 97-100 (88-103) | 102-109 (98-117) | 112-117 (104-130) | 100-109 (91-119) |
| silver-birch at 40, bare | 100-101 (97-104) | 91-94 (86-100) | 71-86 (62-98) | - | - | - |
| oregon-white-oak at 40, bare | 98-99 (96-102) | 91-96 (88-99) | 80-92 (67-97) | - | - | - |
| norway-spruce at 60 | 100-100 (98-101) | 91-97 (87-99) | 95-99 (84-101) | 116-119 (110-126) | 84-90 (79-98) | 88-91 (80-96) |

The bounds of the test follow one rule (host, 26 Dec 2026). On the card a far step is held by the mean of ten fixed seeds. In software it is the mean of three, held to the worst mean of any three of the ten and about a point. No single tree may be off by more than three times the bound. Moved by it, all of them bounds of steps that never shipped:

| Tree | What | Before | After | Mean of ten | Worst three |
|---|---|---|---|---|---|
| spruce 25 | with the sun | 1.10 | 1.12 | 1.113 | |
| spruce 40 | with the sun | 1.16 | 1.18 | 1.169 | |
| spruce 40, WebGPU | against the sun | 0.85 | 0.84 | 0.846 (four trees have the step) | |
| oak 40 | with the sun | 1.12 | 1.13 | 1.121 | |
| birch 40 | cover from above | 0.95 | 0.93 | 0.936 | |
| cherry 8 | cover from above | 0.95 | 0.91 | 0.974 | 0.922 |
| cherry 8 | light from above | 1.11 | 1.21 | 1.141 | 1.201 |
| bare oak 12 | worst side | 0.90 | 0.79 | 0.850 | 0.795 |
| spruce 9 | against the sun | 0.74 | 0.82 | 0.886 | 0.834 |
| birch 40 | light from above | 1.17 | 1.11 | 1.049 | 1.105 |
| cherry 40 | light from above | 1.23 | 1.21 | 1.137 | 1.204 |

The steps there were keep their bars. The shipped seed of the oak now misses one by a point: 1.107 with the sun at 0.80 m, and 1.112 and 1.104 at 0.80 and 0.57 m with WebGPU, bar 1.10. The ten trees' means are 1.093, 1.096 and 1.094, so on the card the steps down to 0.4 m are held by the mean of ten as well.

Coarsest step of before, on 0.6.1's trees, for comparison (with / against / above, then cover from above): spruce 12 102/90/97, 107; spruce 30 105/90/96, 111; spruce 60 114/92/92, 108; birch 102/105/102, 98; oak 111/100/96, 94; pine 94/87/91, 109.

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

`npm run bench:game` alone on the card, 3,788 spruces of six models, 1920x1080, npm's 0.6.0 against this build with #392's trees. Median and 95th percentile, ms:

| From | Pass | 0.6.0 | ms | After | ms |
|---|---|---|---|---|---|
| 60 m | colour | 1.070 M | 0.514 (0.574), not settled | 1.048 M | 0.513 (0.517) |
| 60 m | shadow | 5.508 M | 0.965 (1.100), not settled | 5.330 M | 0.947 (0.949) |
| 150 m | colour | 1.539 M | 0.900 (0.915) | 1.388 M | 0.852 (0.878) |
| 150 m | shadow | 7.073 M | 1.073 (1.074) | 5.657 M | 0.931 (0.968) |
| 1,070 m | colour | 8.298 M | 3.120 (3.165) | 0.656 M | 0.509 (0.524) |
| 1,070 m | shadow | 8.298 M | 0.997 (0.998) | 0.656 M | 0.162 (0.163) |

Meshes 40.3 to 40.0 MB, page 52.1 to 55.5 MB. Against master `f20519a17`, whose spruces are 0.6.1's, an earlier run gave 8.385 M and 3.19 ms before in the far view.

`ThreeForest`, on 0.6.1's trees, the example forest at 2560x1440 and `"high"`, 12 alternating rounds (`forest-times.mjs`), after against before: looking down 98.6 % ± 2.0, across 90.5 % ± 1.2, from the ground 101.1 % ± 3.1, walking 100.2 % ± 2.3. The two above 100 % are inside their own scatter. With `shadowLayer` shadows draw the same steps as before.

Without `shadowLayer` a tree casts the mesh it is drawn with. Its shadow just past the change to the first far step, the sun 15 degrees high, area against that of today's coarsest step (`low-sun.mjs`): spruce 12 94.6 %, 30 98.9 %, 60 101.3 %, birch 101.3 %, oak 104.9 %, pine 96.0 %.

Building a tree with steps in WebAssembly, on 0.6.1's trees, medians of 11 alternating: spruce 12 +1.3 %, 30 -0.1 %, 60 -6.3 %, birch -17.3 %, oak +2.5 %, pine +0.2 %. This is the whole build: part of the gain is in the steps that were there before.

Today's steps are byte-identical, on 0.6.1's trees before #392: all 142 hashes of ten trees, with and without leaves, are among the new 208.

## Not measured

- Trees with flowers or fruit in the pictures. The core's test covers a golden tree in flower.
