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

## Card time of the shaded leaf pass (R3)

PENDING

## Laying the leaves' depth first (R4)

PENDING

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

## The native flight (R6)

PENDING
