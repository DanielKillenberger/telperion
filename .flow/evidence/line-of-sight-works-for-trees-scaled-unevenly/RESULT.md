# Line of sight for trees scaled unevenly: what was measured

26 Dec 2026, Node 26.13.1, the owner's desktop, trees of 0.6.1 (master at f20519a17). Reproduce with `npm run build`, then `node scripts/sight-truth.mjs --uneven [id ...]` (about 25 minutes for one species) and `npm run bench:sight -- <second dist>`.

## Even scale is untouched (R4)

930,000 comparisons, answers and bounds, of master's build at 0.6.1, master's source and this one: birch, spruce and oak, any rotation, scales of 0.3 to 2.3 as a number and as a vector with rounding errors, balls of 0 to 1 m, and forests of 3,788 trees with lines of 30, 100 and 200 m. 200,547 answers lay between 0 and 1. None differs by a bit.

## Against true rays (R2)

600 lines, 192 rays (one for a target of 0 m), the tree 1 wide and as high as the column says. Agreement on "at least half in view" / mean error / bias. The second row of each pair asks the unscaled tree along the same lines through it, for a round ball whose outline has the same area.

| Species | Target | 0.8 | 1.25 | 1 | 0.5 | 0.7 | 1.4 | 2 |
|---|---|---|---|---|---|---|---|---|
| silver-birch | 0 m | 91.3 % / 0.114 / -0.038 | 92.3 % / 0.100 / -0.022 | 91.7 % / 0.103 / -0.017 | 84.2 % / 0.198 / -0.019 | 92.0 % / 0.118 / -0.022 | 93.5 % / 0.093 / -0.013 | 92.7 % / 0.094 / -0.017 |
| | the same lines, unscaled | 91.3 % / 0.114 / -0.038 | 92.3 % / 0.100 / -0.022 | 91.7 % / 0.103 / -0.017 | 84.2 % / 0.198 / -0.019 | 92.0 % / 0.118 / -0.022 | 93.5 % / 0.093 / -0.013 | 92.7 % / 0.094 / -0.017 |
| silver-birch | 0.3 m | 95.8 % / 0.043 / -0.027 | 97.0 % / 0.036 / -0.020 | 95.7 % / 0.039 / -0.025 | 90.8 % / 0.088 / -0.042 | 95.3 % / 0.051 / -0.030 | 97.8 % / 0.038 / -0.023 | 97.7 % / 0.031 / -0.014 |
| | the same lines, unscaled | 96.5 % / 0.041 / -0.027 | 97.0 % / 0.035 / -0.021 | 96.2 % / 0.038 / -0.025 | 91.5 % / 0.089 / -0.044 | 95.7 % / 0.050 / -0.029 | 97.3 % / 0.038 / -0.023 | 97.0 % / 0.031 / -0.015 |
| silver-birch | 0.6 m | 95.3 % / 0.056 / -0.028 | 96.0 % / 0.043 / -0.019 | 95.5 % / 0.051 / -0.023 | 87.7 % / 0.114 / -0.040 | 94.0 % / 0.066 / -0.026 | 96.3 % / 0.047 / -0.022 | 96.7 % / 0.039 / -0.014 |
| | the same lines, unscaled | 93.3 % / 0.057 / -0.028 | 95.8 % / 0.044 / -0.021 | 95.8 % / 0.052 / -0.023 | 86.2 % / 0.111 / -0.046 | 92.0 % / 0.067 / -0.031 | 96.5 % / 0.047 / -0.023 | 96.5 % / 0.039 / -0.016 |
| silver-birch | 1 m | 92.8 % / 0.072 / -0.027 | 95.2 % / 0.054 / -0.022 | 94.3 % / 0.062 / -0.023 | 83.7 % / 0.144 / -0.037 | 90.8 % / 0.088 / -0.025 | 95.8 % / 0.056 / -0.024 | 95.3 % / 0.053 / -0.017 |
| | the same lines, unscaled | 93.3 % / 0.074 / -0.031 | 94.7 % / 0.054 / -0.021 | 94.3 % / 0.063 / -0.024 | 83.8 % / 0.139 / -0.050 | 89.8 % / 0.088 / -0.032 | 93.7 % / 0.055 / -0.022 | 93.0 % / 0.052 / -0.015 |
| oregon-white-oak | 0 m | 94.0 % / 0.072 / -0.002 | 95.2 % / 0.061 / -0.020 | 95.8 % / 0.064 / 0.001 | 93.2 % / 0.091 / -0.021 | 94.2 % / 0.067 / -0.009 | 95.7 % / 0.059 / -0.000 | 95.3 % / 0.063 / 0.001 |
| | the same lines, unscaled | 94.0 % / 0.072 / -0.002 | 95.2 % / 0.061 / -0.020 | 95.8 % / 0.064 / 0.001 | 93.2 % / 0.091 / -0.021 | 94.2 % / 0.067 / -0.009 | 95.7 % / 0.059 / -0.000 | 95.3 % / 0.063 / 0.001 |
| oregon-white-oak | 0.3 m | 95.5 % / 0.042 / -0.001 | 98.0 % / 0.033 / 0.004 | 97.2 % / 0.035 / -0.000 | 93.5 % / 0.069 / -0.007 | 96.5 % / 0.047 / -0.005 | 98.3 % / 0.032 / 0.004 | 97.0 % / 0.031 / 0.006 |
| | the same lines, unscaled | 95.7 % / 0.042 / -0.002 | 97.5 % / 0.031 / 0.004 | 97.2 % / 0.034 / -0.001 | 93.5 % / 0.065 / -0.009 | 96.2 % / 0.045 / -0.005 | 97.8 % / 0.030 / 0.004 | 97.5 % / 0.030 / 0.005 |
| oregon-white-oak | 0.6 m | 93.8 % / 0.059 / 0.000 | 95.8 % / 0.047 / 0.007 | 94.8 % / 0.048 / 0.001 | 88.2 % / 0.099 / 0.003 | 92.3 % / 0.065 / -0.001 | 94.8 % / 0.048 / 0.004 | 94.8 % / 0.041 / 0.006 |
| | the same lines, unscaled | 93.8 % / 0.060 / 0.002 | 96.2 % / 0.046 / 0.007 | 95.5 % / 0.047 / 0.001 | 89.2 % / 0.089 / -0.007 | 92.5 % / 0.066 / -0.002 | 95.8 % / 0.046 / 0.004 | 96.7 % / 0.039 / 0.007 |
| oregon-white-oak | 1 m | 93.8 % / 0.078 / 0.002 | 95.8 % / 0.062 / 0.006 | 95.2 % / 0.059 / 0.002 | 87.5 % / 0.130 / 0.013 | 92.3 % / 0.083 / -0.003 | 95.2 % / 0.064 / 0.004 | 95.7 % / 0.054 / 0.008 |
| | the same lines, unscaled | 93.2 % / 0.077 / -0.002 | 95.5 % / 0.061 / 0.006 | 94.7 % / 0.059 / 0.002 | 90.2 % / 0.120 / -0.003 | 92.5 % / 0.082 / -0.008 | 93.7 % / 0.062 / 0.004 | 94.5 % / 0.052 / 0.011 |
| norway-spruce | 0 m | 94.2 % / 0.072 / -0.015 | 96.2 % / 0.065 / 0.000 | 95.0 % / 0.071 / -0.016 | 93.2 % / 0.092 / -0.014 | 93.2 % / 0.083 / -0.024 | 94.7 % / 0.082 / -0.008 | 89.0 % / 0.153 / -0.030 |
| | the same lines, unscaled | 94.2 % / 0.072 / -0.015 | 96.2 % / 0.065 / 0.000 | 95.0 % / 0.071 / -0.016 | 93.2 % / 0.092 / -0.014 | 93.2 % / 0.083 / -0.024 | 94.7 % / 0.082 / -0.008 | 89.0 % / 0.153 / -0.030 |
| norway-spruce | 0.3 m | 98.8 % / 0.029 / -0.014 | 99.0 % / 0.032 / -0.016 | 99.2 % / 0.028 / -0.015 | 98.0 % / 0.041 / -0.015 | 99.0 % / 0.032 / -0.013 | 98.5 % / 0.037 / -0.018 | 95.8 % / 0.050 / -0.013 |
| | the same lines, unscaled | 98.8 % / 0.030 / -0.013 | 99.0 % / 0.032 / -0.017 | 99.2 % / 0.028 / -0.015 | 98.3 % / 0.041 / -0.016 | 98.7 % / 0.033 / -0.016 | 98.7 % / 0.036 / -0.018 | 95.2 % / 0.051 / -0.016 |
| norway-spruce | 0.6 m | 99.7 % / 0.039 / -0.015 | 99.2 % / 0.042 / -0.022 | 99.2 % / 0.035 / -0.018 | 98.0 % / 0.057 / -0.019 | 98.7 % / 0.043 / -0.016 | 99.0 % / 0.049 / -0.023 | 96.2 % / 0.064 / -0.016 |
| | the same lines, unscaled | 99.3 % / 0.040 / -0.014 | 99.0 % / 0.042 / -0.023 | 99.2 % / 0.036 / -0.019 | 98.0 % / 0.056 / -0.020 | 98.8 % / 0.044 / -0.016 | 99.0 % / 0.051 / -0.026 | 96.2 % / 0.065 / -0.020 |
| norway-spruce | 1 m | 99.5 % / 0.052 / -0.023 | 98.8 % / 0.058 / -0.032 | 99.5 % / 0.048 / -0.029 | 97.5 % / 0.071 / -0.025 | 98.7 % / 0.055 / -0.021 | 98.5 % / 0.070 / -0.033 | 92.5 % / 0.083 / -0.020 |
| | the same lines, unscaled | 99.5 % / 0.052 / -0.022 | 99.0 % / 0.061 / -0.037 | 99.0 % / 0.048 / -0.028 | 97.5 % / 0.073 / -0.029 | 98.8 % / 0.056 / -0.022 | 98.7 % / 0.073 / -0.040 | 93.7 % / 0.086 / -0.026 |

`docs/sight.md` states 93 to 99 % and 0.01 to 0.08 for even scale. From 0.8 to 1.25 every ball is inside that but for a fifth of a point (birch, 0.8, 1 m: 92.8 %, 93.3 % unscaled). Outside it are half height for birch and oak, 0.7 with 1 m for both and with 0.6 m for the oak, and twice the height with 1 m for the spruce. The scale itself adds at most 0.010 of error and 2.7 points.

### Two forms of the ball

The first form read the ellipse as a circle of the same area. The second, which is in, compares each limb with the ellipse's width across that limb. Same lines and rays, 192, on the trees before 0.6.1:

| | First | Second | Unscaled |
|---|---|---|---|
| Birch, 2, 0.6 m | 0.053 | 0.041 | 0.041 |
| Oak, 2, 0.6 m | 0.060 | 0.042 | 0.041 |
| Oak, 2, 1 m | 0.076 | 0.055 | 0.055 |
| Oak, 0.5, 0.6 m | 84.0 % / 0.109 | 87.2 % / 0.102 | 88.0 % / 0.093 |
| Birch, 0.5, 0.6 m | 0.116 | 0.115 | 0.113 |

A known graze: a stretched ball wholly past a limb's tip, and beside it, can still be counted as touched. Swept on paper for limbs of 0.05 to 0.4 m radius that stand or lie square to the line, balls of 0.3 to 1 m and heights of 0.5, 0.7, 0.8, 1.25, 1.4 and 2: at most 0.010 for a standing limb at twice the height, 0.011 for a lying one at half, 0.0001 on average over the places where it could, and nothing at the four heights between. Limbs at a slant were not swept. Round balls do not have it. A third width per limb would remove it and is not worth its cost against a mean error of about 0.04.

## Open fault: a low crown is answered badly, at any scale

Lines at eye height through a low crown are the grid's weak spot. It is not the uneven scale's: a tree halved evenly shows it as well. 600 lines, 96 rays, agreement / mean error:

| Tree | Ball | All lines | Target at 1.2 m | Target anywhere in the crown |
|---|---|---|---|---|
| Birch, own size | 0.6 m | 94.3 % / 0.052 | 97.7 % / 0.013 | 91.0 % / 0.091 |
| Birch, halved evenly | 0.6 m | 82.2 % / 0.131 | 76.3 % / 0.121 | 88.0 % / 0.141 |
| Birch, halved evenly | 0.3 m | 89.5 % / 0.096 | 86.3 % / 0.091 | 92.7 % / 0.102 |
| Birch, half height | 0.6 m | 88.3 % / 0.111 | 86.0 % / 0.103 | 90.7 % / 0.119 |
| Oak, own size | 0.6 m | 93.7 % / 0.057 | 96.0 % / 0.016 | 91.3 % / 0.098 |
| Oak, halved evenly | 0.6 m | 89.0 % / 0.113 | 94.7 % / 0.060 | 83.3 % / 0.166 |
| Oak, halved evenly | 0.3 m | 91.2 % / 0.079 | 94.3 % / 0.036 | 88.0 % / 0.121 |
| Oak, half height | 0.6 m | 87.7 % / 0.101 | 91.0 % / 0.057 | 84.3 % / 0.145 |

On the birch the answers are too low (bias -0.05 to -0.06): the crown lets more through than the grid says. Clumped leaves that the grid spreads evenly would do that; it is not tested. The grid stays as it is in this spec.

## Cost (R4)

Against master's build, lines of up to 100 m, two runs at load 7 to 9 and one at 4 to 5:

| | One tree, even | One tree, uneven | Among 3,788, even | Among 3,788, uneven |
|---|---|---|---|---|
| Silver birch | +0.9, +0.8, +0.3 % | +8, +8, +9 % | +3.3, +9.9, +3.2 % | +8, +4, +9 % |
| Norway spruce | 0.0, +1.0, -0.3 % | +16, +16, +15 % | +2.1, +2.7, +2.7 % | +6, +6, +4 % |
| Oregon white oak | -0.4, -0.8, +0.9 % | +10, +12, +13 % | +0.4, +2.2, +1.9 % | +4, +4, +6 % |

The forest figures carry noise: three copies of master's own build differ by up to 6 % on the birch there, and by 1.4 % on one tree. The +9.9 % is over the bar of 5 %; I read it as noise, since uneven scale took +4 % in the same run and a third comparison gave +3.8 %. `bench:sight` against the same build (load 6), 0 and 0.6 m: among 3,788 spruces 1.13 and 1.38 us, 1.11 and 1.38 before; one tree 0.22 and 0.28 us, 0.21 and 0.27 before; uneven 1.16 and 1.63 us, and 0.22 and 0.31 us.

A stretched ball has its own walk over the limbs (`src/sight/stretched.ts`). One more branch in the walk of a round ball cost every evenly scaled tree 5 to 8 %, wherever the work behind it stood: three forms were timed.

A query makes no object; the returned number is boxed as in 0.6.0. A placed tree in a forest takes 445 bytes, 418 before. A forest of 4,000 trees is made in the same 2 ms.
