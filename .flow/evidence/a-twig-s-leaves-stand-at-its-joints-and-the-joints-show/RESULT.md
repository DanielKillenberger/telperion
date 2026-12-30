# Leaves at their joints: what was measured

30 Dec 2026, against master 5715d7ad7. Seed 1 unless said.

| | Silver birch | Oregon white oak | Yoshino cherry |
|---|---|---|---|
| Height, m | 12.34, same | 10.22, same | 7.45, same |
| Leaves | 289,285, same | 31,670, same | 4,864, same |
| Points of wood | 59,877, same | 34,121, same | 57,781, same |

- **Browser engine:** 1,940,972 to 1,948,726 bytes, against master 7000c2a55.
- **Card, eight near trees:** 5.08 to 5.31 ms at full detail, 1.9 % more at a quarter of it. Nothing is added past the tier that draws a scar.
- **Leaves at a joint, of 81 looked at:** beech 81, oak 64, maple 62, birch 52, willow 35 (on master b0f39a472, by the places they were laid at). The rest are over what a joint takes and stand where they stood.
- **A birch cut again in a later year keeps its leaves** on 19 of 24 trees, 19 asked. With the leaves over the cap sent to the next free joint it was 7 of 24, so they stay.
- **The build's time** is in the pull request, taken on a quiet machine.

## The birch at 8 years, seen from 71 m

The outline of the step of 0.28 m groups may lie 2.38 pixels off the full tree's. Read on a graphics card for seeds 0 to 24, worst of eight sides, against master dd7f66232 with the conifers' crowns in both. "Turned" is the full tree beside itself, turned by 0.01 radian:

| | Turned | Step | Added by the step | Over the bar, turned / step |
|---|---|---|---|---|
| Master | 1.64 px | 2.49 px | 0.85 (± 0.07) | 5 / 18 of 25 |
| Joints | 1.61 px | 2.45 px | 0.83 (± 0.05) | 5 / 20 of 25 |

- **Master misses the bar on most birches,** and which one the test draws decides it. The tree it draws passes, at 2.1 pixels on GitHub.
- **The joints change the step's worst side by -0.04 pixels** (± 0.05). The mean of the eight sides is 0.044 higher (± 0.016): small, and perhaps not chance.
- Three quarters of the parts of the outline that lie off are within 1.5 pixels and one in a hundred is past 6: leaves that moved, none that went.

## The sun on a maple's steps

`the_sun_reaches_a_maples_steps_as_the_maple` asked one named maple of 15 years. With the sun beyond the tree its steps take .90 of the maple's own sun, .94 on master. A tenth is allowed, so it was red by a hair. Over seeds 1 to 24, each tree being the mean of its steps:

| | Sun beyond | Sun behind | Worst tree, 1 is the bar | Within the bar |
|---|---|---|---|---|
| Master b0f39a472 | .941 | 1.072 | 1.11 | 21 of 24 |
| Joints | .934 | 1.071 | 1.29 | 21 of 24 |

The mean moves by less than a hundredth. By the owner's word the test asks the mean of the 24 now, within the same tenth; the spec has the numbers of the two faults that turn it red.

## Tests that ask in a new form

- `a_tree_cut_to_its_last_leaf_bears_none` named the last leaf's place in metres. It asks the tree for its lowest leaf now, because leaves moved.
- `the_pose_rows_leave_every_petiole_on_its_twig` measured a leaf's way to the straight line between two nodes. It measures to the bend the wood is drawn as; the bar, one step of the leaf's packing, stayed.
- The test of carried opposite pairs matched mates by their place. Three pairs can share one now, so it finds each leaf's mate by its key; same place and same angle are asked as before.

- `a_leaf_stands_where_its_shoot_has_a_joint_with_room` and the test of opposite pairs read the places leaves were laid at. A leaf is stored up to two steps of its box off since #606. Bars unchanged.

## Weaknesses that stay

- A leaf and its scar do not always stand on the same side of the twig.
- Scars fade by the wood's thickness, not its age, which the drawn pieces do not carry.
- Every year of a shoot is taken as long as the longest one, and no group of rings marks a shoot's own foot.
- Joints closer than about 5 mm can swap their order.
- A saw within a tenth of a millimetre past a twig's own joint: 12 of 97 birches cut so lose or move a leaf, 44 leaves in all.
- On a twig cut within the last three short internodes of a year, the leaves left there are off the drawn joints by less than one internode; the last joint before any cut can go undrawn if it stood in the last 3 mm.
- The cap counts per limb: two limbs whose leaves share a run could fill a joint twice.
