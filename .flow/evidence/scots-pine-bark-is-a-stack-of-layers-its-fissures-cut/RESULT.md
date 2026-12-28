# Result: Scots pine bark is a stack of layers its fissures cut

28 Dec 2026, one desktop with an NVIDIA card. Pictures were judged at 1000 × 1000, seeds 1 and 2, trunk at 1.5 m height, age 50.

## What is seen

- At 0.9 m flakes with round edges lie over one another and end at the fissures. The walls show the cut edges of layers. Breaks across a plate are thin lines that slant; no level slot was left on either seed.
- Ochre stands in some faces only. Measured over eight seeds, 7 to 13 % of the faces near the ground are fresh. The test asks for 5 to 16 % on average and less than 25 % on any seed.
- The grain of the faces is seen at 0.9 m and gone at 2.5 m.
- From 2.5 m the fissures' shadows stand, and single layers in the walls run together: a layer is told from the next only where it is three pixels wide.

## Cost, one trunk filling 2560 × 1440

| | from 0.6 m | from 6 m |
|---|---|---|
| Scots pine before | 6.0 ms | 3.8 ms |
| Scots pine now | 8.2 ms | 4.6 ms |
| London plane | 5.2 to 5.7 ms | 2.4 to 2.5 ms |

The rounds of review added nothing that could be measured: old and new read 8.9 ms side by side while the card was busier. The aim was 7.5 ms. The host accepted 8.2 ms as measured (28 Dec 2026). Without the flakes and the walls the same trunk takes about 6.0 ms; the flakes are about 1.1 ms of the rest and the walls 0.6.

## Cost, a wood of 64 pines, whole frame at 2560 × 1440

| | trunk at 0.6 m | from 3 m | from 20 m |
|---|---|---|---|
| Before | 45.1 ms | 53.6 ms | 90.4 ms |
| Now | 55.1 ms | 64.5 ms | 96.9 ms |
| More | 22 % | 20 % | 7 % |

Other programs kept the machine busy during these runs. An earlier pair on the same day gave 44.0, 52.4 and 87.9 ms before, and 52.0, 62.7 and 97.4 ms with an earlier state of the bark.

## Checks

- London plane, dawn redwood, silver birch and European beech draw the same bytes as before at 0.9 m and 2.5 m, and so does a pine that states its old rows.
- Close bark shows at most 34 lone pixels in 10,000 in the Studio and in a forest; the limit is 50. Black pixels at the trunk's foot, where the deepest fissures lie, are 186 in 10,000; the limit is 200.
- `bark_plates`, `bark_marks`, `bark_relief` and `height_bark` pass.
- three.js, headless Chromium, WebGL and WebGPU, seed 42: the first look showed rows of pale beads in the fissures. The map held a false crest along every fissure's floor, which the Studio drew as a thin pale line. It is gone in all of them, and `no_crest_runs_along_a_fissures_floor` holds it.
- `dist/three-marks.js` is 48,355 bytes, 36,814 before the layers. It would be 65,452 had text told twice not been taken out.
- Live in the browser: the render check passes with all 11 species. The landscape check found that its first tree came late: with the driver's shader cache empty, 11 to 13 s against 6 to 9 without this change. The program that makes the bark's map held the old bark's whole sum twice. With it once the first tree comes after 7.3 s against 6.5 to 7.1, and the map is the same to the byte.

## Weaknesses left

- A trunk at a furrow of 0.19, the middle between smooth and layered, shows pale level bands where shallow fissure floors lie. It reads as bark, though less so than the pine. No shipped species stands there.
- The mean wall that far trunks show is a fixed shade, not one that follows the sun.
- three.js draws from a map of 512 texels a side unless told otherwise, half the Studio's. Close up some fissures' lips show fine teeth. `maps: 1024` halves the texel.
- One layered tree in a forest puts the layered shader on all of that forest's wood, so other trees there cost more.
- A forest with a tree that sheds compiles its wood shader for 5 to 8 s the first time, where shedding alone took 3.5 to 6.5. A shader with one call for a limb and its bearer took 4 s, but drew a plane's bark up close 48 % slower and a pine's 5 %, so it was left out.

## The mesh of a hardly furrowed trunk (28 Dec 2026)

The drawing tests found that a pine trunk with a furrow strength of 0.16 moved its mesh by 0.55 mm, over the bar of 0.5 mm. Wider ridges (0.085 m for 0.06 m) gave 0.07 mm of the rise from master's 0.43 mm; the layers' map, which holds its deepest fissures wherever it is read, gave 0.05 mm. On layered bark the share the mesh carries now fades with the furrow.

| Largest lift, one ring at 1.5 m | furrow 0.16 | upper trunk | low trunk |
| --- | --- | --- | --- |
| master's pine | 0.427 mm | 8.992 mm | 18.766 mm |
| before | 0.554 mm | 7.952 mm | 15.828 mm |
| after | 0.057 mm | 7.952 mm | 15.828 mm |

Two pines at 0.9 m, 2.5 m and 9 m up, a pine in a forest, and plane, redwood, birch and beech draw the same bytes as before. Between 0.16 and 0.24 more of the relief is left to the ray; no shipped tree stands there.
