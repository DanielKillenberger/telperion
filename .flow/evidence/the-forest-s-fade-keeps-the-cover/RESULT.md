# The forest's fade keeps the cover

Measured 24 Dec 2026 on the leaf-length branch at `8aba60904`, by the test `forest_conifer_distance_coverage_stays_continuous_across_5_to_200_metres`: a Norway spruce shoot at 47 distances from 5 to 200 m, against the full shoot from the same place.

| Lowest cover, 5 to 200 m | Before | Now |
|---|--:|--:|
| Mean over eight sides (the test, floor 0.95) | 0.773 at 16.5 m | 0.958 at 48 m |
| The worst single side of the eight | 0.722 at 16.5 m | 0.873 at 94 m |

- **The mean holds 0.95. The worst single side does not.**
- **What is left does not come from the fade.** From 25 m on no fade runs, and the simplest shape alone covers 0.96 as the mean and 0.87 from its worst side.
- **Inside a fade the shoot now covers a little more than the full one,** at most 1.17 at 5 m. Before it was at most 1.04.
- "Before" was read with the old samples of the test, twelve across a pixel. At 16 m the new ones read nearly the same.

Tried for the sizes in a fade, as a power of `cos` and `sin`:

| Power | Lowest mean | Highest mean |
|--:|--:|--:|
| 1 (before) | 0.77 | 1.04 |
| 0.6 | 0.931 | 1.118 |
| 0.5 (taken) | 0.958 | 1.167 |
| 0.45 | 0.958 | 1.192 |
| 0.4 | 0.958 | 1.217 |

## With distant crowns and the needle light merged in

The same test, 24 Dec 2026, on top of #357, #350 and the needle light. The distant shapes now hide as much sky as the full shoot does (#357), and one middle step of the pine is gone (the needle light); the fade itself is as above.

| Cover of the full shoot, 5 to 200 m | Fade alone (above) | All together |
|---|--:|--:|
| Lowest mean over eight sides | 0.958 | 0.974 at 14 m |
| Highest mean, inside a fade | 1.167 | 1.196 at 5 m |
| Worst single side | 0.873 | 0.903 at 14 m |

From 25 m on the simplest shape covers 1.03 as the mean and 0.94 from its worst side.

**What these figures are not.** They are the cover of one shoot's simpler shapes beside the same shoot in full detail, not of a tree in a forest. At 100 m the forest leaves most shoots out and draws a 30-year-old Norway spruce at about 0.77 of its full detail with this stack, 0.81 to 0.82 on master (estimated from pictures, 25 Dec 2026). The open spec `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` is there to cure that. The owner approved the merge on those pictures on 25 Dec 2026; the test keeps judging by the mean of eight sides.
