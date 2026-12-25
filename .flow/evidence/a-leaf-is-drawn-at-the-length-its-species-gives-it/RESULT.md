# Result: leaves are drawn at the length their species sets

23 Dec 2026. Before is master at 705bbb494, after is this branch at the commit that answers review round 3. What came later changes the simpler shapes drawn at a distance, not the leaves counted here. 188 trees were grown on both: the 12 presets and 176 library species from `species/two-hundred`, one seed each.

"Length" is the median drawn leaf over `element.length`, by the repaired `foliage_length_m`, with the spring scale taken out. 1.00 is right.

## What changed

1. **A short twig carries fewer leaves, not smaller ones** (67e420171). The shoot holds as many leaves as the species' typical piece of twig has room for. That number comes from the species' parameters, so the shoot is the same at every seed and age. The last leaf, needle or pair grows in by size. No preset changes; 26 library species do.
2. **Leaves are centred on the set length** (abbad319d). A shoot of two leaves drew both at 0.88, and needles came out 1.10 to 1.20 times too long. Exactly seven presets change.

No skeleton changes: the node count is the same in all 188 trees, and the wood of the 12 presets is byte-identical.

| 188 trees | Before | After |
|---|--:|--:|
| Under 0.75 of the set length | 39 | 18 |
| Under 0.5 | 17 | 2 |
| Under 0.25 | 6 | 0 |
| Placements, million | 14.47 | 14.25 |

## Presets

| Preset | Length | Leaf area m2 | Leaves per shoot | Leaves, thousand | Placements | Triangles, million | Leaf data MB |
|---|---|---|---|---|---|---|---|
| ordinary | 0.85 to 0.97 | 123 to 123 | 2 | 39 to 30 | 19,588 to 15,169 | 1.25 to 0.97 | 0.26 to 0.20 |
| european-beech | 0.88 to 1.01 | 870 to 870 | 2 | 119 to 92 | 59,310 to 45,929 | 17.08 to 13.23 | 0.79 to 0.61 |
| japanese-maple | 0.86 to 0.98 | 270 to 271 | 2 | 71 to 55 | 35,281 to 27,321 | 4.23 to 3.28 | 0.47 to 0.36 |
| yoshino-cherry | 0.88 to 0.99 | 0.4 to 0.4 | 2 | 3.5 to 2.7 | 1,726 to 1,332 | 0.14 to 0.11 | 0.03 to 0.02 |
| laurelin | 2.28 to 2.59 | 5,184 to 5,181 | 2 | 251 to 195 | 125,680 to 97,327 | 9.05 to 7.01 | 1.64 to 1.27 |
| norway-spruce | 1.19 to 1.08 | 1,896 to 1,570 | 144 | 10,277 | 71,369 | 166.72 | 1.17 |
| scots-pine | 1.16 to 1.10 | 450 to 370 | 105 | 2,530 to 2,512 | 24,095 to 23,921 | 82.31 to 81.71 | 0.68 to 0.67 |
| oregon-white-oak | 1.00 | 181 | 1 | 31 | 31,006 | 1.86 | 0.41 |
| silver-birch | 0.87 | 210 | 5 | 203 | 40,525 | 10.54 | 0.54 |
| weeping-willow | 0.84 | 226 | 5 | 190 | 38,015 | 15.97 | 0.52 |
| telperion | 3.01 | 6,910 | 1 | 127 | 126,571 | 5.57 | 1.65 |
| date-palm | 1.61 | 875 | 1 frond | 14 | 14,364 | 0.92 | 0.19 |

- One number means unchanged. Leaves per shoot are the same before and after for every preset; on Norway spruce they are needles, on Scots pine pairs of needles. The last five are byte-identical, and so are their pictures.
- Birch and willow read low because the measure takes the first leaf of a shoot, and in their shoots of five that is a smaller end leaf. A typical leaf is at about 0.98 and 0.95.
- Laurelin and telperion carry enlarged leaves by design, and the date palm carries fronds.

## Library species with stills

| Species | Length | Leaf area m2 | Placements | Triangles, million |
|---|---|---|---|---|
| Sagebrush | 0.06 to 0.89 | 7.3 to 11.1 | 30,586 to 16,089 | 83 to 9 |
| Azalea | 0.13 to 0.91 | 3.7 to 13.0 | 9,842 to 15,691 | 27 to 9 |
| Creosote bush | 0.14 to 0.94 | 5.9 to 9.7 | 95,844 to 43,509 | 583 to 106 |
| Sage | 0.16 to 0.93 | 4.5 to 5.4 | 4,535 to 1,428 | 12 to 2 |
| Thyme | 0.16 to 0.78 | 0.6 to 0.9 | 2,004 to 630 | 6 to 1 |
| Manzanita | 0.22 to 0.98 | 18 to 47 | 18,500 to 27,187 | 50 to 15 |
| Box | 0.25 to 0.96 | 30 to 73 | 17,204 to 18,387 | 88 to 38 |
| Dwarf mountain pine | 0.28 to 1.08 | 21 to 38 | 2,896 to 5,314 | 143 to 64 |
| Juniper | 0.42 to 0.73 | 45 to 72 | 6,210 to 10,069 | 90 to 75 |
| Dawn redwood | 0.38 to 0.41 | 299 to 311 | 2,464,569 | 2,760 to 3,312 |
| Ponderosa pine | 1.25 to 1.07 | 1,863 to 1,550 | 7,193 to 7,198 | 149 |
| Yew | 0.93 to 0.92 | 1,321 to 1,311 | 123,473 to 123,528 | 2,845 to 2,846 |
| Laburnum | 0.82 to 0.93 | 129 to 128 | 18,136 to 14,044 | 36 to 28 |

## Cost

Five runs each, before (dc0fdc6eb) and after (ce98bb2aa) in turn, on a desk with other work on it. The review's fixes came later and were not timed; with them dawn redwood draws 20 % more triangles than in these runs. Peak memory is one native build.

| Tree | Build ms | Of that, leaves ms | Peak memory MiB |
|---|---|---|---|
| ordinary | 122 to 121 | 16 to 14 | 36 to 36 |
| oregon-white-oak | 186 to 190 | 26 to 32 | 60 to 60 |
| european-beech | 317 to 306 | 50 to 40 | 145 to 144 |
| japanese-maple | 679 to 787 | 31 to 31 | 153 to 152 |
| silver-birch | 242 to 259 | 33 to 38 | 87 to 87 |
| weeping-willow | 344 to 343 | 30 to 32 | 108 to 110 |
| yoshino-cherry | 191 to 200 | 3 to 2 | 69 to 68 |
| norway-spruce | 781 to 820 | 61 to 60 | 236 to 235 |
| scots-pine | 765 to 779 | 23 to 21 | 105 to 113 |
| laurelin | 1,771 to 1,772 | 91 to 74 | 314 to 294 |
| telperion | 2,225 to 2,110 | 98 to 97 | 292 to 287 |
| date-palm | 119 to 118 | 8 to 8 | 39 to 39 |
| Sagebrush | 519 to 542 | 27 to 18 | 189 to 191 |
| Dawn redwood | 5,940 to 6,521 | 2,203 to 2,277 | 1,874 to 1,867 |

The birch, unchanged, moves by 7 % and dawn redwood, unchanged then, by 10 %, so differences of that size are noise. Japanese maple's median is 16 % up, its fastest run 4 % up, and its leaves take the same time; I read that as noise too. Nothing here is clearly faster or slower.

## Browser

Headless Chromium with WebGPU on the desk's NVIDIA card, 1600 by 1000, the camera turning round the whole tree. Also at dc0fdc6eb and ce98bb2aa. Same page, only the renderer module swapped; birch and sagebrush three runs each, dawn redwood two.

| Tree | Graphics card per frame, median ms | 95th percentile ms | Time between frames, median ms |
|---|---|---|---|
| Silver birch (unchanged) | 3.6 to 3.6 | 4.3 to 4.3 | 16.7 to 16.7 |
| Sagebrush | 19.9 to 13.7 | 21.1 to 15.1 | 16.7 to 16.7 |
| Dawn redwood (unchanged then) | 7.8 to 7.9 | 8.4 to 8.4 | 16.7 to 16.7 |

The card time adds up passes that can overlap, so it can be longer than the time between frames.

I used a script and not the session browser because the timing needs WebGPU start flags and a species file. Browser memory was not measured.

## For the species builder

**Leaf area more than 1.5 times today's: refit these 13.** Per ground is leaf area over the ground under the crown.

| No. | Species | Length | Leaf area m2 | Factor | Per ground |
|--:|---|---|---|--:|---|
| 14 | *Rhododendron indicum* | 0.13 to 0.91 | 3.7 to 13.0 | 3.49 | 0.8 to 2.9 |
| 52 | *Arctostaphylos manzanita* | 0.22 to 0.98 | 17.6 to 47.2 | 2.67 | 1.1 to 2.9 |
| 6 | *Buxus sempervirens* | 0.25 to 0.96 | 30.4 to 72.7 | 2.39 | 4.4 to 10.5 |
| 31 | *Myrtus communis* | 0.32 to 0.94 | 21.7 to 39.6 | 1.83 | 2.1 to 3.8 |
| 200 | *Punica granatum* | 0.58 to 0.99 | 60.2 to 107.8 | 1.79 | 2.4 to 4.4 |
| 32 | *Cistus ladanifer* | 0.28 to 0.97 | 3.8 to 6.8 | 1.78 | 3.2 to 5.8 |
| 8 | *Pinus mugo* | 0.28 to 1.08 | 21.2 to 38.5 | 1.81 | 0.9 to 1.6 |
| 46 | *Camellia sinensis* | 0.56 to 0.92 | 29.8 to 50.0 | 1.68 | 3.9 to 6.5 |
| 132 | *Pinus mugo* | 0.73 to 1.07 | 349.9 to 583.4 | 1.67 | 2.2 to 3.7 |
| 50 | *Larrea tridentata* | 0.14 to 0.94 | 5.9 to 9.7 | 1.64 | 1.2 to 1.9 |
| 7 | *Juniperus communis* | 0.42 to 0.73 | 44.5 to 71.7 | 1.61 | 1.5 to 2.4 |
| 44 | *Vaccinium corymbosum* | 0.40 to 0.91 | 8.7 to 13.6 | 1.57 | 2.9 to 4.5 |
| 51 | *Artemisia tridentata* | 0.06 to 0.89 | 7.3 to 11.1 | 1.53 | 1.1 to 1.7 |

Box is too dense in the stills and comes first. Thyme is heavy for its size.

**Drawn leaf area more than 1.5 times under what the model computes: 57 species, 63 before.** None is over. Number, name, modelled / drawn m2 per m2 of ground:

82 Jacaranda 3.0/0.1; 58 Italian cypress 13.2/0.8; 1 rosemary 28.4/1.9; 81 flowering dogwood 1.5/0.1; 2 lavender 46.3/4.4; 148 dawn redwood 9.9/0.9; 8 *Pinus mugo* 17.2/1.6; 51 sagebrush 18.1/1.7; 4 thyme 18.6/1.8; 3 sage 52.8/6.1; 72 *Prunus serrulata* 1.4/0.2; 50 creosote bush 11.0/1.9; 155 Japanese larch 6.9/1.2; 7 juniper 12.6/2.4; 150 Monterey cypress 3.3/0.7; 75 *Malus floribunda* 1.5/0.4; 20 gorse 12.1/3.1; 14 azalea 11.1/2.9; 154 European larch 6.7/1.8; 5 heather 19.4/5.7; 52 manzanita 10.0/2.9; 32 *Cistus* 16.9/5.8; 22 hawthorn 6.4/2.2; 95 *Wisteria* 2.9/1.0; 16 oleander 9.1/3.3; 160 *Pinus cembra* 14.6/5.2; 57 *Pinus pinea* 2.0/0.7; 31 myrtle 10.4/3.8; 33 *Arbutus* 8.1/3.1; 6 box 26.9/10.5; 38 *Gardenia* 24.2/9.8; 40 *Spiraea* 6.1/2.5; 11 lilac 7.1/3.0; 159 *Pinus densiflora* 2.8/1.2; 132 *Pinus mugo* 8.4/3.7; 74 apple 1.4/0.6; 27 barberry 7.3/3.4; 44 blueberry 9.5/4.5; 152 *Chamaecyparis* 10.2/5.0; 141 *Picea pungens* 15.9/7.9; 151 *Thuja plicata* 8.0/4.0; 42 *Viburnum* 5.4/2.8; 158 *Pinus thunbergii* 4.1/2.2; 30 laurel 12.8/6.9; 18 *Callistemon* 6.3/3.4; 126 olive 3.9/2.1; 70 tamarisk 4.4/2.4; 19 broom 2.7/1.5; 37 *Hibiscus* 8.3/4.9; 89 horse chestnut 5.0/3.0; 43 sea buckthorn 4.8/3.0; 25 *Cornus sericea* 6.3/3.9; 39 *Philadelphus* 8.7/5.4; 67 fever tree 0.5/0.3; 26 smoke bush 5.0/3.2; 63 quiver tree 5.1/3.4; 85 *Laburnum* 2.7/1.8.

Trees drawn on a spring day (dogwood, *Jacaranda*, cherries, apples) are in this list because their leaves are still small.

## What stays short or misses

- **Library length:** 113 of 176 are within 10 %, 39 between 0.75 and 0.9, 18 under 0.75 and 6 over 1.1. About half of the 39 have shoots of three to five leaves, where the measure reads low as it does for birch.
- **Still short, under 0.75:**
  - Dawn redwood, 0.41: 2,464,569 placements, needles 1.2 cm where the row says 2.9. Several shoots share each piece of twig, and each is shrunk to make room. The rule that would mend it thins yew to 0.46 and Douglas fir to 0.62 of their leaf, so it was left out. It may be a matter of its row, which the species builder can try.
  - Shoots sharing a piece of twig, the same cause: Italian cypress 0.69, heather 0.65, Japanese larch 0.74.
  - `apicalTuft`, which makes leaves at free tips smaller on purpose: *Arbutus* 0.46, oleander 0.54, hawthorn 0.62, *Callistemon* 0.61, tamarisk 0.63, laurel 0.65, barberry 0.68.
  - Many pieces of twig shorter than the typical one: smoke bush 0.70, *Hibiscus* 0.72, *Viburnum* 0.72.
  - The measure, no fault: two *Ceiba*, where it takes a small first leaflet.
  - Cause not traced: juniper 0.73 and Canary palm 0.74.
- **A piece shorter than the typical one still shrinks its shoot,** as before: 26 % of the willow's shoots, 23 % of ordinary's.
- **The leaf count from parameters** misses the grown twigs by a typical 1.11 times over 25 changed species. Three fit badly; their twigs grow longer than the parameters say. What someone setting parameters sees:
  - Rosemary (3.32 times): nothing now. Its shoot keeps all its leaves.
  - Sage (1.95 times): two leaves to a shoot, with bare twig between; `shootMaxM` or `twigReachM` adds no leaf until it is 2.9 times today's.
  - Thyme (1.42 times): the same, until 2.6 times today's.
- **R4's 10 % for trees whose length was right:** the first change keeps it for all. The centring takes 13 to 14 % of the leaf area from four library needle trees (Aleppo pine, Lebanon cedar, *Cryptomeria*, *Pinus strobus*) and 17 and 18 % from the two needle presets, because needles that were too long are now shorter. Rosemary and lavender, right before at 0.90, keep theirs: 0.99 and 1.08 times.
- **A flat fan of scales still re-deals its scales.** On cypress-like shoots (`sprayFlatten`) the scales are shared out over eleven small branches each time the shoot gains one. The added scale grows in by size, but others move at once, up to 2 cm for a single scale. Master does the same at every added scale, in code this branch leaves alone (`build_fan_segments`). Mending it means a new way to share out the scales.
- **Tip thickness:** where `apicalTuft` is set, a twig tapers from its last leaf, so on some library species the twig tips are a little thicker or thinner. The skeleton is the same.

## A changed test: how green a distant spruce must be

The host changed this on 23 and 24 Dec 2026. `forest_conifer_distance_coverage_stays_continuous_across_5_to_200_metres` asked for 60 % green on a Norway spruce shoot under 30 m. That floor is gone. In its place, the simpler shapes drawn at a distance must keep at least 0.75 of the green the full-detail shoot has from there ("cover"), at 47 distances from 5 to 200 m instead of 6, as the mean over eight sides of the shoot.

**0.75 is what master holds today, not what is right.** The forest fades from one shape to the next. Halfway through a fade both shapes are drawn smaller and overlap, which costs up to a quarter of the cover. Between fades it is about 0.95. The work on branch `the-forest-s-fade-keeps-the-cover` mends the fade and raises the floor to 0.95.

**Why the 60 % went:** it leaves no room. The full-detail shoot itself has 59.6 to 60.3 % green from 13 to 15 m once its needles have the right length. This branch falls to 58.0 % at 15.6 m, in the middle of a fade; master's lowest is 63.5 %. The other three checks (70 % green from 30 m, 45 % of a set area, the simplest shape from 30 m) are untouched.

**Corrected on 24 Dec 2026.** An earlier version of this section said that the full-detail shoot has 56 % green at 15 m on master and 52 % here, that master drew 1.4 times too much green, and that cover never fell below 0.985, later 1.01. All of that was wrong: the comparison was with the next simpler shape, not with the full-detail shoot.

| Distance | Master with #339: cover | green | full shoot's green | This branch: cover | green | full shoot's green |
|--:|--:|--:|--:|--:|--:|--:|
| 5 m | 1.01 | 80 % | 81 % | 0.99 | 78 % | 79 % |
| 8 m | 0.96 | 74 % | 73 % | 0.96 | 71 % | 70 % |
| 9.7 m | 0.82 | 66 % | 70 % | 0.97 | 64 % | 66 % |
| 12.9 m | 1.03 | 67 % | 64 % | 1.04 | 64 % | 60 % |
| 15 m | 1.04 | 68 % | 64 % | 0.84 | 59 % | 60 % |
| 16.5 m | 0.80 | 64 % | 67 % | 0.77 | 59 % | 63 % |
| 17.1 m | 0.76 | 64 % | 68 % | 0.79 | 60 % | 64 % |
| 20.7 m | 0.91 | 75 % | 76 % | 0.95 | 73 % | 72 % |
| 30 m | 0.96 | 87 % | 87 % | 0.97 | 85 % | 85 % |
| 100 m | 0.97 | 78 % | 80 % | 0.96 | 76 % | 78 % |
| Lowest cover | 0.76 at 17.1 m | | | 0.77 at 16.5 m | | |

**With #357 merged in (24 Dec 2026).** The coarse shapes now hide as much sky as the finest, and a thinned crown's leaves grow by the crown's measured overlap; the test reads both from the tree, and ends a fade where the next finer shape's begins, as the shader does. The table and the figures below are from before that. Now the lowest cover is 0.79 at 17 m and 0.82 at 11 m, both halfway through a fade, and away from fades it is 0.96 to 1.07. Green share from 30 m on is at least 73.5 %, against the floor of 70 %.

**Decided on 25 Dec 2026: the mean of eight sides stays.** The owner approved the merge after looking at spruces at 15 to 100 m in the forest. The test judges the mean over eight sides, because the shoots of a crown stand every way. The stricter way judges one side alone. Lowest cover between 5 and 200 m, each way:

| How it is judged | Master with #339 | This branch |
|---|--:|--:|
| Mean over eight sides (the test, floor 0.75) | 0.764 at 17.1 m | 0.773 at 16.5 m |
| One side, 45 degrees, where the test looked before | 0.733 at 17.1 m | 0.729 at 17.1 m |
| The worst of the eight sides | 0.718 at 17.1 m | 0.722 at 16.5 m |

Judged by one side, neither master nor this branch holds 0.75; a floor of 0.70 would hold on both.

**What this cover is not.** It compares one shoot's simpler shapes with the same shoot in full detail. It does not say how full a tree in a forest is. At 100 m the forest leaves most shoots out and draws a 30-year-old Norway spruce at about 0.77 of its full detail with this stack, 0.81 to 0.82 on master (estimated from pictures, 25 Dec 2026). With every shoot kept it is 0.97 to 0.99. The open spec `a-distant-spruce-in-the-forest-is-as-full-as-the-tree-it-is` is there to cure that.

The columns of green are seen from 45 degrees, as the test always did. The fades sit 1 to 2 m nearer here because the needles are shorter.

`spruce-distance.jpg` shows one spruce and a stand of seven at 12, 15, 16.5 and 20 m, master left and this branch right, drawn by the forest renderer before #339. The crowns read the same; the outer shoots are a little finer at 15 m. On a walk from 10.5 to 21.5 m in steps of 5 cm nothing jumped: the largest bend in mean light was 0.045 of 255 on this branch and 0.035 on master.

## A change to #339's steps: which way a needle's blade faces

At a distance a round needle is drawn as a flat blade. Which way it lay went by the needle's place in the shoot, whichever needles the step picked. With shorter needles Scots pine keeps a step of 32 blades that master leaves out, and those lay so that one side of the shoot hid 0.815 of what the full shoot hides. `a_shoots_steps_hide_as_much_from_every_side` asks for more than 0.93 and caught it.

Each blade is now turned to the side the blades before it have covered least (`foliage/steps/turn.rs`). The test keeps its limit. This changes the middle steps of every tree with round needles.

| Lowest over 12 sides | Before | After |
|---|--:|--:|
| Norway spruce | 0.945 | 0.953 |
| Scots pine | 0.815 | 0.999 |

**That step of 32 blades is left out now.** The gate's drawing tests found it up to 0.119 too bright with the sun behind the eye (`every_step_keeps_the_cover_and_colour_of_the_finest`, limit 0.08): 32 broad blades stand for the shoot's 630 parts, needles and twig, and take the light differently. Turning the blades another way hardly helped (0.105). The step was only 21 % nearer to the finest shape than the cheaper one below it; now a step must be 25 % nearer to be kept (`NEARER` in `foliage/steps.rs`, 0.9 before, 0.75 now; flowers keep 0.9). Pine then has as many steps as on master, and no other preset changes. A library species whose steps lie further apart can still keep such a coarse step; I did not check them for light.

**One failure of that test is on master too.** The pine's step just below the finest is 0.090 too bright with the sun ahead, on master at bdf004276 and here alike. The cause is not traced.

`needle-steps.jpg` shows spruce, Scots pine and juniper close and at 15 m, master left and this branch right. It was drawn at 9d3c540c2, before the 32-blade step was left out. By the step's error that step was drawn from about 27 m on, so I did not draw the pine again.

## Checks

- **Gate at 8aba60904, 24 Dec 2026.** The first command passed: 1,026 Rust tests, the web tests, the package check and the core without geometry. Of the drawing tests 592 passed and 3 failed; master at 27273336d fails the same three:

  | Test | Master | This branch |
  |---|--:|--:|
  | `thinning`: cover of the thinned crown over the full one | 1.30 | 1.25 |
  | `prefix_lod`: cover of European beech at a prefix of 0.06 over the full one | 1.714 | 1.714 |
  | `element_steps`: light of Scots pine's step below the finest, limit 0.08 | 0.090 | 0.090 |

  So `gate.py` does not call this branch green. The last six of the 13 drawing parts ran outside `gate.py`, with its own command, because its run was cut off after two hours of mostly waiting.
- **Gate at 30f2d76dd, 24 Dec 2026, with #357 and the day's master merged in: green, both halves.** 1,057 Rust tests, the web tests, the package check, the core without geometry, and all 14 drawing parts. The three tests above pass now. The pine's step below the finest reads 0.076.
- `a_shoot_of_needles_carries_the_share_it_is_placed_by`: a cut needle shoot has the needles its placement counts on. Written after the first fix for the review had cost yew 14 % of its leaf area.
- `a_short_twig_carries_leaves_of_the_set_length` (R7): fails on dc0fdc6eb with 0.097 of the set length, passes here.
- `share_tests.rs`: every preset keeps its whole shoot, and leaves and length change by degree as a parameter moves. It follows broad leaves, needles and scales from no twig to the first that bears a whole shoot. The first leaf, or pair of them, keeps its length on the shortest shoot.
- Stills of all 12 presets and 13 library species, whole and close up. I looked at each pair and saw no floating shoot and no broken leaf. The sheets show ce98bb2aa. Scots pine was drawn again at 3902ef4ba and juniper at the last code change, and both look the same; single needles sit a little differently.

| Sheet | Shows |
|---|---|
| `presets-centred.jpg` | the seven presets the centring changes |
| `presets-unchanged.jpg` | the other five |
| `library-shrubs.jpg` | seven shrubs with small leaves |
| `spruce-distance.jpg` | a Norway spruce and a stand at 12, 15, 16.5 and 20 m |
| `needle-steps.jpg` | spruce, Scots pine and juniper close and at 15 m, drawn at 9d3c540c2 |
| `library-conifers-and-compound.jpg` | needle trees with short and long needles, and a compound leaf |

## Hashes

`docs/evidence-retention.md` asks for `space_hash` lines, but that tool was removed with the old space crate. These are hashes of the packed leaves, before and after; the wood is the same.

| Preset | Leaves before | Leaves after | Wood |
|---|---|---|---|
| ordinary | cc41b1707c47b910 | e7088efa902bce97 | b802919682329caf |
| european-beech | 9595e686254874ff | 7268338d85f1559f | db849134d334964 |
| japanese-maple | 7a9bdccd601fcef3 | 2db0ceb5dcb1b27c | e0db7e76e5ccb2b9 |
| yoshino-cherry | 46c9ec7a0de9e2d3 | f00cac14fc43614f | ef2beada93cee18b |
| laurelin | 24c600f9e594589e | ff3a0b87cf01945 | 1bbe8a128b43d98c |
| norway-spruce | 47ae8a866df0745 | 2966c12448a346a9 | 6f811e1916e96025 |
| scots-pine | 8b4cc13cbfddac90 | 6e2b73bd28f3c4b9 | 29de8e4256e00e24 |
| oregon-white-oak | fd0608e59df746f7 | same | 8dcb882723675204 |
| silver-birch | f874678c810c8a0d | same | 6c8ed76a49b2f9e0 |
| weeping-willow | 1b88430015f4a41c | same | eb0beec49a76b6b4 |
| telperion | 3d11c5fe4182e037 | same | 65b52e093ad93fa0 |
| date-palm | 4376a059e1d7609c | same | 1cd8f6a9b5f8c660 |
