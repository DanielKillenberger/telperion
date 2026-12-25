# A leaf corner is cheap to draw and the forest's cost is checked

RTX 3080, 25 Dec 2026, against master `4321d20e1`. Card times are medians in ms.

## What a corner hands over (R1)

A forest leaf's corner handed 14 values to its pixels. It now hands over 5, holding 11 numbers: the
normal, the place on the leaf in metres and on its picture, the distance from the midrib, and the name
of the leaf. What a leaf has all over itself is looked up at the pixel. On a wood of 120 trees that was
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

- **The lookup** changes rounding only: at most 11 of 255 in any pixel, and at most 12 pixels in a still
  by more than 2.
- **One cause changes more.** A cut leaf edge covers part of a pixel and takes some of its four samples.
  Which ones came from decimals computed anew in the depth program and in the lit program. The lookup
  computes them another way, so the last digit could differ, and with it the choice. The choice now comes
  from the leaf's stored bits, equal in both programs. Single edge pixels on the same leaves fall
  differently, up to 112,000 of 2 million on the birch filling the picture at 5 m, and the mean colour
  moves by at most 0.007 of 255. `enlarged.jpg` shows the worst places eight times enlarged: before,
  before with only the new choice, after.

## Card time of the shaded leaf pass (R3)

PENDING

## Laying the leaves' depth first (R4)

PENDING

## The check (R5)

`crates/telperion-render/src/forest/cost_tests.rs`, in the drawing half of the gate. Eight trees of four
kinds, two views, 1280x720. Counts of two runs are equal. Seen red: with the lit leaf pass drawn twice
the lit pass goes to 125 of 99 thousand vertices from above and 15,791 of 11,100 on the ground; with one
more value of four numbers the corner hands over 6 values and 15 numbers, over 5 and 11.

| Pass | High: vertices, triangles (thousand) | Ceiling | Ground | Ceiling |
|---|--:|--:|--:|--:|
| Wide shadow | 260, 233 | 275, 245 | 662, 467 | 695, 490 |
| Depth of wood and ground | 31, 21 | 33, 22 | 240, 168 | 252, 177 |
| Trees, leaves' depth included | 93, 53 | 99, 56 | 10,608, 7,955 | 11,100, 8,350 |

Card time printed beside it: 0.42 ms from above and 2.19 to 2.42 on the ground, on a shared card. It is
not judged.

## The native flight (R6)

PENDING
