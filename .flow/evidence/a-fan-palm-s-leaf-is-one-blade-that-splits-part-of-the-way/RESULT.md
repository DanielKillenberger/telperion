# A fan palm's leaf is one blade that splits part of the way

23 Dec 2026. Base: master at dc0fdc6eb. `/canopy/leafletJoin` (0 to 0.95, default 0) is the share of a segment's length that stays joined to its neighbours.

![Before and after](before-after.jpg)

Rows: *Washingtonia robusta* (173), *W. filifera* (172), *Trachycarpus fortunei* (174), Bismarckia (175), Chamaerops (177). Columns: the crown before, the crown after, one leaf face on, the same leaf from the side. Seed 1, RTX 3080.

## Values for the library

The rows live on `species/two-hundred`. All five also take `/canopy/scatter` 14 (was 31: the fingers bend, and now the whole frond rolls, by it) and `/element/tipSharpness` 1.3 (was 0.81). `/element/width` is the room a segment has where the leaf splits (`length x join x arc / leafletCount`, over the 0.62 of the width a section of roundness 0.38 spans).

| Species | `leafletJoin` | `/element/width` | Published split |
|---|---|---|---|
| 172 *W. filifera* | 0.5 | 0.0635 | About half the blade (idtools.org palm key, entity 3257) |
| 173 *W. robusta* | 0.5 | 0.049 | "split about half the blade length" (idtools.org, entity 3258); "divided halfway to the base" (NC State Extension); at an adult blade's centre about one third, at its base nearly to the costa (Prigge and Gibson, UCLA) |
| 174 *T. fortunei* | 0.25 | 0.0405 | About three quarters, 40 to 50 segments (Flora of China 23: 145, read as a search extract only) |
| 175 *Bismarckia nobilis* | 0.67 | 0.155 | "divided to a third its length" (Wikipedia); 1/4 to 1/3 (PMC9363516, table 1, search extract only) |
| 177 *Chamaerops humilis* | 0.37 | 0.043 | 50 to 75 % of the way to the base (search extract only; the page itself is gone) |

No published segment width was found for either Washingtonia, so the widths follow from blade length, count and arc.

## Photographs the stills were judged beside

Wikimedia Commons, not copied here: [robusta leaf](https://commons.wikimedia.org/wiki/File:Washingtonia_robusta_(Arecaceae)_04.jpg), [robusta crown](https://commons.wikimedia.org/wiki/File:Washingtonia_robusta_13645723.jpg), [filifera leaf](https://commons.wikimedia.org/wiki/File:Washingtonia_filifera_(116).JPG), [filifera crown](https://commons.wikimedia.org/wiki/File:Washingtonia_filifera_crown_at_Dripping_Spring,_Castle_Creek,_Arizona.jpg), [fortunei crown and leaves](https://commons.wikimedia.org/wiki/File:TrachycarpusFortunei.jpg), [fortunei crown](https://commons.wikimedia.org/wiki/File:Chusan_palm_Kew_Gardens.jpg).

The blade, its pleats and the depth of its split agree. What still differs is not the join: real crowns carry more fronds, their fingertips hang, and threads hang between Washingtonia's fingers.

## Cost

A grown palm, built with its wood and leaves. Build time is the best of five interleaved runs of nine, on a desktop shared with other work.

| | Leaves placed | Leaf triangles, finest level | Triangles drawn, crown view | Build, ms |
|---|---|---|---|---|
| 172 before | 3,404 | 217,856 | 563,907 | 172.3 |
| 172 after | 74 | 177,008 | 537,589 | 174.6 |
| 173 before | 1,820 | 116,480 | 198,081 | 31.6 |
| 173 after | 35 | 94,640 | 176,649 | 33.0 |
| 174 before | 1,302 | 83,328 | 186,651 | 23.2 |
| 174 after | 31 | 67,704 | 176,415 | 24.3 |

## What holds it

- At 0, all 12 presets' artifacts equal the base's byte for byte (`artifact_digest`, base 8a18a9ec3).
- At any join the leaf plan and the light field are the separate segments' to the bit, and the drawn area is 1.002 of theirs at a join of 0.01 and 1.054 at 0.5 (`suite/joined_frond_tests.rs`).
- The joined part is one closed sheet at every detail level for arcs of 90 to 360 degrees, gathered at a point or along a costa; far levels cover the leaf's area as its face is seen (`foliage/joined/tests.rs`).
- Ribs that lie together (an arc of 0) leave shut pleats a quarter of the segment's half width deep, never a line; a count between two whole numbers keeps its area; a leaf with a costa keeps every base within the wood's own radius (`joined/tests.rs`, `suite/joined_frond_tests.rs`).
- The forest renderer hands every detail level of a joined leaf over to the next exactly, with no finger folding back to its fork (`forest/arena/morph.rs`, `a_joined_leaf_morphs_onto_each_coarser_level`).

## Where it was drawn

Species 173 at join 0.5, 23 Dec 2026, before the first review; the headless stills redrawn after it are the same pixels.

| Consumer | Result |
|---|---|
| Headless renderer | The stills above, and the whole tree at three distances: all 35 fronds (74 on 172) drawn, coverage holds |
| Studio, WebGPU in a headless browser | 35 fronds, the blades joined and folded as in the stills |
| three.js, and the exported GLB in it | 177,400 triangles each |
| Unreal 5.9, in a scratch copy of its project | The joined blades draw from the whole tree to a leaf close up. The harness's own verdict is FAIL on one row, its performance row, which accepts only `oregon-white-oak` at 40 years; the palm ran at 114.6 frames a second |
