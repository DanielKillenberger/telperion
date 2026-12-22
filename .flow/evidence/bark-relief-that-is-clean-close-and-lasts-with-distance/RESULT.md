# Bark relief: what was wrong, what changed, what was measured (22 and 23 Dec 2026)

Deep bark now has one shape. Close to an oak the dotted lines, spikes, stripes and black holes are gone. Stepping back from 0.5 to 20 m, the furrows keep their depth until a pixel is as wide as they are. Beech, birch and cherry look as before.

"Before" is master with the pine limbs (#318, measured on its branch at d233ef532, timings and test numbers at 5263a8dbf; the generator and renderer are the same as merged). Its bark code is the one of master 5b27c9cec, where the owner saw the faults. Pictures and numbers come from an RTX 3080.

## R1. The three pictures and their causes

Oregon white oak, seed 7, age 40, trunk 0.206 m in radius, sun at azimuth 135° and 30° high. A camera is given as height, degrees off the sun, degrees up, and distance from the bark. `examples/bark_close.rs` draws them all.

| Owner's picture | Camera | Cause, and the run that names it |
|---|---|---|
| Dotted lines | 1.6 m, 0°, 10°, 1.0 m | One furrow was cut twice: by the mesh, then by the traced ray, which started from the mesh's tilted normal. Turning off either cut, or the tilt, removes the dots. Turning off the shadow map, contact shadow or ambient occlusion does not. |
| Depth gone at 3 m | 1.6 m, 0°, 5°, 3.0 m | Both cuts ended at distances in metres: the mesh's at 2.35 m on this trunk, the ray's between 3.5 and 8 m. |
| Spikes, stripes, black holes | flare: 0.25 m, 20°, 20°, 0.8 m; fork: 1.94 m, 40°, −40°, 1.0 m; from below: 1.94 m, 150°, −65°, 0.8 m | Rings 75 mm apart carried the doubled depth, with a vertex every 6 mm around. The sun's map held a third, coarser shape: without it the black patches go. Root and fork skirts were fitted to an older sine furrow and stood 12 mm proud. |

## R2. Close

`oak-near.jpg` and `pine-near.jpg` show six views each, before over after, from 0.6 to 3 m. `forest-pine.jpg` shows the pine in the Studio over the forest renderer.

`tests/bark_relief.rs` counts lone pixels, darker or brighter than all their neighbours, in 10,000. The bound is 50.

| | before | after |
|---|---|---|
| Oak, worst of seven views | 122.7 | 24.8 |
| Scots pine, worst of seven views | 23.5 | 19.2 |
| Oak in the forest, worst of three views | 57.8 | 31.2 |
| Scots pine in the forest, worst of three views | 18.6 | 18.7 |

## R3. Stepping back

`oak-steps.jpg` and `pine-steps.jpg` show 0.5, 1, 2, 3, 5, 8, 12 and 20 m. `oak-side-light.jpg` shows the oak at 3, 6 and 12 m with the sun from the side, also with furrows and plates painted one colour, so that light and shade alone carry the relief.

- **Outline depth.** The furrows move the oak's outline by 3.76 mm on average at 1 m, and by 3.05, 3.19, 3.09 and 3.49 mm at 0.5, 2, 3 and 5 m. Before, it was 4.33 mm at 1 m and 0.71 mm at 2 m.
- **Moving.** In a slow walk back from 1.5 to 8.9 m, no step changes the picture more than 0.6 % beyond the steps beside it, on the oak or the pine. Before, one step on the oak did by 8.3 %, at 1.57 m.
- **Crawl.** Sliding the camera at 5 and 10 m, the oak's strip shimmers 1.86 and 0.99 of 255, below the same view drawn at twice the size (2.57 and 1.61). Before, with the furrows painted flat, it was 1.07 and 0.76 against 1.58 and 1.12.

## R4. One shape

A point of the bark stands `bark_relief_metres * height` off the smooth wood. The mesh carries it where vertices can stand (four pixels apart, never closer than 5 mm), and the ray only what the mesh leaves. The outline, the shaded normal and the bark's own shade read the same height. The sun's map holds the smooth wood, because one of its texels is wider than a furrow.

The oak's `depthStrength` goes from 0.5375 to 1 (host, 23 Dec 2026). With the furrow cut once, 0.5375 gives 31 mm from the deepest to the highest point, and 1 gives 58 mm, now at every distance. Before, the mesh added 68 mm to the 31 mm within about 1.6 m. The value is fitted by eye. No source read gives the depth of a furrow for this species; Virginia Tech's fact sheet calls the mature bark "thin (less than 1 inch)" with "shallow irregular furrows", which is shallower than both values.

## R5. Tests

`tests/bark_relief.rs` holds R2 and R3 on the oak and the Scots pine, in the Studio and in the forest. On the base all four of its tests fail with the oak alone. With the pine alone two fail: its outline keeps 0.22 of 0.70 mm at 2 m, and one step of the walk back jumps by 6 %. The base pine passes the two tests of close bark: its bark is shallow (its relief moved the outline by 0.7 mm), and it never showed the dotted lines.

Smooth barks: `smooth-barks.jpg` compares beech, birch and cherry at 1 m, 3 m and the flare. Apart from 9 pixels in the beech's 3 m picture, no pixel differs by more than 1 of 255.

Three older test files changed their bounds, each by the rule it states (measured value plus 0.5 mean and 2 at the 95th percentile), on stills drawn twice so that the wood's budget has settled:

| Test | Before this branch | Now | Bound, old → new |
|---|---|---|---|
| `bark_resolution`, oak at a grazing angle | 4.12 / 20.25, failed | 3.87 / 13.0 | 4.65 / 12 → 4.4 / 15 |
| `bark_resolution`, oak trunk at 2.5 m | 3.14 / 12.25 (as its file states) | 5.61 / 23.75 | 3.85 / 14.25 → 6.1 / 25.75 |
| `bark_distance`, 5 m | 3.63 / 10.25 | 8.68 / 32.0 | 5.7 / 15.5 → 9.2 / 34 |
| `bark_distance`, 10 m | 3.52 / 9.0 | 5.65 / 17.25 | 8.3 / 25.5 → 6.15 / 19.25 |
| `smooth_bark`, birch | 4.65 / 17.0 | 4.65 / 17.0 | 4.05 / 17 → 5.15 / 19 |

These tests compare a picture with the same view drawn at twice the size. The oak differs more because its furrows now have light and shade there, and more again at `depthStrength` 1: at 0.5375 the trunk reads 3.64 / 13.5, 5 m reads 5.39 / 17.25 and 10 m reads 4.03 / 10.75. The birch's old bound was measured on a first, coarser frame.

`socket_cavity` looked for the contact shade of two limb sockets in the middle of its picture, which cut both at their edge and read 0.12 %, a hair over its bound of 0.1 %. With the relief switched off, as this test draws it, the trunk is now smooth where a sine furrow stood, and that reading fell to 0.0996 %. The crop now holds both sockets, where the shade takes 4.5 % before and 4.1 % after (3.1 and 2.8 % in the sun), and the bound is 2 %.

## R6. Frame time

Oregon white oak, seed 7, age 40, 1920 × 1080, GPU time in milliseconds, base and change by turns, two rounds that agree within 0.1 ms. Other jobs kept the processor busy.

| View | before | after |
|---|---|---|
| Studio, default view | 2.92 | 3.10 (+6 %) |
| Studio, nearer view (`mid`) | 3.84 | 4.44 |
| Studio, near view (`close`) | 4.24 | 5.04 |
| Studio, 1 m from the trunk | 3.05 | 4.57 |
| Studio, 3 m | 2.42 | 3.63 |
| Studio, 20 m | 2.67 | 2.80 |
| Forest, one tree, 1 m | 2.11 | 4.17 |
| Forest, one tree, 3 m | 1.38 | 2.96 |
| Forest, one tree, 20 m | 2.35 | 2.39 |

A grove of eight trees with the camera still stays within 4 % (measured on this branch before the oak's `depthStrength` changed). Close up the trunk's relief is now real triangles at 3 m too, which costs 1.2 to 2 ms there. The default view stays under the 10 % the host set.

## R7. Unreal

The plugin had the same double cut: spikes on the outline and torn plates close up (`unreal-oak.jpg`). It now takes the same rule. The finest wood carries the relief under smooth normals, and the bark material (graph 5.7) traces what the mesh leaves. The share travels in `UV1.x`. After the fix the spikes are gone, and `scripts/ue-visual-qa.sh` on the oak passes all its checks, with 1.112 million wood triangles against 1.079 million. The picture shows `depthStrength` 0.5375; the same checks pass at 1. Its frame time says nothing here: on the loaded machine the base read 4.2 and 8.5 ms in two runs, the change 10.0 and 4.9 ms. The coarser wood levels carry no relief in the mesh, so there the material's ray does it alone.

## Live page

MergeFoundry's browser has no WebGPU adapter, so the check ran in headless Chromium on the RTX 3080 (`npm run test:landscape`, 256 trees, built site). No page or console error, the picture is not blank, frames while moving take 16.7 ms at the median and 16.8 ms at the 95th percentile. One limit of the check fails: while the 256 trees grow, frames take 66.6 ms at the 95th percentile, over its limit of 55, in two runs at a machine load of 12 to 15. `npm run test:render` found no adapter: inconclusive.

## What stays open

- The tips of a root's skirt end in small nicks on the trunk: the skirt stands about 5 mm proud so that the two skins do not cut through each other.
- A 120-year-old oak shows two straight seams across its trunk, and the forest's flare in shade shows a dotted dither. Both are on the base too.
