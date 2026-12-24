# Result

## Measured on the RTX 3080, 23 December 2026

Run on this branch over master `4e5777318` (with #338, #339 and #341), at `9fda13a3f`. The petal readings are from the run over `e93f49005`.

| Test | Before | With the change |
|---|---|---|
| `lobe_shade` | fails | passes |
| `petal_white` | fails | passes; petals RGB 212, 214, 205 from the front and 199, 202, 192 from behind |
| `canopy_terms` | passes | passes |
| `organ_coverage`, `bloom_light` | pass | pass |

Whole-tree stills at 900 px, seed 1: the mean of each channel moves by less than 1 of 255 on the beech, oak and spruce, less than 0.1 on the birch, and the cherry in bloom is identical.

The stills were drawn on master `2f41a9150`, before the branch moved.

**Fruit does not change.** The review found that the first version tinted ripe fruit with its flower's petal colour. A cherry in full fruit with a light wrap of 0.3 was drawn at 900 px by master, by that version and by this one: 157,548 of 810,000 pixels moved with the first version, and 18 with this one. Those 18 were not traced; a few of the tree's organs are not fruit yet.

## Studio and three.js

#338 moved the crown's light into one file that the Studio, the forest and three.js share, so the fix sits there.

- **Petals agree.** A three.js petal had the same green tint. White petals in grey shade returned 0.580, 0.599, 0.526 before and 0.572, 0.572, 0.572 now. `tests/browser/three-light.mjs` checks this in CI and is red with the old maths.
- **One difference stays.** three.js does not know how deep a leaf sits in its own cluster, before or after this change, so it does not darken inner leaves for it. In the Studio that darkening moves a whole tree's mean colour by less than 1 of 255.

## Gate

| Run | Commit | Result |
|---|---|---|
| Local gate, card hidden | `9fda13a3f` | green, 1,615 tests passed |
| `lobe_shade`, `petal_white`, `canopy_terms`, `organ_coverage`, `bloom_light` on the card | `9fda13a3f` | 18 of 18 passed |
| All tests that draw, on the card, in eighths | `499905330`, before master was merged | 590 of 593 passed |

The three that did not pass: `thinning` and `prefix_lod` (distant crowns, a pull request of their own), and `telperion-tune`'s `eval_diff_and_sweep`, which ran into its 120 s limit on a busy desktop. Alone, at `9fda13a3f`, it passed in 20 s. All drawing tests were not run again after the merge.
