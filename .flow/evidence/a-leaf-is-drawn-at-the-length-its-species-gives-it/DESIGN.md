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

## The host's answer, 23 Dec 2026

- Build it. R4 becomes "leaf area is what the twigs carry at full leaf size". The light and sugar of growth keep today's numbers, so no skeleton changes. Trees whose drawn and modelled area differ by more than 1.5 times are listed for the species builder.
- A shoot that fits its piece of twig whole stays one placement. Only on a shorter piece are its leaves placed one by one, at the same places and turns. Preset placements may rise by about 25 %.
- `apicalTuft` stays, as an intended exception. The 0.88 and the 1.10 to 1.20 are centred on 1.
- The shorter needle shoot comes from the species' parameters. A leaf at the edge grows in by size, so none pops.

## A smaller fix, tried after the page was sent

One leaf mesh per species as today, but with the number of leaves the species' typical piece of twig holds, 1 to 5, and fewer leaves in all. For needles a shorter shoot, and no more shoots on a piece than fit. Grown on 180 trees with the repaired measure, spring scale taken out, `apicalTuft` kept:

| | Today | Small fix |
|---|--:|--:|
| Trees under 0.75 of the set length | 38 | 10 |
| Trees under 0.5 | 17 | 1 |
| Trees under 0.25 | 6 | 0 |
| Placements, million | 14.4 | 12.1 |
| Triangles, million | 66,802 | 62,092 |

| Worst six | Length | Leaf area | Leaf per ground |
|---|---|--:|---|
| Sagebrush | 0.06 to 0.90 | x1.58 | 1.1 to 1.8 |
| Azalea | 0.13 to 0.92 | x3.06 | 0.8 to 2.4 |
| Creosote bush | 0.14 to 0.93 | x1.55 | 1.2 to 1.8 |
| Sage | 0.16 to 0.93 | x2.09 | 5.0 to 8.4 |
| Thyme | 0.16 to 0.92 | x2.33 | 1.3 to 2.5 |
| Manzanita | 0.22 to 0.98 | x2.33 | 1.1 to 2.5 |

- **Presets: the 11 with leafy twigs come out byte-identical.** The date palm carries fronds and does not run this code; it was not compared. Centring the 0.88 and the 1.10 to 1.20 would then change beech, maple, laurelin, ordinary and Yoshino cherry, and the two conifers.
- 68 of 169 library species change, 14 of them to over 1.5 times today's leaf area.
- Stills looked at for the six above, box and dawn redwood: the shrubs read as leafy plants. Box (4.4 to 10.2 m2 per m2) is too dense, with leaves in comb-like rows, and thyme is heavy for its size; both need less leaf in their rows.
- **What it does not do:** a piece shorter than the species' typical one still shrinks its leaves. In the presets that is up to 26 % of the shoots (willow), 23 % (ordinary), as today.
- **Not solved:** the needle rule also thins trees whose length was right: yew to 0.46 of its leaf area, *Abies lasiocarpa* 0.57, Douglas fir 0.62, *Tsuga* 0.65.

## What the mixed way costs

A tree has one leaf mesh today (`Foliage { element, instances }` in `mesh.rs`), in the renderer, the C interface, Unreal, Wasm and the exports. Whole shoots beside single leaves need a second one in each. The flowers are such a second mesh, and 49 files name them.

Placements if every shoot that is too long were split into all its leaves, an upper bound because short pieces hold fewer:

| Preset | Too long | Placements, at most |
|---|--:|--:|
| Oregon white oak, telperion, Yoshino cherry | 0 % | x1.00 |
| Laurelin | 9 % | x1.09 |
| Silver birch | 3 % | x1.11 |
| European beech | 12 % | x1.12 |
| Japanese maple | 17 % | x1.17 |
| Ordinary | 23 % | x1.23 |
| Weeping willow | 26 % | x2.06 |

## Not known

- Cost in the browser and in forests of five times the placements on trees like birch.
- Whether growth from year to year shows jumps; the trial cuts leaves off at a hard edge, and R3 needs a smooth one.
- Memory was not measured.
- Real leaf area per ground of 1 to 8 is general knowledge, not looked up per species.
