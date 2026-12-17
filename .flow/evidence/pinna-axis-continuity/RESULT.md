# Pinna axis continuity

Independent visual review of `7c974eadd` vetoed the original fern study and the absence of a dormant palmate comparison. The original palmate comparison changed the continuation from omitted to one.

## Reproduction

Checked each native 1024² image for any entirely background-coloured row between its first and last occupied row. Compared all 1,024 8-bit RGB pixels on each row to its leftmost pixel, with no colour tolerance. The spare margins make this pixel a background sample. Preserved originals under `../bipinnate-secondary-rachises/raw/veto-v1/`. The scan found the following counts of blank rows.

| Frame | Blank rows |
|---|---:|
| 15, seeds 1 / 7 | 77 / 77 |
| 15z, seeds 1 / 7 | 33 / 33 |
| mirrored 0° / 115° / 245° | 34 / 63 / 62 |
| toothed 0 / .5 / 1 | 2 / 4 / 81 |
| 15z half | 2 |
| Original 15 and 15z before, both seeds | 0 |

The top of 15 loses rows 68–80, 95–107, 122–134, 149–160, 176–187 and 202–206. The basal stalk loses rows 903–911. In the dormant high-fullness control an additional check found both rows 886–887 to be entirely #ABB1B9.

The standalone test on the unchanged geometry failed with `fern width=0.032, d=0.001, t=0, half-width=-0`. It intersects triangle edges at 513 cross-sections per study and share, without counting the reach of the pinnules.
