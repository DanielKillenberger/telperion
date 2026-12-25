# The light of the steps in three.js: causes and state

25 Dec 2026, RTX 3080, headless Chromium, three.js 0.187, master 735661eaa. Trees of 40 years, a group 6 pixels wide, the mean of 2 sides. Run again with `trial/light.mjs`. The number is the step's mean light as a share of the tree's, drawn sharply: at 480 pixels a metre for the spruce, 960 for the pine and 240 for the oak and the birch.

## Before and after the first cure (WebGL)

| Tree | Step | With the sun, before | after | Against the sun, before | after |
|---|---|---|---|---|---|
| Norway spruce | 1.60 m | **89.9** | 91.4 | **87.5** | **84.7** |
|  | 1.13 m | 93.9 | 95.4 | **84.7** | **87.8** |
|  | 0.80 m | **87.8** | **89.0** | **83.3** | **86.8** |
|  | 0.57 m | **89.1** | 90.2 | **87.8** | 91.7 |
|  | 0.40 m | 91.8 | 93.0 | 90.7 | 94.5 |
|  | 0.28 m | 94.7 | 96.0 | 92.4 | 96.5 |
|  | 0.20 m | 98.8 | 99.9 | 91.9 | 96.5 |
| Scots pine | 0.80 m | 97.4 | 99.4 | 106.6 | 96.2 |
|  | 0.57 m | 96.7 | 99.5 | 104.1 | 95.8 |
|  | 0.40 m | 97.6 | 98.6 | 102.9 | 98.0 |
|  | 0.28 m | 94.5 | 95.4 | 100.2 | 97.7 |
|  | 0.20 m | 96.0 | 96.6 | 98.3 | 98.4 |
| Oregon white oak | 1.13 m | **110.9** | **110.9** | 94.8 | 92.8 |
|  | 0.80 m | 109.1 | 109.3 | 98.9 | 97.4 |
|  | 0.57 m | 109.1 | 109.2 | 95.0 | 94.7 |
|  | 0.40 m | 107.7 | 107.9 | 97.7 | 97.3 |
|  | 0.28 m | 108.2 | 108.3 | 99.2 | 98.8 |
|  | 0.20 m | 106.9 | 107.1 | 97.7 | 97.5 |
| Silver birch | 1.60 m | 101.4 | 100.9 | 104.5 | 103.1 |
|  | 1.13 m | 106.9 | 107.7 | 102.9 | 100.8 |
|  | 0.80 m | 103.1 | 103.4 | 101.6 | 101.4 |
|  | 0.57 m | 105.5 | 105.7 | 100.2 | 99.5 |
|  | 0.40 m | 105.6 | 105.8 | 100.1 | 100.1 |
|  | 0.28 m | 106.3 | 106.4 | 99.6 | 99.6 |
|  | 0.20 m | 106.8 | 107.0 | 99.0 | 98.9 |

The pine's miss of up to 16 % reported by #371 is no longer there on this master, before any change.

## First cause: a needle's normal is read beside the needle

A window of 4 m in the crown, against the sun, drawn ever more sharply. Read as three.js reads it, the tree's light drifts as pixels shrink. Read inside the needle, it is nearly right from the start, and both end at the same value.

| Pixels a metre | 240 | 480 | 960 | 1920 |
|---|---|---|---|---|
| Pine, as three.js reads it | 0.0230 | 0.0210 | 0.0201 | 0.0197 |
| Pine, inside the needle | 0.0208 | 0.0201 | 0.0198 | 0.0196 |
| Spruce, as three.js reads it | 0.0169 | 0.0162 | 0.0159 | 0.0159 |
| Spruce, inside the needle | 0.0157 | 0.0155 | 0.0155 | 0.0158 |

## Second cause: a spruce's coarse steps show too much wood

The first cure is not enough for the spruce, whose 0.8 m step was then taken apart (inside the needle, 240 pixels a metre):

| Drawn | Step as a share of the tree, under the sky alone |
|---|---|
| The whole tree | 87.9 % |
| The leaves alone | 98.4 % |
| The wood alone | 98.0 % |
| The whole tree, every leaf under an open sky | 89.6 % |

Leaves and wood are each right, and their mixture is not. Under the sky the spruce's wood returns an eighth of what its needles do. With the wood painted white and the needles black, the wood is this share of what is seen:

| Tree | In the tree | In its steps, coarse to fine |
|---|---|---|
| Norway spruce | 20.6 % | 34.5, 30.6, 31.3, 28.8, 27.5, 26.5, 26.4 % |
| Scots pine | 26.7 % | 30.4, 30.7, 29.0, 28.0, 27.0 % |
| Oregon white oak | 25.4 % | 26.1, 24.2, 24.7, 24.0, 23.3, 23.0 % |

`steps.rs` gives the twigs of a step the width at which its bare wood covers what the tree's bare wood does, and then the leaves the width that fills up the rest. Nothing holds how much of that wood is seen between the leaves. A spruce's needles stand round their twig and hide it. The one piece in their place does not.

## A probe, not built

In a copy, the leaves were given the width at which they alone cover what the tree's leaves alone do, and the twigs then the width that fills up the rest. That is some 15 lines in `steps.rs`, with the same triangles.

| Tree | Light, with the sun | Against it | Over the bar |
|---|---|---|---|
| Norway spruce | 95.9 to 104.9 % | 99.4 to 104.1 % | none |
| Scots pine | 95.7 to 99.5 % | 93.3 to 96.4 % | none |
| Silver birch | 103.7 to 110.6 % | 95.1 to 109.5 % | 1.13 m, 110.6 % |
| Oregon white oak | 106.2 to 114.9 % | 96.0 to 103.5 % | 1.13, 0.80 and 0.57 m: 114.9, 112.5, 111.6 % |

The spruce then shows 77 to 88 % of the tree's wood, so the probe overshoots.
