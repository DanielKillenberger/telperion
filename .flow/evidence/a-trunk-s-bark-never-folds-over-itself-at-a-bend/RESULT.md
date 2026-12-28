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
| made English oak | 231 | 361 |
| Telperion | 224 | 844 |
| Laurelin | 99 | 757 |
| Oregon white oak | 71 | 184 |
| made black walnut | 46 | 311 |
| weeping willow | 42 | 132 |
| Scots pine | 40 | 269 |
| European beech | 20 | 60 |
| made western hemlock | 19 | 521 |
| made London plane | 13 | 192 |
| Ordinary | 10 | 122 |
| cherry, made redwood, Japanese maple | under 3 | |
| date palm, Norway spruce, silver birch | 0, the same to the bit | |

Limbs move with the trunk that bears them, and by up to 263 mm on the oak at a bend of their own. A Japanese maple's limb feet move up to 63 mm.

About 11,000 limbs: each foot stands inside its bearer as before, none further from its middle line than 0.75 of its radius.

## Trees that store water

The two kept tests: of 24 high-focus scaffolds 19 keep the bar (12 before) and the mean falls from 1.37 to 1.10; all 12 amphoras keep it, as before.

## Cost (R6)

Growing and surfacing the twelve presets, seed 1, least processor time of five turns: 5,174 ms before, 5,217 ms after, +0.8 %; the most on one tree is +2.9 % (beech). The step works on the rings every surface is made from, so the steps of a growing tree, the processor's mesh, the card's curve, Unreal and three.js take the same trunk.

## Known limit: a cut

The sideways step between the whole tree's middle line and the stump's end, cuts at seven heights, two seeds a preset, against #487 at aebe9714b. 24 of 30 trees are within 3 mm of before. The rest: Laurelin 0.5 to 23 mm, Oregon white oak 1 to 24, Scots pine 1 to 15, made oak 8 to 39 and 67 to 121 (radius 389), Telperion seed 7 185 to 443 at 12.1 m (radius 765).
