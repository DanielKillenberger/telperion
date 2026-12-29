# What a fever tree's thorns cost as wood

29 Dec 2026, base 9cb5ea5da, `ci` profile, seed as saved in the file.

The tree is the Studio's umbrella thorn acacia (`apps/studio/maker/starts/umbrella-thorn-acacia.tree.json`) with form rows changed towards a fever tree, at 45 years. It stands 10.3 m tall; a real one of that age is 15 to 20 m. It carries 2,643 m of young twig. A scratch law put a pair of 5 cm thorns at a node, each thorn a run of wood of its own. It was not committed.

"Wood on the card" is computed from the counts: 32 bytes a curve point, 68 a cluster, 32 a run. "Tree in memory" is the nodes with their frames, keys and lengths. Wood triangles are two for each side of each ring.

| Thorns | Runs of wood | Wood on the card | Tree in memory | Wood triangles |
|---|---|---|---|---|
| none | 8,467 | 3.06 MB | 7.97 MB | 1.14 M |
| one node in ten, 4 cm apart | 21,707 | 5.65 MB | 11.46 MB | 1.45 M |
| one node in four, 4 cm apart | 41,639 | 9.56 MB | 16.73 MB | 1.91 M |
| every node, 7 cm apart | 84,073 | 17.88 MB | 27.93 MB | 2.90 M |
| every node, 4 cm apart | 140,483 | 28.93 MB | 42.82 MB | 4.22 M |
| every node, 2 cm apart | 272,747 | 54.86 MB | 77.74 MB | 7.30 M |

The leaves are 14,084 records of 12 bytes, 0.17 MB. The default broadleaf tree at 45 years (9.8 m) goes from 2.08 to 14.31 MB of wood on the card with a pair at every node 4 cm apart.

The distance between a fever tree's nodes is an assumption: no source for it was found. The thorns' length is sourced: pairs, 0.9 to 8.5 cm (flora text on [JSTOR Global Plants](https://plants.jstor.org/compilation/acacia.xanthophloea), read as a search extract, not on the page).
