# Result

## Measured on the RTX 3080, 23 December 2026

Run on this branch over master `e93f49005`, before #341 came in.

| Test | Before | With the change |
|---|---|---|
| `lobe_shade` | fails | passes |
| `petal_white` | fails | passes; petals RGB 212, 214, 205 from the front and 199, 202, 192 from behind |
| `canopy_terms` | passes | passes |
| `organ_coverage`, `bloom_light` | pass | pass |

Whole-tree stills at 900 px, seed 1: the mean of each channel moves by less than 1 of 255 on the beech, oak and spruce, less than 0.1 on the birch, and the cherry in bloom is identical.

The stills were drawn on master `2f41a9150`, before the branch moved.

**Fruit does not change.** The review found that the first version tinted ripe fruit with its flower's petal colour. A cherry in full fruit with a light wrap of 0.3 was drawn at 900 px by master, by that version and by this one: 157,548 of 810,000 pixels moved with the first version, and 18 with this one. Those 18 were not traced; a few of the tree's organs are not fruit yet.
