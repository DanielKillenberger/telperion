# Leaves at their joints: what was measured

30 Dec 2026, against master 5715d7ad7. Seed 1 unless said.

| | Silver birch | Oregon white oak | Yoshino cherry |
|---|---|---|---|
| Height, m | 12.34, same | 10.22, same | 7.45, same |
| Leaves | 289,285, same | 31,670, same | 4,864, same |
| Points of wood | 59,877, same | 34,121, same | 57,781, same |

- **Browser engine:** 1,940,913 to 1,948,539 bytes.
- **Card, eight near trees:** 5.08 to 5.31 ms at full detail, 1.9 % more at a quarter of it. Nothing is added past the tier that draws a scar.
- **Leaves at a joint, of 81 looked at:** beech 79, oak 60, maple 58, birch 44, willow 30. The rest are over what a joint takes and stand where they stood.
- **A birch cut again in a later year keeps its leaves** on 19 of 24 trees, 19 asked. With the leaves over the cap sent to the next free joint it was 7 of 24, so they stay.
- **The build's time** is in the pull request, taken on a quiet machine.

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
