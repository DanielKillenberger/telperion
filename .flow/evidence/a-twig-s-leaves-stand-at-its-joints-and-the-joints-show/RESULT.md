# Leaves at their joints: what was measured

30 Dec 2026, against master 5715d7ad7. Seed 1 unless said.

| | Silver birch | Oregon white oak | Yoshino cherry |
|---|---|---|---|
| Height, m | 12.34, same | 10.22, same | 7.45, same |
| Leaves | 289,285, same | 31,670, same | 4,864, same |
| Points of wood | 59,877, same | 34,121, same | 57,781, same |

- **Browser engine:** 1,940,972 to 1,948,726 bytes, against master 7000c2a55.
- **Card, eight near trees:** 5.08 to 5.31 ms at full detail, 1.9 % more at a quarter of it. Nothing is added past the tier that draws a scar.
- **Leaves at a joint, of 81 looked at:** beech 79, oak 60, maple 58, birch 44, willow 30. The rest are over what a joint takes and stand where they stood.
- **A birch cut again in a later year keeps its leaves** on 19 of 24 trees, 19 asked. With the leaves over the cap sent to the next free joint it was 7 of 24, so they stay.
- **The build's time** is in the pull request, taken on a quiet machine.

## The birch at 8 years, seen from 71 m

GitHub's `three birch` is red: the step of 0.28 m groups has its outline 2.5 pixels off the full tree's, 2.38 allowed; master reads 2.1. Read on a graphics card for 25 trees, seeds 0 to 24, of which 13 to 24 were fixed before any was drawn:

| | Master | Joints |
|---|---|---|
| Trees whose outline misses the bar | 18 of 25 | the same 18 and the shipped one |
| Worst of eight sides, mean of the trees | 2.41 px | 2.49 px |
| Mean of eight sides, mean of the trees | 1.96 px | 2.01 px |

- **The test was past its bar on most birches before the joints.** Master's trees run from 1.66 to 3.26 pixels, and which of them the test draws decides it. On the card the shipped tree fails on master too, by its top, 4 pixels off for 3.
- **The joints add 0.05 pixels to the mean of the eight sides,** standard error 0.02, higher on 17 of 25: small, and perhaps not chance. On the twelve fresh trees it is 0.04 with an error of 0.025, and the worst side, which the test asks, 0.03 with an error of 0.06.
- One tree changes by 0.2 pixels either way when its leaves move (standard deviation), as the shipped one did. Test, seed and bar are as they were.

## Tests that ask in a new form

- `a_tree_cut_to_its_last_leaf_bears_none` named the last leaf's place in metres. It asks the tree for its lowest leaf now, because leaves moved.
- `the_pose_rows_leave_every_petiole_on_its_twig` measured a leaf's way to the straight line between two nodes. It measures to the bend the wood is drawn as; the bar, one step of the leaf's packing, stayed.
- The test of carried opposite pairs matched mates by their place. Three pairs can share one now, so it finds each leaf's mate by its key; same place and same angle are asked as before.

## Weaknesses that stay

- A leaf and its scar do not always stand on the same side of the twig.
- Scars fade by the wood's thickness, not its age, which the drawn pieces do not carry.
- Every year of a shoot is taken as long as the longest one, and no group of rings marks a shoot's own foot.
- Joints closer than about 5 mm can swap their order.
- On a twig cut within the last three short internodes of a year, the leaves left there are off the drawn joints by less than one internode; the last joint before any cut can go undrawn if it stood in the last 3 mm.
- The cap counts per limb: two limbs whose leaves share a run could fill a joint twice.
