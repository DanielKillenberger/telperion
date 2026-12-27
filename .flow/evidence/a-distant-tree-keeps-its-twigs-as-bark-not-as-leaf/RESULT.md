# A distant tree keeps its twigs as bark, not as leaf: result

27 Dec 2026, on this desk's RTX 3080, against `origin/master` 548f0c28d.

"Now" was taken on 27 Dec 2026 at 13:15 to 13:21, with the fuller Norway spruce (#418) merged in.

## The five trees and the cypress (R1, R2, R5, R6)

`before-now-full.jpg` shows each as a distant tree of the forest before and now, and the full tree from the same camera. `far_cover/twigs.rs` draws each 4 and 12 times its height away and compares it with two pictures: the full tree at 400 pixels a metre or more, which is what it truly looks like, and the full tree from the same camera, whose twigs are strokes of half a pixel and so wider than they are. The distant tree has to lie between the two, give or take 0.10 in cover and 0.20 in colour, of the true picture's brightest channel.

Cover, and the brightest channel of the colour, over the true picture's:

| Tree | Cover before | Cover now | Colour before | Colour now | Full tree, same camera |
|---|---|---|---|---|---|
| Lantern, red (true 1.00) | 1.01 to 1.07 | 0.97 to 1.02 | 1.27 to 1.32 | 1.19 to 1.21 | 0.95 to 1.16 |
| Big sagebrush, green | 1.04 to 1.11 | 1.01 to 1.09 | 1.44 to 1.54 | 0.76 to 1.03 | 0.63 to 0.91 |
| Witch hazel, red | 1.08 to 1.12 | 1.03 to 1.13 | 1.44 to 1.49 | 0.86 to 0.91 | 0.84 to 0.93 |
| Umbrella thorn, green | 1.00 to 1.12 | 1.00 to 1.05 | 1.21 to 1.35 | 1.01 to 1.14 | 0.81 to 1.25 |
| Hawthorn, green | 0.95 to 1.06 | 0.95 to 1.06 | 0.88 to 1.07 | 0.81 to 0.97 | 0.90 to 1.07 |
| Italian cypress, green | 0.34 to 0.54 | 0.87 | 1.14 to 1.46 | 0.92 to 0.95 | 1.19 to 1.69 |

- Before is the old code under the final test, run once on 27 Dec 2026: the lantern, sagebrush, witch hazel and umbrella thorn fail. The cypress is from an earlier run.
- The full cypress from the same camera has dropped nearly all its twigs and covers 0.27 of the true picture.
- The lantern's red has the least room: at 17 m it is 0.19 over the true picture's, where 0.20 is allowed. Its green, the yellow-green of its leaves on the old code, went from 1.06 to 1.15 down to 0.85 to 0.88 (true 0.72).
- **The hawthorn at 17 m** was 0.76 to 0.78 of the true green in a first version. Tried one at a time there: without the gathered twigs' shadow 0.78, without widening near by 0.92 (but the birch then loses its cover), half a box further back 0.84. It is 0.81 to 0.84 now, 7 to 10 % darker than the full tree from the same camera.
- **Cherries in blossom.** 79 to 91 m away the sargent and yoshino are within 8 % of the true picture's red, under both suns. The full tree from the same camera is 26 to 33 % brighter than the true one there, because it has dropped its twigs. At 26 to 30 m, with the full tree's twigs drawn wide, both are a fifth to a third darker than the true picture and 4 to 11 % brighter than the full tree. The older test compares with that tree, so a colour is now wrong only when it misses its bar of 0.9 against both that tree and the true picture.

## No change while walking (R3)

A walk away from the hawthorn, 13 to 50 m in 35 steps of 4 %: from one step to the next the cover changes by 1.1 % at most and green by 2.6 %. A birch of 40 years at 30 m whose own twigs come in keeps 0.950 to 0.988 of the full tree's cover, the mean of three seeds; before, 0.964 to 1.019. Over eight seeds the least mean is 0.955, with single trees from 0.943 to 0.969 there. The eight were run just before the widening came to begin at 2 pixels.

Older far trees, all green at their old bars: spruce, eight pines, birch, beech, oak, both cherries and their season, the gliding spruce, birch and flowers.

## Light against a low sun

The fuller spruce at 50 m against the sun has 0.85 of the full tree's light (bar 0.80; the old code 0.84 on the old spruce). It had 0.77 to 0.78 until the strips a far needle shoot is drawn with leaned as its needles do. Measured over all shoots at eye level, the share of the sun they take:

| | Needles | Strips before | Strips now |
|---|---|---|---|
| Spruce, sun ahead | 0.050 | 0.018 | 0.065 |
| Spruce, sun behind | 0.545 | 0.615 | 0.555 |
| Scots pine, sun ahead | 0.040 | 0.017 | 0.029 |

## The true picture's light

The oak at 50 m seemed 6 % too dark beside the true picture. Light counted every pixel more than 80 % hidden; in a picture of four samples a pixel that means fully, but the true picture is averaged down, and a quarter of its counted pixels still showed bright sky. Counting only pixels more than 95 % hidden, the oak has 1.02 of the true light, and the old code 1.04. Its mean colour is 1.02 to 1.04 of the true one, the old code's 1.05 to 1.09. No bar moved.

## Cost (R7)

Not measured yet on the forest of the Landscape page with 1,024 trees. In the small test wood of eight trees the card took 0 to 3 % longer for a frame (medians of 5 to 7, before the fuller spruce).

At 256 trees the page held 1,504 and 1,509 MB before, and 1,509, 1,517 and 1,535 MB now, at the end of its tour (two runs and three, taken as pictures were made). It draws 4 to 6 % more triangles. No errors on the console.
