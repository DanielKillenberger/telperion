# A leaf corner is cheap to draw and the forest's cost is checked

RTX 3080, 25 Dec 2026. Card times are medians in ms. R1, R3 and R4 were measured against master `4321d20e1`,
before distant crowns became the core's groups (#384). The pictures, the check's counts, the flight and the
page were taken again after merging master `6dbf4d1c3`, which has #384.

## What a corner hands over (R1)

A forest leaf's corner handed 13 values of 39 numbers to its pixels, 14 with its position. It now hands
over 5, holding 13 numbers: the normal, the place on the leaf in metres and on its picture, the distance
from the midrib, and the name of the blade with the seed of its edge. The rest of what a blade has all
over itself is looked up at the pixel, and only where the blade takes one of its samples. On a wood of 120 trees that was
faster than working it out once a corner and handing it over flat:

| Shaded leaf pass, 1440p | Master | Looked up at the pixel | Worked out at the corner, flat |
|---|--:|--:|--:|
| High | 2.76 | 1.78 | 2.16 |
| Ground | 31.42 | 16.08 | 22.26 |

The single tree and the forest still share the functions that shade a leaf.

## The picture (R2)

`before-after-sun-a.jpg` and `before-after-sun-b.jpg`: spruce, pine, birch, oak and the film's Sargent
cherry, in blossom and in summer leaf, at 5, 25, 50 and 100 m (50 and 100 m enlarged twice), 48 views at
1920x1080, each drawn by master and by this change and compared pixel by pixel.

Every difference is rounding: at most 16 pixels of a view differ by more than 2 of 255, no pixel by more than
12, and the mean colour of no view moves by 0.0001. The cherry's blossom is missing from 25 m on in both.

## Card time of the shaded leaf pass (R3): missed

The wood of the prototype page, 1,000 trees, 2560x1440, the card alone, all shaders in turns in one run.
Leaves' depth pass + shaded leaf pass:

| View | Master | New corner, depth pass kept | This change, no depth pass |
|---|--:|--:|--:|
| High | 7.63 + 15.51 | 7.61 + 10.61 | 0 + 15.43 |
| Ground | 20.03 + 46.22 | 19.64 + 25.57 | 0 + 44.10 |

The bar was 0.6 in both views. The shaded pass alone, with the depth pass kept, is at **0.69** from above
(0.68 in this run) and **0.55** on the ground. With the depth pass gone (R4) the shaded pass also does the
hidden leaves, so all leaf work counts: **0.67** of master's in both views. The host accepted that on
25 Dec 2026 (spec, Decision Context).

What was tried to close the gap from above: a cheaper key for the samples a leaf takes, worked out from its
name alone, took 10.05 ms (0.65) and changed pixels at leaf edges, so it was dropped. With only constants
handed over and nothing looked up the pass is still 8.58 ms (0.55).

## Laying the leaves' depth first (R4): removed

The pass costs time in nearly every view of the wood and in the view it was added for, on both machines.
Whole frame in ms, depth first / off, 1,000 trees. RTX 3080, card time:

| View | Master | New corner |
|---|--:|--:|
| High, 2560x1440 | 28.01 / 24.73 | 23.07 / 20.37 |
| High, 1920x1080 | 19.02 / 15.96 | 15.52 / 12.83 |
| Ground, 2560x1440 | 71.10 / 72.20 | 50.12 / 49.09 |
| Ground, 1920x1080 | 39.85 / 39.76 | 29.81 / 28.27 |

MacBook M3 Max, until the card is done (one other process held a core; the new corner is the one before
review round 1, with the cheaper key):

| View | Master | New corner |
|---|--:|--:|
| High, 2560x1440 | 88.18 / 85.24 | 67.90 / 66.77 |
| High, 1920x1080 | 61.22 / 57.65 | 46.30 / 44.96 |
| Ground, 2560x1440 | 217.92 / 193.96 | 126.60 / 107.79 |
| Ground, 1920x1080 | 121.85 / 108.52 | 78.51 / 68.16 |

#353 added the pass for the landscape page's chapter Creekside, 256 trees at 1280x720, where the trees' pass
fell from about 100 ms to 27 to 34 in headless Chrome on the same Mac. That view, rebuilt natively, trees'
pass in ms, depth first / off:

| Creekside | Master | New corner |
|---|--:|--:|
| RTX 3080, 1280x720 | 15.03 / 12.37 | 12.00 / 9.63 |
| RTX 3080, 2560x1440 | 37.72 / 32.41 | 29.91 / 25.29 |
| M3 Max, 1280x720 | 45.54 / 39.13 | 32.59 / 26.70 |
| M3 Max, 2560x1440 | 119.82 / 98.12 | 89.19 / 69.21 |

M3 Max, the same runs until the card is done: master 49.02 / 42.57 and 123.29 / 101.45, new corner
35.85 / 29.96 and 92.60 / 72.64 (rounds agree within 1 %; one other process held a core, swap nearly full).

Why #353 gained and this does not is likely, but not proven, the later change to how a leaf covers a pixel's
samples (#357). The Mac's browser was not timed again.

Without the pass, the first of two equally near leaves would be seen instead of the last: up to 2,861 pixels
of a spruce at 25 m differed by more than 2 of 255. The steady leaves therefore let the later one win, and
the 48 stills are then the same bytes as with the pass.

## The check (R5)

`crates/telperion-render/src/forest/cost_tests.rs`, in the drawing half of the gate. Eight trees of four
kinds, two views, 1280x720. Counts of two runs are equal. Seen red before #384: with the lit leaf pass drawn twice
the trees' pass goes to 93 of 66 thousand vertices from above and 10,608 of 5,700 on the ground; with one
more value of four numbers the corner hands over 6 values and 17 numbers, over 5 and 13. A pass recorded
twice in a frame fails by name.

| Pass | High: vertices, triangles (thousand) | Ceiling | Ground | Ceiling |
|---|--:|--:|--:|--:|
| Wide shadow | 147, 82 | 155, 87 | 555, 323 | 585, 340 |
| Depth of wood and ground | 32, 21 | 33, 22 | 254, 175 | 267, 185 |
| Trees | 131, 73 | 138, 77 | 6,465, 4,826 | 6,800, 5,080 |

The card's time of the same frames is printed with it and not judged. The gate runs the check in the part
that has the card alone.

## The native flight (R6)

`forest_flythrough --keyframes`, 1,024 trees, 1920x1080, the card alone, once each. Card time of a frame, ms:

| | Master | This change | |
|---|--:|--:|--:|
| Mean of the eight poses | 35.78 | 27.30 | -24 % |
| Lightest, 4.0 s | 21.40 | 17.06 | -20 % |
| Heaviest, 20.5 s | 49.18 | 37.09 | -25 % |
| Trees' pass, mean | 28.42 | 19.94 | -30 % |

Both hold 2,714.52 MiB on the card. The pictures of the eight poses differ by more than 2 of 255 in at most
63 pixels, by more than 32 in one. Before #384, two runs each gave 35.2 against 24.7 and 25.1.

## The landscape page, live

`npm run test:landscape`, headless Chrome, because MergeFoundry's own browser has no WebGPU adapter. Four
loads each in turns, no other heavy job on the desk. All eight pass, without a page error:

| | First tree, ms (limit 5,000) | Growth p95, ms (limit 55) |
|---|--:|--:|
| Master | 2,247, 2,188, 2,175, 2,179 | 33.2 to 33.3 |
| This change | 2,231, 2,316, 2,202, 2,217 | 33.2 to 33.3 |

Earlier the same day, on a busy desk and before #384, the first tree had come 1 to 6 s later with this change.
That does not repeat. The test now needs more than 6 GB of memory; it was killed there and ran with 10.
