# The light of the steps in three.js

25 Dec 2026, RTX 3080, headless Chromium, three.js 0.187. "Before" is master 90ef8660f, "now" is 1e5ec41e5, both with the Norway spruce preset the owner accepted (#380). A number is a step's mean light from two sides as a share of the tree's own, drawn sharply from the same distance: 480 pixels a metre, 240 for the oak. A group is 6 pixels wide, as a game draws it.

**Of 216 readings, 64 were more than 10 % off before and 11 are now, counting one at 89.95 %. The worst was 19 % off and is 13 % off.**

Run again with `telperion-heavy 3 --share --gpu 2 --minutes 30 -- env STEPS_TREES=grown npm run test:three -- three-steps`.

## Every step, before and now

| Tree | Step | WebGL, with the sun: before | now | against: before | now | WebGPU, with: before | now | against: before | now |
|---|---|---|---|---|---|---|---|---|---|
| Norway spruce, 25 years | 1.13 m | 110.0 | 104.7 | **88.8** | 94.8 | 107.2 | 101.2 | **86.8** | 92.4 |
|  | 0.80 m | **113.5** | 105.3 | **83.5** | 91.6 | **113.5** | 102.7 | **82.8** | **88.1** |
|  | 0.57 m | 107.4 | 100.0 | **82.9** | 91.7 | 109.2 | 100.3 | **82.2** | **89.8** |
|  | 0.40 m | 108.6 | 101.0 | **81.6** | 92.8 | 109.6 | 100.3 | **81.8** | 90.0 |
|  | 0.28 m | 109.5 | 101.9 | **83.5** | 94.2 | **111.1** | 101.3 | **83.4** | 91.9 |
|  | 0.20 m | **110.5** | 103.9 | **83.0** | 94.6 | **111.8** | 103.1 | **82.9** | 92.3 |
|  | 0.14 m | **113.2** | 106.7 | **84.9** | 97.0 | **113.7** | 105.6 | **84.8** | 94.9 |
|  | 0.10 m | **116.4** | **110.7** | **85.6** | 98.7 | **116.9** | 109.2 | **85.8** | 96.4 |
| Norway spruce, 40 years | 2.26 m | **115.1** | 109.1 | **87.3** | 100.7 | **113.1** | 106.7 | 91.0 | 99.2 |
|  | 1.60 m | **113.1** | 108.3 | **86.5** | 91.9 | **112.5** | 106.3 | **86.3** | **89.8** |
|  | 1.13 m | 104.8 | 100.6 | **83.9** | 95.5 | 107.8 | 100.2 | **84.2** | 94.2 |
|  | 0.80 m | 107.1 | 101.2 | **81.5** | 92.7 | **111.1** | 102.0 | **80.9** | 90.8 |
|  | 0.57 m | 105.9 | 99.2 | **82.9** | 92.3 | 108.5 | 99.4 | **82.7** | 90.7 |
|  | 0.40 m | 106.5 | 99.7 | **83.6** | 93.8 | 109.0 | 99.7 | **83.9** | 91.9 |
|  | 0.28 m | 107.0 | 100.5 | **84.2** | 94.2 | 108.7 | 100.0 | **84.2** | 92.6 |
|  | 0.20 m | **110.1** | 103.6 | **84.4** | 95.3 | **111.1** | 102.6 | **84.4** | 93.5 |
|  | 0.14 m | **112.2** | 106.0 | **86.0** | 97.2 | **112.7** | 105.0 | **86.1** | 95.7 |
|  | 0.10 m | **115.5** | **110.1** | **86.3** | 98.1 | **116.0** | 108.8 | **86.4** | 96.3 |
|  | 0.07 m | **117.2** | **112.6** | **87.9** | 100.4 | **117.3** | **111.0** | **87.8** | 98.3 |
| Scots pine, 40 years | 0.80 m | 98.1 | 93.7 | 99.4 | 90.0 | 97.9 | 94.2 | 98.9 | 91.1 |
|  | 0.57 m | 97.5 | 92.4 | 96.6 | 90.9 | 97.7 | 92.6 | 94.5 | 90.6 |
|  | 0.40 m | 98.2 | 91.9 | 96.0 | 94.1 | 98.1 | 92.0 | 95.3 | 94.9 |
|  | 0.28 m | 95.2 | **87.5** | 93.3 | 95.6 | 97.9 | 90.6 | 92.1 | 96.0 |
|  | 0.20 m | 96.6 | 90.0 | 91.5 | 96.6 | 99.1 | 92.9 | 90.9 | 96.8 |
|  | 0.14 m | 100.6 | 94.4 | 90.9 | 96.9 | 102.4 | 96.8 | **89.9** | 97.3 |
|  | 0.10 m | 104.7 | 99.0 | 91.1 | 98.6 | 105.7 | 100.6 | 90.4 | 99.3 |
|  | 0.07 m | 107.7 | 102.4 | 90.5 | 98.3 | 108.1 | 103.3 | **89.8** | 98.9 |
| Oregon white oak, 40 years | 1.13 m | **110.9** | **111.2** | 94.8 | 97.9 | **110.4** | **111.0** | 94.3 | 97.8 |
|  | 0.80 m | 109.1 | 109.9 | 98.9 | 102.6 | 109.3 | 109.8 | 98.2 | 102.1 |
|  | 0.57 m | 109.1 | 107.9 | 95.0 | 98.1 | **110.8** | 109.8 | 95.8 | 99.3 |
|  | 0.40 m | 107.7 | 106.8 | 97.7 | 100.9 | 108.9 | 108.2 | 97.6 | 100.6 |
|  | 0.28 m | 108.2 | 106.5 | 99.2 | 101.2 | 109.4 | 108.1 | 99.5 | 101.7 |
|  | 0.20 m | 106.9 | 105.4 | 97.7 | 99.4 | 107.8 | 106.7 | 98.0 | 99.7 |
|  | 0.14 m | 106.3 | 104.9 | 97.6 | 99.0 | 107.2 | 106.0 | 97.9 | 99.3 |
|  | 0.10 m | 105.6 | 104.7 | 97.1 | 99.0 | 106.5 | 105.7 | 97.5 | 99.3 |
|  | 0.07 m | 105.3 | 104.1 | 96.4 | 97.4 | 106.1 | 105.0 | 96.7 | 97.6 |
| Silver birch, 40 years | 1.60 m | 101.8 | 103.3 | 104.9 | 107.8 | 101.8 | 103.3 | 103.4 | 107.1 |
|  | 1.13 m | 107.3 | 108.3 | 103.4 | 103.4 | 107.6 | 108.7 | 102.6 | 102.7 |
|  | 0.80 m | 103.5 | 104.6 | 102.0 | 105.9 | 104.3 | 105.6 | 101.2 | 105.4 |
|  | 0.57 m | 106.0 | 106.3 | 100.5 | 102.9 | 107.3 | 107.4 | 100.5 | 102.7 |
|  | 0.40 m | 106.1 | 105.7 | 100.5 | 102.1 | 106.8 | 106.7 | 100.3 | 101.8 |
|  | 0.28 m | 106.8 | 105.1 | 100.1 | 99.7 | 107.6 | 106.3 | 100.2 | 99.9 |
|  | 0.20 m | 107.3 | 105.0 | 99.4 | 97.8 | 107.8 | 105.9 | 99.3 | 97.7 |
|  | 0.14 m | 107.3 | 104.6 | 100.1 | 97.9 | 107.9 | 105.5 | 100.3 | 97.9 |
|  | 0.10 m | 107.3 | 105.0 | 100.9 | 99.0 | 107.8 | 105.7 | 100.9 | 99.0 |
|  | 0.07 m | 106.9 | 105.2 | 102.0 | 100.8 | 107.4 | 105.7 | 102.1 | 100.7 |
| Yoshino cherry, 40 years | 0.80 m | 105.7 | 105.7 | 98.8 | 102.7 | 104.2 | 104.4 | 96.6 | 100.8 |
|  | 0.57 m | 92.0 | 92.7 | 93.1 | 96.2 | 96.1 | 96.8 | 90.8 | 94.9 |
|  | 0.40 m | 100.2 | 101.1 | 97.4 | 101.5 | 100.4 | 101.3 | 95.6 | 99.5 |
|  | 0.28 m | 97.5 | 97.6 | 96.3 | 99.3 | 99.9 | 100.1 | 94.2 | 97.5 |
|  | 0.20 m | 100.0 | 98.6 | 98.2 | 99.8 | 100.9 | 99.4 | 96.0 | 97.7 |
|  | 0.14 m | 98.9 | 97.1 | 97.7 | 98.7 | 99.9 | 98.0 | 95.2 | 96.3 |
|  | 0.10 m | 98.8 | 96.7 | 98.4 | 98.9 | 100.2 | 97.8 | 96.2 | 96.7 |
|  | 0.07 m | 100.0 | 97.9 | 99.6 | 99.5 | 100.9 | 98.4 | 97.4 | 97.3 |

A spruce of 9 years, in the software renderer that CI uses, reads 98.1 | 87.3 % at 0.28 m and 101.3 | 90.9 % at 0.20 m; with `WebGPURenderer`'s shaders 98.4 | 87.5 and 101.2 | 90.1 %. On the card, before and now: 0.28 m 108.3 | 85.0 and 103.7 | 89.3 %, 0.20 m 111.6 | 86.0 and 106.4 | 94.2 %.

## What is still more than 10 % off

- **Spruce, 0.10 and 0.07 m**: up to 13 % too bright with the sun. It was 16 to 17 % before, so this is old, not new.
- **Spruce with `WebGPURenderer`**, 25 years at 0.80 and 0.57 m, 40 years at 1.60 m: 10 to 12 % too dark against the sun.
- **Young spruce, 0.28 m**: 13 % too dark against the sun.
- **Pine, 0.28 m**: 12 % too dark with the sun.
- **Oak, 1.13 m**: 11 % too bright with the sun, as before.

The host accepted these for 0.6.0. `three-steps.mjs` names each with its own bound just past the measured value, and holds every other step to 10 %.

## The pine is darker than it was, and why

With the sun the pine went from 95 to 98 % to 87 to 94 % in WebGL, for the steps down to 0.2 m. Against it, from 91 to 99 % to 90 to 97 %. The cause is the shade a group casts on itself (`tree_within`), which takes too much from a pine. With that one factor off and all else as it is now (WebGL, reference read once a tree):

| Step | With the sun, now | without the self-shade | Against, now | without |
|---|---|---|---|---|
| 0.80 m | 93.7 | 103.9 | 90.0 | 99.6 |
| 0.57 m | 92.5 | 102.0 | 91.9 | 102.4 |
| 0.40 m | 91.6 | 100.0 | 94.0 | 103.9 |
| 0.28 m | 87.2 | 94.5 | 96.1 | 105.6 |
| 0.20 m | 89.2 | 95.2 | 96.3 | 103.7 |

Without it every pine step is within 6 %. Nothing was built from this: the spruce needs the factor, so the follow-up has to find what sets it apart from the pine.

## The causes, each shown by a run

1. **A needle's normal is read beside the needle.** A needle is narrower than a pixel, so the card reads its normal past its edge. Against the sun, in a window of 4 m:

   | Pixels a metre | 240 | 480 | 960 | 1920 |
   |---|---|---|---|---|
   | Pine, as three.js reads it | 0.0230 | 0.0210 | 0.0201 | 0.0197 |
   | Pine, inside the needle | 0.0208 | 0.0201 | 0.0198 | 0.0196 |
   | Spruce, as three.js reads it | 0.0169 | 0.0162 | 0.0159 | 0.0159 |
   | Spruce, inside the needle | 0.0157 | 0.0155 | 0.0155 | 0.0158 |

   Both renderers now read it at the centroid.
2. **A coarse step showed too much wood.** Leaves alone and wood alone were right (98 %), the two together were not (88 %). Wood was 26 to 35 % of what a spruce's steps showed and 21 % of what the tree shows. The widths of twigs and leaves are now solved together, so that cover and share of wood are both the tree's.
3. **A group's one leaf leaned otherwise than the leaves it stands for.** Its normals now follow how the group's own blades face. A group with no common side, such as round needles, keeps its own normals.
4. **A group did not shade itself.** Light through it is now dimmed by the share it lets pass.
5. **Few twigs drawn round had smooth normals.** That wood was 21 % too dark with the sun and three times too bright against it. Below 512 twigs a step, and on the leader, they are flat-sided: 12 vertices a twig instead of 6, the same 6 triangles.

## How sharp, and from where, the tree is read

- The 25-year spruce at 0.8, 0.57 and 0.4 m reads 88.9, 88.5 and 89.9 % against a tree drawn at 240 pixels a metre and 92.2, 91.7 and 93.2 % at 480. Half as sharp makes a good step look too dark.
- Until the second review the test read the tree once, from its farthest view. That made the 0.10 m spruce step 115.2 % where it is 110.7 %. The self-shade table above and the young spruce's card figures still have that reference; down to 0.2 m it moves a reading by 2.5 points at most.

## The bare tree

The browser test's bare oak is now a tree built in midwinter (`displayPhase = 0`). This is not a loosened test. The old one took a summer tree and left out the leaves of its steps, a tree no game can ask for, whose wood is thinner because leaves cover the rest: it covers 85 to 98 %. The winter tree is held to the same bars and covers 98 to 101 %, and it is the same on master. Its top may be 4 pixels off at 0.57 m, as it is on master.

## Time and size

- **Frame, 4,450 trees at 2560 × 1440.** WebGL from high up 11.2 ms before and now, on the ground 13.6 and 13.6, walking about 15 and 15. WebGPU from high up 10.5 and 11.0, on the ground 14.2 and 14.5.
- **Making the steps.** All trees together 3 % faster: spruce 8, pine 12, oak 23, cherry 11 % faster, birch 10 % slower. Young trees take longer: spruce 16, cherry 15, birch 24, a 12-year oak 40 % (35 to 49 ms).
- **Wasm** 1,657,848 of 2,000,000 bytes.

WebGPU is thus up to half a millisecond a frame slower, which R4 did not ask for.

## The edge of the sun's shadow map

With the example's map, 70 m to each side, the arc shows from the high camera. With the map the README describes, 244 m to each side, it is gone, for 2 ms more a frame (13.0). The example keeps its map; the README says how to set the wider one.

## Pictures

From the high camera, 2560 × 1440, looked at by the builder.

- `high-before.jpg`: the crowns are peppered with dark twigs.
- `high-after.jpg`: calmer and nearer to full detail, no arc (the README's shadow map).
- `high-few-before-after-full.jpg`: a tenth of the trees, before, after and in full detail.

## Not run here

Both halves of the gate, by the host's decision: they run once on the release branch (#381). `test:three -- --newest` and `test:bindings` run in CI. `npm run test:three` passed as a whole with the accepted spruce. With this branch's older preset the 9-year spruce reads 110.5 % at 0.28 m against the sun and fails until #380 is in.
