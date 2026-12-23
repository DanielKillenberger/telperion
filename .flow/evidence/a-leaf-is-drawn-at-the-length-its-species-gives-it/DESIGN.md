# Why leaves are drawn short, and what to do about it

23 Dec 2026, on master d343744ea. A recommendation for the host, not an approved design. Nothing in the generator is changed; the trial code is on the local branch `trial/leaf-length`, its scripts and the stills are in `raw/` on the build machine.

Every number comes from growing 181 trees: 170 library species from `species/two-hundred` at 6c0fb53d4 that carry leaves on twigs, and 11 of the 12 presets. Palms and trees drawn before their leaves open are not in it.

"Length" is a typical leaf's length along its midrib over `element.length`, with the spring scale taken out. 1.00 is right.

## The cause

The spec's cause is proven for one of the three test species and refuted for two.

| Tree | Metric says | Really | Why |
|---|--:|--:|---|
| Japanese black pine | 0.28 | 1.07 | The metric is wrong. It measures how far the first leaf reaches along the shoot, and this needle stands 74 degrees off it. |
| Flowering dogwood | 0.19 | 0.92 | Drawn on a spring day: young leaves at 0.34 of full size, on purpose. The metric takes off the rest. |
| Sagebrush | 0.05 | 0.07 | The spec's cause. The leafy shoot is 10.8 cm long and the middle piece of twig 0.9 cm. |

129 of the 181 trees are under 0.75 by the metric. Of those, 48 are at 0.9 or more, 43 between 0.75 and 0.9, and 38 are really under 0.75. One more, just over 0.75 by the metric, is under it too. By their largest cause those 39 are:

| Trees | Cause | Examples |
|--:|---|---|
| 26 | The twig is shorter than the shoot | sagebrush, creosote bush, sage, thyme, box, both mountain pines |
| 5 | One twig gets several shoots, and each is shrunk to make room | dawn redwood 0.37, Italian cypress, heather |
| 6 | `apicalTuft` shrinks leaves at free tips by up to 55 % | oleander, strawberry tree, laurel |
| 2 | Not a fault: the first leaflet of a hand is a small one | two *Ceiba* |

Two small errors sit on top. Shoots of two leaves draw both at 0.88 (beech and others). Needle shoots carry a fixed 1.10 to 1.20.

## The model's leaf area cannot be the target

The model gives some shrubs far more leaf than a plant can hold: 53 m2 per m2 of ground under the crown for sage, 27 for box, 18 for sagebrush. The median of all trees is 4.4. The shrinking has been hiding this. R4 as written would turn those shrubs into solid balls.

## Ways to keep the length

Trial runs, one seed each.

| Way | Sagebrush length | Leaf per ground | Verdict |
|---|--:|--:|---|
| Today | 0.07 | 1.1 | |
| No limit, shoots hang over | 0.77 | 12.2 | 10 cm shoots on 1 cm twigs float; breaks R5 |
| Single leaves at the model's area | 0.94 | 15.2 | A ball; 144,335 placements |
| Fewer leaves on a short twig | 0.98 | 5.1 | Works for broad leaves |
| A few meshes of different length | not run | | Same picture as the row above, but about 20 renderer files, the C interface and Unreal must learn it |

For needle shoots, too many to place one by one, two rules did it: a twig takes only as many shoots as fit at full size, and a species with short twigs gets a shorter shoot.

Today to trial, with the working rules together:

| Tree | Length | Leaf area m2 | Placements | Triangles, million | Build ms |
|---|---|---|---|---|---|
| Black pine | 1.07 to 1.11 | 225 to 213 | 18,067 to 15,874 | 80 to 71 | 340 to 336 |
| Dogwood | 0.92 to 0.96 | 5.8 to 5.8 | 6,872 to 34,352 | 0.8 to 0.8 | 654 to 667 |
| Sagebrush | 0.07 to 0.98 | 3.6 to 15.9 | 30,586 to 41,655 | 21 to 6 | 479 to 476 |
| Scots pine, preset | 1.10 to 1.11 | 143 to 114 | 24,095 to 18,405 | 82 to 63 | 645 to 681 |
| Ordinary, preset | 0.85 to 0.84 | 123 to 110 | 19,588 to 34,708 | 1.3 to 1.1 | 98 to 102 |
| Dawn redwood | 0.37 to 1.08 | 81 to 185 | 2,464,569 to 752,932 | 690 to 211 | 5,671 to 4,416 |
| Dwarf mountain pine | 0.27 to 1.12 | 3.9 to 13.3 | 2,896 to 3,785 | 36 to 19 | 95 to 119 |
| Box | 0.25 to 1.04 | 14 to 49 | 17,204 to 41,714 | 22 to 11 | 98 to 102 |

With the two small errors also corrected, in a rough way, over all 181 trees:

- 173 are at 0.9 or more. 37 are over 1.1, nearly all needle shoots, because the fixed 1.10 to 1.20 was still in.
- Triangles fall 32 %, placements rise 11 %. Silver birch, the worst preset, goes from 40,525 to 201,480 placements and from 194 to 251 ms.

## What needs refitting

- **Presets: none by the numbers.** Leaf area of the 11 moves by 10 % at most (ordinary, minus 10 %). I drew ordinary, beech and Scots pine, and they look the same. The other eight are not drawn yet.
- **Library: about 25 to look at,** those with over 1.5 times today's leaf area, 7 of them over 3 times. Sage, gardenia, box and heather end at 13 to 27 m2 per m2 of ground and will need less leaf in their rows.

## Recommendation

1. Correct the metric first; it decides which species get refused. The species builder does this in its own pull request, and this spec uses that measure.
2. One rule: wood limits how many leaves a twig carries, never their size. Broad leaves are placed one by one, needle shoots only where they fit whole.
3. The shorter needle shoot comes from the species' parameters, so trees of one species keep sharing a mesh. The trial took it from the grown twigs; the formula is still to be found.
4. Centre the 0.88 and the 1.10 to 1.20 on 1.
5. Change R4 to: leaf area is what the wood carries at full leaf size, stated before and after.
6. Keep `apicalTuft`, which promises smaller leaves at the tip, but judge each leaf by its own place.

## Not known

- Cost in the browser and in forests of five times the placements on trees like birch.
- Whether growth from year to year shows jumps; the trial cuts leaves off at a hard edge, and R3 needs a smooth one.
- Memory was not measured.
- Real leaf area per ground of 1 to 8 is general knowledge, not looked up per species.
