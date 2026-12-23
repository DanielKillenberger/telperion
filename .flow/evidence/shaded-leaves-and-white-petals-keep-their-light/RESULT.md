# Result

Paused on 23 December 2026 at the owner's request, because the desktop was overloaded. The change is complete; its gate, review and pull request are not started.

## Measured on the RTX 3080, 23 December 2026

The shader change was run on master `2f41a9150`, before the branch moved to `8455403a0`. It has not been run since.

| Test | Before | With the change |
|---|---|---|
| `lobe_shade` | fails | passes |
| `petal_white` | fails | passes; petals RGB 212, 214, 205 from the front and 199, 202, 192 from behind |
| `canopy_terms` | passes | passes |
| `organ_coverage` | passes | passes |

Whole-tree stills at 900 px, seed 1: the mean of each channel moves by less than 1 of 255 on the beech, oak and spruce, less than 0.1 on the birch, and the cherry in bloom is identical.

## Next

1. Run `lobe_shade`, `petal_white` and `canopy_terms` on this head.
2. Run the local gate, get the review, open the pull request.
3. Then the gate in parts (branch `the-gate-takes-the-card-in-turns`), then the cover of distant crowns (branch `distant-crowns-keep-their-cover`).
