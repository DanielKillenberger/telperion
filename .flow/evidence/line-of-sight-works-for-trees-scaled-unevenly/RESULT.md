# Line of sight for trees scaled unevenly: what was measured

26 Dec 2026, Node 26.13.1, the owner's desktop, trees of this branch before it took master in. Reproduce with `npm run build`, then `node scripts/sight-truth.mjs --uneven [id ...]` (about 25 minutes for one species) and `npm run bench:sight -- <second dist>`.

## Even scale is untouched (R4)

930,000 comparisons, answers and bounds, of the published 0.6.0, master's source and this one: birch, spruce and oak, any rotation, scales of 0.3 to 2.3 as a number and as a vector with rounding errors, balls of 0 to 1 m, and forests of 3,788 trees with lines of 30, 100 and 200 m. 200,353 answers lay between 0 and 1. None differs by a bit.

## Against true rays (R2)

600 lines, 192 rays, the tree 1 wide and as high as the column says. Agreement on "at least half in view" / mean error / bias. The second row of each pair asks the unscaled tree along the same lines through it, for a round ball whose outline has the same area.

| Species | Target | 0.8 | 1.25 | 1 | 0.5 | 0.7 | 1.4 | 2 |
|---|---|---|---|---|---|---|---|---|
| silver-birch | 0 m | 91.3 % / 0.112 / -0.028 | 93.2 % / 0.094 / -0.005 | 90.2 % / 0.116 / -0.040 | 84.7 % / 0.196 / -0.024 | 90.8 % / 0.124 / -0.014 | 93.3 % / 0.095 / -0.009 | 92.8 % / 0.094 / -0.014 |
| | the same lines, unscaled | 91.3 % / 0.112 / -0.028 | 93.2 % / 0.094 / -0.005 | 90.2 % / 0.116 / -0.040 | 84.7 % / 0.196 / -0.024 | 90.8 % / 0.124 / -0.014 | 93.3 % / 0.095 / -0.009 | 92.8 % / 0.094 / -0.014 |
| silver-birch | 0.3 m | 96.8 % / 0.043 / -0.025 | 97.0 % / 0.035 / -0.019 | 96.5 % / 0.041 / -0.024 | 92.0 % / 0.087 / -0.045 | 96.8 % / 0.050 / -0.029 | 97.7 % / 0.037 / -0.022 | 97.2 % / 0.034 / -0.014 |
| | the same lines, unscaled | 96.7 % / 0.044 / -0.026 | 97.2 % / 0.035 / -0.019 | 95.8 % / 0.038 / -0.024 | 90.8 % / 0.092 / -0.048 | 96.2 % / 0.049 / -0.027 | 97.2 % / 0.037 / -0.022 | 97.5 % / 0.032 / -0.015 |
| silver-birch | 0.6 m | 94.5 % / 0.057 / -0.025 | 96.2 % / 0.043 / -0.020 | 95.0 % / 0.049 / -0.022 | 88.7 % / 0.115 / -0.050 | 93.7 % / 0.066 / -0.026 | 97.0 % / 0.045 / -0.022 | 97.2 % / 0.041 / -0.014 |
| | the same lines, unscaled | 93.3 % / 0.057 / -0.026 | 96.8 % / 0.042 / -0.019 | 95.0 % / 0.049 / -0.023 | 87.2 % / 0.113 / -0.053 | 92.7 % / 0.066 / -0.028 | 96.5 % / 0.044 / -0.022 | 96.7 % / 0.041 / -0.016 |
| silver-birch | 1 m | 92.7 % / 0.073 / -0.024 | 95.2 % / 0.053 / -0.020 | 93.5 % / 0.060 / -0.022 | 82.5 % / 0.145 / -0.049 | 91.8 % / 0.086 / -0.022 | 95.5 % / 0.056 / -0.023 | 95.7 % / 0.056 / -0.016 |
| | the same lines, unscaled | 93.3 % / 0.075 / -0.027 | 94.5 % / 0.054 / -0.020 | 94.5 % / 0.062 / -0.023 | 83.0 % / 0.141 / -0.060 | 91.2 % / 0.086 / -0.029 | 94.7 % / 0.055 / -0.023 | 94.7 % / 0.053 / -0.016 |
| oregon-white-oak | 0 m | 94.8 % / 0.065 / -0.000 | 97.7 % / 0.046 / 0.007 | 94.5 % / 0.069 / -0.002 | 93.0 % / 0.096 / -0.036 | 93.0 % / 0.081 / -0.004 | 95.5 % / 0.061 / -0.005 | 93.8 % / 0.068 / -0.008 |
| | the same lines, unscaled | 94.8 % / 0.065 / -0.000 | 97.7 % / 0.046 / 0.007 | 94.5 % / 0.069 / -0.002 | 93.0 % / 0.096 / -0.036 | 93.0 % / 0.081 / -0.004 | 95.5 % / 0.061 / -0.005 | 93.8 % / 0.068 / -0.008 |
| oregon-white-oak | 0.3 m | 95.7 % / 0.045 / -0.007 | 97.0 % / 0.035 / 0.004 | 96.8 % / 0.034 / -0.001 | 92.2 % / 0.069 / -0.006 | 97.2 % / 0.042 / -0.005 | 97.3 % / 0.031 / 0.005 | 96.8 % / 0.030 / 0.003 |
| | the same lines, unscaled | 95.5 % / 0.044 / -0.008 | 97.2 % / 0.034 / 0.003 | 96.8 % / 0.034 / -0.002 | 92.8 % / 0.068 / -0.010 | 97.0 % / 0.042 / -0.007 | 97.8 % / 0.029 / 0.004 | 97.3 % / 0.029 / 0.002 |
| oregon-white-oak | 0.6 m | 93.5 % / 0.063 / -0.005 | 95.8 % / 0.050 / 0.007 | 94.0 % / 0.048 / 0.001 | 87.2 % / 0.102 / 0.000 | 93.7 % / 0.061 / -0.003 | 95.0 % / 0.045 / 0.007 | 96.3 % / 0.042 / 0.006 |
| | the same lines, unscaled | 94.0 % / 0.062 / -0.006 | 95.7 % / 0.048 / 0.006 | 94.5 % / 0.048 / 0.000 | 88.0 % / 0.093 / -0.009 | 94.5 % / 0.060 / -0.005 | 96.2 % / 0.043 / 0.006 | 97.3 % / 0.041 / 0.006 |
| oregon-white-oak | 1 m | 92.7 % / 0.080 / -0.002 | 95.5 % / 0.066 / 0.006 | 95.3 % / 0.060 / 0.002 | 86.3 % / 0.132 / 0.010 | 93.5 % / 0.080 / -0.006 | 96.7 % / 0.059 / 0.007 | 95.7 % / 0.055 / 0.008 |
| | the same lines, unscaled | 92.3 % / 0.080 / -0.006 | 95.2 % / 0.064 / 0.007 | 94.8 % / 0.059 / 0.002 | 90.7 % / 0.123 / -0.004 | 93.2 % / 0.079 / -0.010 | 94.0 % / 0.060 / 0.007 | 94.8 % / 0.055 / 0.011 |
| norway-spruce | 0 m | 95.7 % / 0.070 / -0.014 | 94.2 % / 0.076 / -0.020 | 95.2 % / 0.068 / -0.009 | 94.0 % / 0.087 / -0.014 | 93.5 % / 0.080 / -0.024 | 94.3 % / 0.087 / -0.015 | 88.5 % / 0.150 / -0.023 |
| | the same lines, unscaled | 95.7 % / 0.070 / -0.014 | 94.2 % / 0.076 / -0.020 | 95.2 % / 0.068 / -0.009 | 94.0 % / 0.087 / -0.014 | 93.5 % / 0.080 / -0.024 | 94.3 % / 0.087 / -0.015 | 88.5 % / 0.150 / -0.023 |
| norway-spruce | 0.3 m | 99.0 % / 0.028 / -0.010 | 99.3 % / 0.030 / -0.011 | 99.3 % / 0.027 / -0.010 | 99.0 % / 0.038 / -0.013 | 98.8 % / 0.032 / -0.012 | 98.7 % / 0.034 / -0.020 | 96.5 % / 0.046 / -0.009 |
| | the same lines, unscaled | 98.7 % / 0.028 / -0.011 | 99.2 % / 0.030 / -0.012 | 99.2 % / 0.027 / -0.010 | 99.0 % / 0.039 / -0.015 | 98.7 % / 0.033 / -0.013 | 98.3 % / 0.034 / -0.019 | 97.2 % / 0.044 / -0.012 |
| norway-spruce | 0.6 m | 99.2 % / 0.037 / -0.011 | 98.5 % / 0.041 / -0.017 | 99.3 % / 0.033 / -0.013 | 98.8 % / 0.053 / -0.018 | 98.8 % / 0.043 / -0.012 | 98.3 % / 0.046 / -0.022 | 96.0 % / 0.058 / -0.014 |
| | the same lines, unscaled | 99.3 % / 0.037 / -0.010 | 98.5 % / 0.042 / -0.018 | 99.3 % / 0.033 / -0.013 | 99.0 % / 0.052 / -0.020 | 99.0 % / 0.043 / -0.012 | 98.3 % / 0.047 / -0.025 | 96.8 % / 0.056 / -0.019 |
| norway-spruce | 1 m | 99.2 % / 0.050 / -0.018 | 98.8 % / 0.057 / -0.027 | 99.0 % / 0.049 / -0.023 | 98.3 % / 0.069 / -0.026 | 98.7 % / 0.054 / -0.016 | 98.5 % / 0.067 / -0.031 | 94.3 % / 0.076 / -0.025 |
| | the same lines, unscaled | 99.3 % / 0.050 / -0.016 | 98.8 % / 0.060 / -0.030 | 99.0 % / 0.048 / -0.021 | 98.7 % / 0.069 / -0.029 | 98.7 % / 0.055 / -0.017 | 98.3 % / 0.070 / -0.038 | 94.0 % / 0.077 / -0.029 |

`docs/sight.md` states 93 to 99 % and 0.01 to 0.08 for even scale. From 0.8 to 1.25 every ball is inside that but for a third of a point at 1 m and 0.8 (birch and oak, 92.7 %). Outside it are half height for birch and oak, and 0.7 with 1 m for birch.

### Two forms of the ball

The first form read the ellipse as a circle of the same area. The second, which is in, compares each limb with the ellipse's width across that limb. Same lines and rays, 192:

| | First | Second | Unscaled |
|---|---|---|---|
| Birch, 2, 0.6 m | 0.053 | 0.041 | 0.041 |
| Oak, 2, 0.6 m | 0.060 | 0.042 | 0.041 |
| Oak, 2, 1 m | 0.076 | 0.055 | 0.055 |
| Oak, 0.5, 0.6 m | 84.0 % / 0.109 | 87.2 % / 0.102 | 88.0 % / 0.093 |
| Birch, 0.5, 0.6 m | 0.116 | 0.115 | 0.113 |

## Open fault: a low crown is answered badly, at any scale

Lines at eye height through a low crown are the grid's weak spot. It is not the uneven scale's: a tree halved evenly shows it as well. 600 lines, 96 rays, agreement / mean error:

| Tree | Ball | All lines | Target at 1.2 m | Target anywhere in the crown |
|---|---|---|---|---|
| Birch, own size | 0.6 m | 95.0 % / 0.053 | 98.0 % / 0.013 | 92.0 % / 0.092 |
| Birch, halved evenly | 0.6 m | 82.0 % / 0.134 | 76.0 % / 0.123 | 88.0 % / 0.146 |
| Birch, halved evenly | 0.3 m | 89.5 % / 0.099 | 86.7 % / 0.092 | 92.3 % / 0.107 |
| Birch, half height | 0.6 m | 89.2 % / 0.113 | 85.3 % / 0.102 | 93.0 % / 0.124 |
| Oak, own size | 0.6 m | 93.0 % / 0.059 | 96.3 % / 0.017 | 89.7 % / 0.101 |
| Oak, halved evenly | 0.6 m | 87.8 % / 0.112 | 92.3 % / 0.060 | 83.3 % / 0.164 |
| Oak, halved evenly | 0.3 m | 90.8 % / 0.080 | 93.7 % / 0.037 | 88.0 % / 0.122 |
| Oak, half height | 0.6 m | 88.0 % / 0.099 | 90.3 % / 0.055 | 85.7 % / 0.143 |

On the birch the answers are too low (bias -0.05 to -0.06): the crown lets more through than the grid says. Clumped leaves that the grid spreads evenly would do that; it is not tested. The grid stays as it is in this spec.

## Cost (R4)

PENDING: held until 0.6.1 is out. A first run with the desk busy (load 9 to 13), lines of 100 m: even -2 to +2 % against 0.6.0, uneven with the second form +2 to +13 %, for one tree and among 3,788.

A query makes no object; the returned number is boxed as in 0.6.0. A placed tree in a forest takes 445 bytes, 418 before. A forest of 4,000 trees is made in the same 2 ms.
