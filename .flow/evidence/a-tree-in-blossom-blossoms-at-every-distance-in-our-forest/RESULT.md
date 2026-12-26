# A tree in blossom blossoms at every distance in our forest

Measured 26 Dec 2026 on an RTX 3080, against master `f20519a17`. The trees are Studio's Sargent cherry (7.6 m) and the
Yoshino preset, in full blossom, without wind.

## Cover (R1): the 5 % is missed, by twigs

A far tree's share of the sky it hides, for that of the same tree with every petal in its finest mesh and every twig
("full detail"), at 1920x1080. The sun behind and ahead give the same.

| | 25 m | 50 m | 100 m | 200 m |
|---|--:|--:|--:|--:|
| Sargent, before the change | 0.10 | 0.07 | 0.14 | 0.16 |
| Sargent, now | 1.01 | 1.06 | 1.07 | 1.07 |
| Yoshino, before the change | 0.95 | 0.59 | 0.56 | 0.35 |
| Yoshino, now | 1.01 | 1.04 | 1.06 | 1.06 |
| Sargent now, for the tree on a picture four times larger | 1.16 to 1.17 | 0.99 | 0.97 to 0.98 | 0.95 to 0.96 |
| Yoshino now, for the same | 1.09 to 1.10 | 0.98 to 0.99 | 0.96 to 0.97 | 0.95 to 0.96 |

The "before" rows were taken before master's straight-trunk law (#388), the others after it.

Petals alone are within about 2.5 %. The rest is twigs: the groups stand for them, as the leaves' groups do, while the full
tree stops drawing a twig thinner than a pixel. On the larger picture the twigs are there and the far tree is the thinner one.
At 25 m it is
the other way round for the full tree too: its twigs are drawn a pixel wide, so it covers 1.08 to 1.15 of the larger picture
itself, and the second bound is not asked there. The host accepted 0.95 to 1.08 and 0.93 to 1.02 as the test's bounds.

A flower's main stalk is not drawn far off. In full blossom at 25 m that changes cover by 0.000. A 12-year Sargent's stalks
make most of what its flowers cover in bud (0.16 of 0.17 m2) and about half at the last petals (0.4 of 0.7 m2), beside 4.4 m2
in full blossom.

## Colour (R2)

The mean colour of a far crown for that of full detail, least and most of the three channels, both trees and both suns:

| 25 m | 50 m | 100 m | 200 m |
|--:|--:|--:|--:|
| 1.83 to 2.08 | 1.09 to 1.11 | 0.99 to 1.06 | 0.97 to 1.08, one green 1.17 |

- **25 m, and 50 m in part: twigs.** The full tree's twigs darken and shade its crown; a far tree's are not drawn. The same
  holds for leaves (a birch without a near place: 1.45 to 2.2 at 25 m). It belongs to
  `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.
- **200 m, the Sargent against the sun, green 1.17: haze.** The flowers of a tree *with* a near place are drawn without the
  forest's haze, which begins at 60 m; everything else has it. With the haze taken off the far flowers for a trial, every
  channel at 100 and 200 m came within 1 % of full detail. The near flowers are the ones at fault, before this change too.
  Not mended here.
- A near crown is 10 to 13 % darker than before, because its petals now shade it. See `near-tree.jpg`.

## Season and the way there (R3)

A 12-year Sargent's flowers and fruit by themselves (no wood, leaves or stalks), far for full:

| | Of the full blossom | Cover 50 / 100 m | Colour |
|---|--:|--:|--:|
| Full blossom | 1.00 | 1.00 / 0.95 | 0.97 to 1.03 |
| In bud | under 0.01 | 0.20 / 0.11 | too few to tell |
| Dropping petals | 0.63 | 1.03 / 1.04 | 0.97 to 1.03 |
| Last petals | 0.08 | 0.62 / 0.37 | 0.99 to 1.04 |
| Fruit | 1.00 | 1.00 / 0.98 | red and green 1.05 to 1.24 |

Buds and the last petals are lost in part, a few hundredths of what the tree covers in blossom. A near fruit is darker than
a far one because its coarser meshes spread the shade of the pit at its stalk.

A slow walk, 1.2 m a second, `walk.jpg`:

- **With the landscape page's settings** (near from 220 pixels) the cherry goes over between about 57 and 51 m. No jump is
  seen; its red falls 5 % on those 6 m.
- **With the library's default** (580 pixels) it goes over at about 20 m and **visibly dims**, by 38 % between 21 and 20 m,
  with the sun behind and ahead. Its twigs appear and shade it. R3 is not met there. Before, it went from a bare stick to
  full blossom at that place.

Linear red, green and blue of the crown at the library's default:

| | 21 m | 20 m |
|---|---|---|
| Sun behind | 0.576 0.373 0.444 | 0.355 0.226 0.269 |
| Sun ahead | 0.446 0.268 0.365 | 0.269 0.162 0.221 |

A streamed tree may hold a near place and not be drawn near yet. The review found that it lost its flowers then (cover 0.69 at
30 m); it is 1.07 now, and tested.

## Cost and memory (R5)

A forest without flowers: the 1,024-tree flight of `forest_thousand` draws the same trees, draws and leaves in each of its five
views, holds the same memory (1,629 and 1,939 MB), and takes 22.61 ms before and 22.59 ms after at its first view, 27.23 and
27.13 ms at its last. `cost_tests.rs` keeps its ceilings.

200 Sargent cherries, four different ones, 10 m apart, 2560x1440, the card alone, median of 160 frames, two runs that agree
within 0.15 ms:

| Card time a frame, ms | Before | Now | Of it shadows |
|---|--:|--:|--:|
| Among them, still | 4.9 | 11.7 | cached |
| Among them, moving, in wind | 7.9 | 18.2 | 0.3, now 3.4 |
| From 60 m up, still | 1.6 | 8.3 | cached |
| From 60 m up, moving, in wind | 2.8 | 10.7 | 0.1, now 1.1 |
| From 160 m, still | 1.3 | 6.0 | cached |
| From 160 m, moving, in wind | 2.4 | 7.5 | 0 |

The "before" is a stand of bare sticks. The flowers' groups are the rest: 440,000 to 920,000 more of them a frame, about 2,200
a tree from 160 m. They take 0.8 MB a tree, 158 MB for the 200 (517 MB before, 674 now).

16 near cherries: the shadow pass takes 0.65 ms where it took 0.23, in wind and moving, since petals now cast shadows. The
whole frame goes from 12.8 to 13.4 ms, and by 12 MB.

## The live page (R6)

MergeFoundry's browser has no WebGPU adapter (`requestAdapter` gives none), so the page ran headless.

- `npm run test:landscape` passes: no page error, 256 trees grown live, frames of 16.7 ms at the median and 16.8 at the most in
  the moving tour.
- The valley has no species that flowers. With a Sargent cherry sent to each of its sixteen clearings (`valley.jpg`), grown and
  packed by the page's workers, the cherries are pink from the first aerial view to the creek and in the water's mirror, over
  one whole flight. The page threw no error; the 404s in its log are the faces' pictures that this trial did not serve.

## Pictures

- `one-tree-sun-behind.jpg`, `one-tree-sun-ahead.jpg`: one tree at 25, 50, 100 and 200 m, today, new and full detail.
- `stand-sun-behind.jpg`, `stand-sun-ahead.jpg`: a stand at the same distances.
- `near-tree.jpg`: near blossom at 5 and 10 m, before and after.
- `walk.jpg`: the slow walk, sun behind and ahead.
- `valley.jpg`: the landscape page with cherries.

They were taken before the review. Its fixes change no colour or cover of these trees (the tests give the same figures), only
which flower is a shade lighter.
