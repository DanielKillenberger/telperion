# A distant tree keeps its twigs as bark, not as leaf: result

27 Dec 2026, on this desk's RTX 3080, against `origin/master` 548f0c28d.

## The five trees and the cypress (R1, R2, R5, R6)

`before-now-full.jpg` shows each as a distant tree of the forest before and now, and the full tree from the same camera. `far_cover/twigs.rs` draws each 4 and 12 times its height away and compares it with two pictures: the full tree at 400 pixels a metre or more, which is what it truly looks like, and the full tree from the same camera, whose twigs are strokes of half a pixel and so wider than they are. The distant tree has to lie between the two, give or take 0.10 in cover and 0.20 in colour, of the true picture's brightest channel.

Cover, and the brightest channel of the colour, over the true picture's:

| Tree | Cover before | Cover now | Colour before | Colour now |
|---|---|---|---|---|
| Lantern, red | not kept | 0.98 to 1.01 | 1.46 to 1.59 | 1.14 to 1.19 |
| Big sagebrush, green | not kept | 1.00 to 1.01 | 1.30 to 1.57 | 0.87 to 0.99 |
| Witch hazel, red | 1.08 to 1.12 | 0.91 to 1.10 | 1.44 to 1.49 | 0.81 to 1.04 |
| Umbrella thorn, green | 1.00 to 1.12 | 1.00 to 1.05 | 1.21 to 1.35 | 0.93 to 1.06 |
| Hawthorn, green | 0.95 to 1.06 | 0.95 to 1.06 | 0.88 to 1.06 | 0.76 to 1.00 |
| Italian cypress, green | 0.34 to 0.54 | 0.86 | 1.14 to 1.46 | 0.92 to 0.96 |

- The colour before of the lantern and the sagebrush is the range over all three channels.
- The full cypress from the same camera covers 0.84 to 0.86 of the true picture too.
- The hawthorn's fault was the mildest, and the old code passes this test for it. At 17 m it is now darker than the true tree, 0.76 against 0.91 of the full tree from the same camera. From 51 m it is right.

## No change while walking (R3)

A walk away from the hawthorn, 13 to 50 m in 35 steps of 4 %: from one step to the next the cover changes by 0.9 % at most and green by 3.2 %. A birch of 40 years at 30 m whose own twigs come in keeps 0.950 to 0.988 of the full tree's cover; before, 0.964 to 1.019. Its bar begins at 0.95, so there is no room left under it.

## Cost (R7)

Not measured yet on the forest of the Landscape page. In the small test wood of eight trees the card takes 0 to 3 % longer for a frame (medians of 5 to 7), and draws 15,600 triangles more in each pass.

At 256 trees the page held 1,504 and 1,509 MB before, and 1,509, 1,517 and 1,535 MB now, at the end of its tour (two runs and three, taken as pictures were made). It draws 4 to 6 % more triangles. No errors on the console.
