# Result, 29 Dec 2026

Against master `c0f3929ff` or, where marked, the branch's first base `a0f0dd668`.

## Trees (against `a0f0dd668`, two seeds of each shipped tree)

| Tree | Wood points | Metres of twig | Leaves |
|---|---|---|---|
| Silver birch | +0.4, +0.1 % | -3 % | +1 % |
| European beech | -4.7, -3.6 % | -6, -5 % | 0 |
| Oregon white oak | -2.1, -0.9 % | -3, -2 % | 0 |
| Japanese maple | -0.4, +0.2 % | -2 % | +5, +7 % |
| Weeping willow | +1.4, +1.0 % | +3 % | +8, +7 % |
| Scots pine | +2.2, +2.6 % | +3 % | +2, +3 % |
| Norway spruce | -0.9, -1.1 % | -1 % | +1 % |

Leaf area is the same on each. Of ten starts, three seeds each, no height moves by more than 1.8 %, no wood by more than 3.2 % and no leaf area by more than 0.5 %, but for one witch hazel, 1.5 %. Read before the plain leaves of #533 were joined, which change the beech's.

## Young trees (12 seeds each, height and width against before)

| Tree | Height | Width |
|---|---|---|
| Norway spruce, 6 years | -1.4 % | +5.8 % |
| Silver birch, 4 years | +0.5 % | +3.5 % |
| Silver birch, 8 years | +2.3 % | +0.3 % |
| European beech, 6 years | -1.5 % | +1.2 % |
| Scots pine, 6 years | +0.6 % | -0.5 % |

Peak memory: -3 to +4 %; the birch by -2 to +0.2 % over four seeds. The Wasm module has 1,936,997 bytes.

## Time to grow and mesh (against master `6322978c9`, seed 1)

Timed before the rule for young trees and the cures of the four tests. Whole builds in turns of a second or two, before and after, on a machine in use by others, 4 threads; the fastest build, the tenth and the 25th of a hundred. An earlier table read the oak at +12 %: eight builds, to a hundredth of a second.

| Tree | Builds each | Fastest, ms | Change | At the tenth | At the 25th |
|---|---|---|---|---|---|
| Silver birch | 74 | 142.8, 143.9 | +0.7 % | +3.6 % | +1.8 % |
| European beech | 67 | 167.1, 163.4 | -2.2 % | -1.3 % | -0.6 % |
| Oregon white oak | 143 | 75.1, 76.2 | +1.5 % | +0.1 % | -2.2 % |
| Japanese maple | 28 | 349.7, 351.4 | +0.5 % | +0.3 % | +1.2 % |
| Weeping willow | 42 | 195.9, 200.0 | +2.1 % | +1.3 % | -5.9 % |
| Scots pine | 21 | 920.6, 941.6 | +2.3 % | +2.3 % | +0.4 % |
| Norway spruce | 12 | 770.6, 700.4 | -9.1 % | -9.2 % | -8.8 % |

Taken again at `7097420d2` against master `f92a45908`, seed 1, the same way (29 Dec 2026), at the tenth: birch -1.3 %, beech -4.8 %, oak +0.8 %, maple -2.3 %, pine +0.5 %, spruce +1.6 %, willow +5.3 %. The willow then over six seeds: +3.5 % in the mean, from +0.7 % to +8.3 %, and +3.3 % for its fastest builds. It bears 7 to 8 % more leaves.

## A slim crown from afar

A far tree's leaves are gathered into groups, each drawn wide enough to hide what its leaves did. One width served the whole crown, solved on views of 192 samples across the tree: 11 cm each for an Italian cypress whose crown is 28 cm wide, and its upright edges fell alike in every row. Breadth of the drawn crown over the true one, at five heights from 0.15 to 0.75 of the test's own cypress (30 Dec 2026):

| Groups up to | One width (at the middle) | A width for each height, on leaning views |
|---|---|---|
| 3 cm | 1.05 | 0.97 to 0.98 |
| 6 cm | 0.93 | 0.96 to 1.02 |
| 12 cm | 0.79 | 0.94 to 1.03 |
| 25 cm | 0.71 | 0.95 to 1.08 |

At the widest groups all of 12 cypresses were short at their middle, by 11 to 29 %. The fault was on master too: there the far tree's green was 0.71 of the truth at 80 m, and the near tree's, which the test also allows for, 0.89. With twigs of different strength the near tree came to 0.95 and the test failed. The far tree now has 0.92.

Making the groups takes 226 ms for a birch of 128,460 leaves (211 before), 83 ms for an oak (70), 107 ms for a beech (94) and 554 ms for a spruce (613), once a tree.

## A birch one walks up to

A near tree has two values that the renderer moves together, how full its crown is and how far its detail is in. `a_birch_one_walks_up_to_takes_no_step` moved the second alone, from a crown already full, and read 0.244 of the picture on master and 0.258 here at the first moment, over 12 birches 0.265 and 0.276 in the mean. No walk shows that state. Moved together, the arrival is 0.005 to 0.008. What was real is that a crown that fills up evenly changes its groups' width, the fourth root of its share, nearly all at the start. It now fills up by the fourth power of the way (30 Dec 2026):

| Largest change in a twentieth of the way | Even share | Even width |
|---|---|---|
| The test's own birch, limit 0.16 | 0.217 | 0.148 |
| 12 birches | 0.197 to 0.266 | 0.125 to 0.165 |
| The same, over 0.16 | 12 of 12 | 3 of 12 (0.163, 0.165, 0.165) |
| Oregon white oak, Norway spruce, Sargent cherry in bloom | 0.081, 0.039, 0.061 | the same |

On the way out each reads what it does on the way in. Cover on the 12 birches is 0.97 to 1.025 of the far tree's.

Time of the card for a stand of eight near trees, 1280 x 720 on an RTX 3080, median of six medians of 15 frames in turns: a tenth in 2.01 and 1.92 ms, a quarter 2.60 and 2.19, half 3.55 and 3.47, three quarters 4.15 and 4.13, all the way 5.62 and 5.57.

Two places set the two values apart. Change of the picture at a quarter, half, three quarters and 0.95 of the way, the birch:

| | Even share | Even width |
|---|---|---|
| A tree leaves the near tier while its detail is still in | 0.18, 0.02, 0.07, 0.20 | 0.04, 0.02, 0.07, 0.20 |
| A tree is grown again on its way in, and its detail is in at once | 0.25, 0.23, 0.23, 0.12 | 0.26, 0.20, 0.23, 0.12 |

Both steps were there before. A birch of 6 years, the kind that is grown again in play, is grown again at 0.42, 0.39, 0.23 and 0.06, the same with either law; on its way in it changes by at most 0.13 with both.

## Scots pine, whole tree in view (seed 1, against `6322978c9`)

The largest change of the seven: 4379 forks before, 5116 now (+17 %; seed 2 from 3391 to 4217, +24 %), as longer shoots have more joints; the 17832 shoots off its limbs are the same in number.

| | Before | Now |
|---|---|---|
| Wood points | 110,801 | 113,207 (+2.2 %) |
| Leaves | 54,840 | 56,003 (+2.1 %) |
| Triangles drawn, 1024 x 1024 | 177.2 M | 181.0 M (+2.1 %) |
| Frame on an RTX 3080, 1920 x 1080, median of 120, three runs | 8.85, 8.62, 8.62 ms | 8.69, 8.89, 8.75 ms |

## Spread of the shoots on one branch (seed 1)

Length at the tenth, middle, ninth tenth and longest, in cm; its standard deviation over its mean; the power of its length a shoot's width follows, for shoots on the limb itself.

| Tree | Before | Now |
|---|---|---|
| Silver birch | 24, 48, 105, 226; 0.58; -0.17 | 17, 41, 106, 337; 0.75; 0.25 |
| European beech | 9, 22, 54, 92; 0.62; -0.11 | 8, 20, 54, 119; 0.72; 0.26 |
| Oregon white oak | 7, 22, 66, 112; 0.73; -0.04 | 6, 21, 68, 128; 0.82; 0.35 |

The source has about 0.75 to 1.0 for a Japanese oak, read off its figures, and a power of 0.12 to 0.5.

## Line of sight (against master `6322978c9`, on a quiet machine)

| Tree | Making a sight object before | Now |
|---|---|---|
| Silver birch | 87 ms | 160 ms |
| Oregon white oak | 47 ms | 97 ms |
| Norway spruce | 135 ms | 236 ms |
| Date palm | 318 ms | 188 ms |

Mean error of the share in view behind 12 birches at half their height: 0.070 before, 0.064 now.

## Far birch, 16 trees, outline against the near one, bar 2.5 pixels

Over the bar 5 trees before (worst 3.5), 3 now (worst 3.2). The one tree the suite asks reads 2.3.

## Tests that ask in a new form (master, then here)

| Test | Master | Here |
|---|---|---|
| Control beech's bow, 12 trees at 0.037 or more (owner's yes) | 12, mean 0.0397 | 12, mean 0.0387 |
| A cut spruce's stubs, 8 trees | 8 | 8 |
| A willow's first step, 24 trees under 1 % | 21, worst 1.4 % | 20, worst 1.1 % |
| A birch cut again, 24 trees | 22, worst off by 4 leaves | 22, by 5 |
| The same, 96 trees, not in the suite | 79, 7 off by more than 8, worst 160 | 84, 4 off by more than 8 |
| A spruce's leaf at 1.05 leaf years, 24 trees within 5 % | 14, worst 25 % | 13, worst 17 % |
| A pine's steps in the sun, 24 trees, 15 must keep | 19, worst 11 % over | 16, worst 18 % over |
| The same, 96 trees, not in the suite | 68 | 69 |
| Glimpses through 24 birches and 24 cherries, worst, 4000 leaves read | 1.50 and 2.47 degrees | 1.55 and 1.51 |
| Sun over shade leaves, maple: by light alone, under 0.96 | 0.941 | 0.944 |
| The same in all, under 1 | 0.945 | 0.969 |
| Brushed twigs up to a metre out, under 5 % | 4.5 % | 3.9 % |
| The longest twigs, printed only (192 oaks) | 4.1 % | 5.3 % |
| Nothing of the other half left to hit, a birch cut in two: asked of the half's wood, no longer of its capsules | 12 of 12 trees | 12 of 12 |

The last asked whether the limb hit has a capsule, which no limb under 3 cm has: 7 of 12 trees failed it on master too, 8 here. Asked of a solver that still holds the whole tree the new form fails on 12 of 12.

Unchanged test, but near its bar: an oak's cut faces grown over, at most 2 %, 24 trees: 0.55 % in the mean and 1.6 % at worst, now 0.76 % and 1.9 %.

Known fault, not of this change: with the sun behind the viewer a pine's steps are too bright. Over 96 pines by 8.1 % in the mean before and 8.1 % now (a pine's own difference is -0.02 points, give or take 0.33), against a bar at 10 %; 28 missed the bar before and 27 miss it now. The first 24, which the suite asks, happened to have 19 that kept it and have 16. An earlier line here called that 0.6 points brighter; it was chance.

Unchanged test, bar 0.65: the share of a spruce's long shoots that are ruler straight, each of one internode, rose from 0.54 to 0.59 on the shipped tree and from 0.22 to 0.41 on the control. The next spec takes it up.
