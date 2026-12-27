# A distant tree keeps its twigs as bark, not as leaf: result

27 Dec 2026, on this desk's RTX 3080, against `origin/master` 548f0c28d.

**The figures and pictures below are from before review round 1.** Its fixes changed how far back a gathered twig lies and which picture the tests compare with. They are taken anew on the final head.

## The five trees and the cypress (R1, R2, R5, R6)

`before-now-full.jpg` shows each as a distant tree of the forest before and now, and the full tree from the same camera. `far_cover/twigs.rs` draws each 4 and 12 times its height away and compares it with two pictures: the full tree at 400 pixels a metre or more, which is what it truly looks like, and the full tree from the same camera, whose twigs are strokes of half a pixel and so wider than they are. The distant tree has to lie between the two, give or take 0.10 in cover and 0.20 in colour, of the true picture's brightest channel.

Cover, and the brightest channel of the colour, over the true picture's:

| Tree | Cover before | Cover now | Colour before | Colour now | Full tree, same camera |
|---|---|---|---|---|---|
| Lantern, green (true 0.72) | 1.01 to 1.07 | 0.98 to 1.02 | 1.06 to 1.15 | 0.81 to 0.86 | 0.67 to 0.79 |
| Big sagebrush, green | 1.04 to 1.11 | 1.00 to 1.09 | 1.44 to 1.54 | 0.80 to 1.08 | 0.61 to 0.91 |
| Witch hazel, red | 1.08 to 1.12 | 0.98 to 1.10 | 1.44 to 1.49 | 0.86 to 0.97 | 0.84 to 0.93 |
| Umbrella thorn, green | 1.00 to 1.12 | 1.00 to 1.05 | 1.21 to 1.35 | 1.00 to 1.10 | 0.81 to 1.06 |
| Hawthorn, green | 0.95 to 1.06 | 0.95 to 1.07 | 0.88 to 1.07 | 0.81 to 1.03 | 0.91 to 1.02 |
| Italian cypress, green | 0.34 to 0.54 | 0.86 | 1.14 to 1.46 | 0.88 to 0.94 | 0.74 to 0.92 |

- Before is the old code under the final test, run once on 27 Dec 2026: the lantern, sagebrush, witch hazel and umbrella thorn fail. The cypress is from an earlier run.
- The full cypress from the same camera covers 0.84 to 0.86 of the true picture too.
- **The hawthorn at 17 m** was 0.76 to 0.78. Tried one at a time: without the gathered twigs' shadow 0.78, without widening near by 0.92 (but the birch then loses its cover), half a box further back 0.84. Sky light, facing and bark age each move it by 0.02 at most. Drawn further back the less sky they see, the twigs give 0.81 to 0.83; 9 to 11 % too dark is left.
- **Cherries in blossom.** 79 to 91 m away the sargent and yoshino are within 5 % of the true picture's colour, under both suns. The full tree from the same camera is 2 to 20 % brighter than the true one, because it has dropped its twigs. The older test compares with that tree, so a colour is now wrong only when it misses its bar of 0.9 against both that tree and the true picture.

## No change while walking (R3)

A walk away from the hawthorn, 13 to 50 m in 35 steps of 4 %: from one step to the next the cover changes by 1.1 % at most and green by 2.6 %. A birch of 40 years at 30 m whose own twigs come in keeps 0.950 to 0.988 of the full tree's cover, the mean of three seeds; before, 0.964 to 1.019. Over eight seeds the least mean is 0.955, with single trees from 0.943 to 0.969 there. The eight were run just before the widening came to begin at 2 pixels.

Older far trees, run one by one on the final shader merged with master 256db10a1, all green: spruce, pine, birch, beech, oak, the gliding spruce and the gliding birch. All older bars are back at their old numbers. The spruce at 50 m against the sun is still under its bar of 0.80 for light: 0.77 to 0.78 of the true picture's with its twigs a whole box further back.

## Cost (R7)

Not measured yet on the forest of the Landscape page. In the small test wood of eight trees the card takes 0 to 3 % longer for a frame (medians of 5 to 7), and draws 15,600 triangles more in each pass.

At 256 trees the page held 1,504 and 1,509 MB before, and 1,509, 1,517 and 1,535 MB now, at the end of its tour (two runs and three, taken as pictures were made). It draws 4 to 6 % more triangles. No errors on the console.
