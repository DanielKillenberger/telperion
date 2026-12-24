# Result: a flower stalk forks into smaller stalks

`/bloom/stalkBranching` (share, 0 to 1, 0 by default) lets the side buds of a flower cluster grow from each other's stalks. A bud weaker than the row leaves the axis for the stalk of its nearest stronger neighbour, where its own stalk still heads outwards; otherwise it takes the next neighbour or stays on the axis. The flowers of one stalk draw together. The number of flowers does not change.

## R1, R2: forks by degree

60 clusters of 60 flowers, read back from the packed flowers (`fork_tests.rs`):

| branching | flowers | on the axis | forks |
| --- | --- | --- | --- |
| 0 | 3,600 | 3,600 | 0 |
| 0.1 | 3,600 | 3,214 | 386 |
| 0.25 | 3,600 | 2,601 | 999 |
| 0.5 | 3,600 | 1,657 | 1,943 |
| 0.75 | 3,600 | 702 | 2,898 |
| 1 | 3,600 | 374 | 3,226 |

No stalk's foot is farther than 0.2 mm from what bears it, and none turns more than 38° from its way outwards. No library species sets the row.

## R3: pictures

- `cluster-close.jpg`: a cluster beside a rowan, then the same cluster from behind before and after.
- `whole-tree.jpg`: the tree before and after.

The tree is the evidence's cherry at 15 years, seed 1, with 250 flowers a cluster of a rowan's size. Photograph: "Sorbus aucuparia inflorescence kz.jpg" by Kenraiz, CC BY-SA 4.0, https://commons.wikimedia.org/wiki/File:Sorbus_aucuparia_inflorescence_kz.jpg. Flower size and count: Raspé et al. 2000, https://besjournals.onlinelibrary.wiley.com/doi/10.1046/j.1365-2745.2000.00502.x (8 to 10 mm, about 250 a cluster).

Thickness was left out as agreed: a stalk that bears others is as thin as one that does not.

## R4: joints and cost

- Studio and the core: tests hold the joints at rest, under fruit, in wind and where a bearer's own flower is still shut. A cluster is kept or dropped whole at every detail step.
- three.js: forks drawn at rest and in full wind, looked at live.
- Unreal: the code is changed and its packed stalk rows are tested; it has not been drawn. `M_TelperionDefaultFoliage` must be recooked.
- GLB: exported flowers have never had stalks, forked or not. `flower-stalks-in-exported-models.md` is the draft spec.

Studio in Chrome on an M3 Max, 262,000 flowers, forking 0 against 0.85. All cases ran at 60 fps without console errors.

| graphics time, median | before | after |
| --- | --- | --- |
| whole tree, still air | 3.6 ms | 4.8 ms |
| whole tree, wind 0.6 | 3.5 ms | 5.8 ms |
| near, still air | 16.6 ms | 17.0 ms |
| near, wind 0.6 | 11.0 ms | 13.3 ms |

These times were taken before the flowers of a group drew together; the number of stalks and triangles is the same. Triangles 186.6 M to 189.6 M. Growing the tree: 2.74 s to 2.82 s of processor time, 148 MB both.

## R5: the number of flowers

The limit of 64 rested on the shader: a flower looks for its cluster's axis at most 65 places on (`unit.wgsl`). The axis is now repeated every 64 flowers, so the search stays short and a cluster holds any number. Spacing the flowers of a cluster of 250 costs 2.2 ms, forking them 0.13 ms.
