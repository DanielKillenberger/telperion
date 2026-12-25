# A leaf corner is cheap to draw and the forest's cost is checked

RTX 3080, 25 Dec 2026, against master `4321d20e1`. Card times are medians in ms.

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
cherry, in blossom and in summer leaf, at 5, 25, 50 and 100 m (50 and 100 m enlarged twice), 96 stills
at 1920x1080 compared pixel by pixel. Drawing master twice gives the same bytes.

Every difference is rounding: at most 11 pixels of a still differ by more than 2 of 255, no pixel by
more than 18, and the mean colour of no still moves by 0.0001.

## Card time of the shaded leaf pass (R3): missed

The wood of the prototype page, 1,000 trees, the card alone, master and the branch in turns in one run.
Leaves' depth pass + shaded leaf pass:

| View | Master | Branch | Shaded pass, branch to master |
|---|--:|--:|--:|
| High, 2560x1440 | 7.50 + 15.50 | 7.49 + 10.68 | **0.69** |
| Ground, 2560x1440 | 19.93 + 46.16 | 19.50 + 25.53 | **0.55** |
| High, 1920x1080 | 5.17 + 10.64 | 5.14 + 7.21 | 0.68 |
| Ground, 1920x1080 | 11.39 + 24.85 | 11.37 + 14.86 | 0.60 |

The bar was 0.6 in both views at 2560x1440. The ground meets it, the view from above does not. Without the
depth pass (R4) all leaf work against master's is 0.67 in both views: 15.47 of 23.00 from above, 44.10 of
66.09 on the ground.

What was tried to close the gap: a key for the leaf's samples worked out at the pixel from the leaf's name
alone took 10.05 ms from above (0.65), and changed pixels at leaf edges, so it was dropped. With that same
key, looking a leaf up in two steps took 10.00 (0.65); the branch does that with master's key. With only constants handed over and nothing looked up the pass is still 8.58
(0.55), so about 2 ms were left to win there. The host accepted 0.67 on 25 Dec 2026 (spec, Decision Context).

## Laying the leaves' depth first (R4): open

Measured again with the new shader; a last Mac measurement decides it. Whole frame, ms, depth first / off,
1,000 trees. RTX 3080 (card time):

| View | Master | Branch |
|---|--:|--:|
| High, 2560x1440 | 27.91 / 24.64 | 22.99 / 20.43 |
| High, 1920x1080 | 18.97 / 15.95 | 15.50 / 12.84 |
| Ground, 2560x1440 | 70.97 / 72.26 | 49.96 / 49.04 |
| Ground, 1920x1080 | 39.72 / 39.73 | 29.69 / 28.30 |

MacBook M3 Max (until the card is done; one other process held a core, and the branch's shader was the one
before review round 1, with the cheaper key):

| View | Master | Branch |
|---|--:|--:|
| High, 2560x1440 | 88.18 / 85.24 | 67.90 / 66.77 |
| High, 1920x1080 | 61.22 / 57.65 | 46.30 / 44.96 |
| Ground, 2560x1440 | 217.92 / 193.96 | 126.60 / 107.79 |
| Ground, 1920x1080 | 121.85 / 108.52 | 78.51 / 68.16 |

#353 brought the pass in for another view: the landscape page's chapter Creekside in headless Chrome on the
same Mac, 256 trees at 1280x720, where the trees' pass fell from about 100 ms to 27 to 34. The same view
rebuilt natively on the RTX 3080, trees' pass in ms, depth first / off:

| Creekside | Master | Branch |
|---|--:|--:|
| 1280x720 | 15.03 / 12.37 | 12.00 / 9.63 |
| 2560x1440 | 37.72 / 32.41 | 29.91 / 25.29 |

The pass cuts the leaf pixels shaded there from 1.57 to 0.55 million at 1280x720 and still costs time.

## The check (R5)

`crates/telperion-render/src/forest/cost_tests.rs`, in the drawing half of the gate. Eight trees of four
kinds, two views, 1280x720. Counts of two runs are equal. Seen red: with the lit leaf pass drawn twice
the trees' pass goes to 125 of 99 thousand vertices from above and 15,791 of 11,100 on the ground; with one
more value of four numbers the corner hands over 6 values and 17 numbers, over 5 and 13. A pass recorded
twice in a frame fails by name.

| Pass | High: vertices, triangles (thousand) | Ceiling | Ground | Ceiling |
|---|--:|--:|--:|--:|
| Wide shadow | 260, 233 | 275, 245 | 662, 467 | 695, 490 |
| Depth of wood and ground | 31, 21 | 33, 22 | 240, 168 | 252, 177 |
| Trees, leaves' depth included | 93, 53 | 99, 56 | 10,608, 7,955 | 11,100, 8,350 |

The card's time of the same frames is printed with it and not judged. The gate runs the check in the part
that has the card alone.

## The native flight (R6): open

To be measured at the final head.
