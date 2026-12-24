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
