# R1: baseline and design, for the host's answer

23 Dec 2026. RTX 3080 (driver 620.85.02), 2560 x 1440, 4x antialiasing, headless Chromium, three.js 0.187. The scene has 4,000 trees of six models (Norway spruce and Scots pine, large, medium and sapling) and 450 seedlings. Shoots carry the middle steps of `9ae5ab957`. Nothing under `packages/` or the core is built yet; every number comes from a throwaway page, since removed (`trial/page.js` at 3b69216da).

A frame is fenced: submitted, then waited for, so script time and card time add up. Frame times are the median of three runs' medians, with the range of the three; p99 is the worst of the three runs. Load average was 4.4 to 10.9 and the card was 0 to 3 % busy before each run.

## Today

| Norway spruces | Triangles | WebGL | WebGPU | WebGL, shadows | WebGPU, shadows |
|---|---|---|---|---|---|
| 1 | 170 M | 18.2 ms | 18.9 ms | 39.3 ms | 39.3 ms |
| 2 | 340 M | 35.5 | 36.2 | 77.0 | 76.4 |
| 10 | 1,698 M | 174 | 175 | 381 | 378 |

One spruce already misses 60 pictures a second. The high view of the test scene would be 170,556 M triangles.

## What I propose

**1. A new rule in the core for far crowns.** The groups our renderer uses today are the fault the game described: they average four shoots into one at their centre, so the crown shrinks and thins. Measured in pictures from 8 sides on the large spruce, at the distance each group is drawn today:

| Large spruce at | 85 m | 145 m | 250 m | 416 m |
|---|---|---|---|---|
| Present groups: covered area / lost height | 79 % / 1.4 % | 65 % / 2.4 % | 54 % / 10 % | 47 % / 19 % |
| Present triangles in the crown | 26,754 | 6,690 | 1,674 | 420 |
| New rule: covered area / lost height | 100 % / 1.4 % | 100 % / 0.6 % | 101 % / 2.1 % | 103 % / 8.7 % (5 pixels) |
| New triangles in the crown | 6,570 | 1,890 | 504 | 132 |

The new rule halves a crown until each group of shoots fits a box of a given size. It puts one coarsest shoot in each group's place, turned and stretched to the group's own centre, directions and spread. One width per step is then solved so the crown covers what the full one covers. Because the boxes have a size and not a count, the tip is cut as finely as the rest and the leader stays. `look-spruce.jpg` shows full detail, the new rule and today's groups at 60, 120 and 240 m.

**2. A step is a plain mesh.** A model gives whole-tree meshes with groups of 3.2, 1.6, 0.8, 0.4 and 0.2 m, then every shoot at its 6 triangles. Each has `foliage`, `wood` and `error` in metres. A game puts them in its own `InstancedMesh` and switches where `error x pixels per metre` passes the limit it likes. Closer still, it gets the shoot's ladder and the crown's shoots in cells of about 3 m.

**3. The forest object is optional and uses the same steps.** Each update picks a step per tree on the CPU and fills one `InstancedMesh` per model and step. The few trees within about 20 m pick a step per cell. All trees of a model share its data. Shadows use a mesh two steps coarser.

| Large spruce, group size | 3.2 m | 1.6 m | 0.8 m | 0.4 m | 0.2 m | every shoot |
|---|---|---|---|---|---|---|
| Triangles, wood included | 4,122 | 7,512 | 21,450 | 85,500 | 170,376 | 481,980 |
| Memory | 0.1 MB | 0.3 MB | 1.0 MB | 3.5 MB | 7.7 MB | 22.5 MB |

All seven models together take 61 MB for whole trees and 8 MB for the shoots' places. A game that never comes close skips the last two columns.

## Frame times of the proposal

"12 / 1" means a group may be 12 pixels wide and a shoot's step may stray 1 pixel.

| View, limits | Triangles, shadows included | Draws | WebGL (p99) | WebGPU (p99) |
|---|---|---|---|---|
| High, 12 / 1 | 28 M | 96 | 7.5 ms, 7.5 to 7.5 (10.3) | 8.5 ms, 8.4 to 8.5 (22.7) |
| High, 12 / 1, no shadows | 21 M | 58 | 5.8 ms, 5.3 to 5.9 (7.3) | 6.9 ms, 6.7 to 7.6 (9.7) |
| Ground, 12 / 1 | 61 M | 536 | 12.7 ms, 12.7 to 12.7 (15.9) | 15.6 ms, 15.1 to 15.6 (21.8) |
| Ground, 12 / 1, no shadows | 39 M | 511 | 10.6 ms, 10.1 to 13.7 (20.2) | 13.6 ms, 11.8 to 14.3 (17.9) |
| High, 8 / 0.5 | 46 M | 100 | 11.7 ms, 11.2 to 12.0 (15.9) | 12.8 ms, 12.6 to 13.3 (15.7) |
| Ground, 8 / 0.5 | 125 M | 1149 | 28.9 ms, 27.3 to 30.4 (38.9) | 32.5 ms, 31.5 to 35.1 (58.2) |

The update takes 0.7 to 1.0 ms of script time, under the 2 ms of R4.

## Ways to split the detail

Triangles in one picture of the test scene, shadows left out:

| | High view | Ground view |
|---|---|---|
| Full detail, today | 170,556 M | 52,608 M |
| One shoot step per tree, no groups | 477 M | 834 M |
| Present groups, 12 px | 24 M | 131 M |
| New groups, 8 px; near trees one step each, 0.5 px | 38 M | 686 M |
| New groups, 8 px; near trees in 4 m cells, 0.5 px | 38 M | 149 M |
| New groups, 12 px; near trees in 4 m cells, 1 px | 21 M | 47 M |

## Merged mesh or instanced shoots, and what three.js offers

1,000 large spruces, no shadows, today's groups, WebGL / WebGPU:

| Way | 6.7 M triangles | 26.8 M triangles | Extra memory |
|---|---|---|---|
| `InstancedMesh`, one merged mesh per step | 3.2 / 4.0 ms | 8.5 / 9.7 ms | 0.3 / 1.3 MB |
| `BatchedMesh`, the same meshes | 3.3 / 4.2 | 9.2 / 10.0 | the same |
| Instanced shoots, one draw per tree | 6.4 / 7.3 | 12.6 / 13.8 | small, but 1,000 draws |
| Instanced shoots, one draw for all | 3.4 / 3.4 | not run in WebGL; fails in WebGPU | 68 / 272 MB, over WebGPU's default 256 MB buffer |
| Compute and an indirect draw, WebGPU only | - / 3.5 | - / 10.1 | small |

Merged meshes win at a distance: as fast as anything else, small, and a game can use them without our code. Compute gains nothing measurable here, since the triangles set the time, and WebGL cannot do it. `BatchedMesh` is no faster and ties all steps to one material and one buffer. Close up, merging does not work: one large spruce at the 64-triangle step is 4.6 M triangles.

## What is not solved yet

- **Bare crowns.** Coarse wood drops thin twigs. The cherry without its flowers keeps 33 % of its covered area with the 0.04 m wood. In the ground still some pine saplings lose their branches. I plan to let twigs a step drops join the same grouping, in bark colour. Not tried. The frame times above use the too coarse wood.
- **Cover in the timed scene** was solved against the coarsest shoot without wood, and lands at 95 to 97 % for spruce but 82 to 87 % for pine, oak and birch. Solving against the full tree gave 92 to 104 % on five models in the table's test.
- **Light.** Far spruce steps draw 15 to 25 % brighter than full detail.
- **Preparing** the large spruce takes 4 to 5 s in the trial's JavaScript. In the core I expect far less; not measured.
- **Wind.** Each group would carry the limb of its largest shoot and bend by the model's poses, so all trees of one model sway alike, as clones do now. Not tried.
- **Looks data.** A merged mesh keeps per-leaf values (colour, sky seen) as the mean of its group, and wood keeps its own per-vertex values, once the looks builder's list is fixed. This adds to the memory above. Not tried.
- **The cherry flower's** four coarsest levels carry deviations of 1e27 m and up, so nothing can pick them by error. I skip them.
- **Two traps in WebGPU**, both hit here: `onBeforeShadow` is never called, so shadow meshes are chosen by a layer on the sun's shadow camera, which works in both renderers; and a shadow map is redrawn only once per animation callback.

## Questions

1. **May the new grouping rule go into the core for the package only?** R2 says to use the core's own steps, and those fail R11 and R12. The Studio and Unreal keep theirs for now, and could take this one in a later spec. I recommend yes.
2. **Is this the bar for R11 and R12?** At the nearest distance a step is drawn, from 8 sides: height within 2 pixels or 1.5 %, whichever is larger; mean outline error within 2 pixels or 2.5 % on every side; covered area 95 to 105 % on average and at least 90 % on each side. The trial meets the height part nearly everywhere and not yet the rest for pine, oak and birch.
3. **Is 12 / 1 the default?** With it the high view holds 16.7 ms at p99 in WebGL, and in WebGPU two runs of three did (the third reached 22.7 ms). The ground view holds it in WebGL (15.9 ms) and misses it in WebGPU (21.8 ms), where about 500 draws of near cells take 3.6 ms of script time. I would keep R4's bar and cut those draws in the build. At 8 / 0.5 the high view still holds and the ground view does not. I recommend 12 / 1, with both limits as settings.
4. **May a game be asked for one line on its light**, so that shadows use coarser meshes: `sun.shadow.camera.layers.enable(1)`? Without it, trees cast shadows with the mesh they are drawn with.
5. **Where does the code live?** My share of `three.js` is about 2,000 bytes under its new 20,000 ceiling. I would put handing out the steps there and the optional forest object in its own entry, `telperion/forest`, with a ceiling of 16,000 bytes like the other small entries. A game that instances the steps itself then never loads it. Neither size is known yet. The Wasm has about 30 KB left under its 1,400,000; I expect the rule to fit but have not built it. Agreed?
