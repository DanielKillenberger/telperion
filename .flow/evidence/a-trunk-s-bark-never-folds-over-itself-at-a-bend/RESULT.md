# A trunk's bark never folds over itself at a bend: what was measured

28 Dec 2026. "Before" is #487 at 8b6dbf2f5, "after" this branch. Seeds 1 to 4 where none is named.

## Folds (R1, R2)

How far a ring lies behind the one before it, at 64 points round it, on stout wood (over 5 cm in radius) above the ground.

| tree | before | after |
|---|---|---|
| made English oak, seeds 1-4 | 4 of 4 fold: 33, 13, 71 and 118 mm | none |
| made London plane, seeds 1-12 | 6 of 12 fold, by up to 65 mm | none |
| Laurelin, seed 7 | 20 mm | none |
| the twelve presets, seeds 1-4 | none | none |
| made hemlock, walnut, redwood, seeds 1-4 | none | none |

`crates/telperion-core/tests/bark_folds.rs` holds the first four lines, trunks and limbs, at 2 mm. It is red before on the oak, the plane and Laurelin. It also holds that the inner side of the oak's trunk keeps half of each piece's length, which catches the level edge that is left where nothing folds.

## By degree (R5)

A jog of 15 mm in a straight stem stays whole up to 35 mm in radius and then fades, by at most 0.6 mm for each 0.1 mm of radius, to under a quarter at 0.5 m (`a_jog_fades_as_the_stem_thickens`). No row and no species branch was added.

## How far wood moves (R4)

The furthest a ring of a trunk moves, mm, and that trunk's radius there; seeds 1 to 4.

| tree | trunk | radius |
|---|---|---|
| made English oak | 232 | 361 |
| Telperion | 224 | 844 |
| Laurelin | 100 | 757 |
| Oregon white oak | 73 | 184 |
| made black walnut | 46 | 311 |
| weeping willow | 43 | 132 |
| Scots pine | 40 | 269 |
| European beech | 20 | 60 |
| made western hemlock | 19 | 521 |
| made London plane | 13 | 192 |
| Ordinary | 10 | 122 |
| cherry, made redwood, Japanese maple | under 5 | |
| date palm, Norway spruce, silver birch | 0, the same to the bit | |

Limbs move with the trunk that bears them, and by up to 264 mm on the oak at a bend of their own. A Japanese maple's limb feet move up to 63 mm.

About 11,000 limbs: each foot stands inside its bearer as before, none further from its middle line than 0.75 of its radius.

## Looks (R3, R4)

Drawn before and after from one camera, without leaves, and looked at: the bends of the English oak, London plane, Laurelin, western hemlock, black walnut and Scots pine, whole trees of the five that move most and of the oak's seed 2, and three trees that store water.

- English oak: the level rings round its foot are gone and the bark runs through. [Before and after](oak-before-after.jpg). From 1.1 m a few short torn marks are left in the bark's pattern.
- London plane, hemlock, walnut, pine: no edge, the same bark.
- Whole trees: every trunk keeps its lean and its larger bends; the kinks in Laurelin's, Telperion's and the Oregon oak's are softer.
- Trees that store water: no difference seen.
- Host, 28 Dec 2026: accepted.

The pictures were drawn before the first review's fixes, which move trunks by under 2 mm and single limbs by up to 110 mm (the oak's seed 1, not in the pictures).

## Trees that store water

The two kept tests: of 24 high-focus scaffolds 19 keep the bar (12 before) and the mean falls from 1.37 to 1.10; all 12 amphoras keep it, as before.

## Cost (R6)

Growing and surfacing the twelve presets, seed 1, least processor time of five turns, the two versions by turns: 5,722 ms before and 5,727 after, +0.1 %; an earlier run on the first version gave +0.8 %. Single trees lie between -4.6 and +2.2 %, which is the measure's own noise (a tree that is the same to the bit moves by 1.8 %). The step works on the rings every surface is made from, so the steps of a growing tree, the processor's mesh, the card's curve, Unreal and three.js take the same trunk. That is read from the code; Unreal and three.js were not drawn for it.

## Known limit: a cut

The sideways step between the whole tree's middle line and the stump's end, cuts at seven heights, two seeds a preset, against #487 at aebe9714b. 24 of 30 trees are within 3 mm of before. The rest: Laurelin 0.5 to 23 mm, Oregon white oak 1 to 24, Scots pine 1 to 15, made oak 8 to 39 and 67 to 121 (radius 389), Telperion seed 7 185 to 443 at 12.1 m (radius 765). `a-cut-limb-keeps-its-width` mends it.

## Open: the collar of the oak's big limb

![The collar, brightened](collar.jpg)

On the made oak, seed 4, a big mossy limb leaves the trunk about 1.4 m up and rises steeply. The collar that should ease it into the trunk is drawn down along the trunk as a narrow, stretched wedge, its bark smeared lengthwise, and beside the limb it ends at the top in a flat, open edge, like a cut board. It looks the same before and after this change and no ring there lies behind another, so its cause is in how a limb's foot is joined to the trunk; which step does it was not looked for.

From 1.1 m a few short torn marks also stand in the oak's bark about 1 m up, where the pattern above and below the old bend meets. Their cause was not looked for either.
