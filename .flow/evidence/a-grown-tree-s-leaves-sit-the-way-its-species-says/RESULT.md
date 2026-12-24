# Result: a grown tree's leaves sit the way its species says

24 Dec 2026. Base of every comparison unless stated: the leaf-length branch at `8aba60904`. The desktop was shared, so load stands beside the numbers.

## Pictures

`sheets/`: one JPEG per species, before on the left and after on the right, whole above and close below, 1,200 px a picture. Twelve presets and twenty library species, all at their stored rows. Four species have a second sheet, `-fitted`, with rows fitted by eye.

- The willow's leaves hang. The other broad presets keep their crowns.
- Conifers and palms look as before. Many library conifers carry rows nobody ever read (`forwardLean` 0.05, `leanRise` 1.2); on their needle shoots these give the look they had.
- Frangipani (`cauline` 0.32) now bears its leaves towards the shoot ends, as the species does, and so has fewer.

## Values to choose (owner)

None of these is stored. Poses are from the photographs named in `pilot-ten/NOTES.md` (branch `species/pilot-ten`).

| Species | Stored `upward` / `outward` / `forwardLean` | Fitted | Why |
|---|---|---|---|
| 71 ghost gum | -1 / 0 / -0.2 | -3 / 0 / 0 | old leaves hang straight down; at -1 they only half hang |
| 196 rubber | 0.14 / 0.3 / 0.25 | -0.7 / 0.3 / 0 | three leaflets hang from a long stalk, pointing down and out |
| 111 lime | 0.14 / 0.3 / 0.25 | -0.3 / 0.3 / 0.2 | level to slightly hanging |
| 185 teak | 0.14 / 0.3 / 0.25 | -0.3 / 0.5 / 0.1 | large leaves, out and a little down |

One shipped preset changed its rows, the Norway spruce (`forwardLean` 0.67, `leanRise` 1, `upward` 0.05): they state the angle its needles already had.

## Cost

Leaf count at unchanged `cauline`: the same on every broad species measured (birch: 40,525 shoots of 5 before, 202,625 leaves after). Needle shoots change by less than 1.1 percent.

The build alone (`generation_stages`, 4 threads, 7 rounds, load 6 to 8):

| Tree | Build, ms | Peak, MiB |
|---|---|---|
| silver birch | 149 to 147 | 82.8 to 84.2 (+1.7 %) |
| weeping willow | 233 to 236 (+1.4 %) | 108.6 to 107.8 |
| European beech | 195 to 189 | 136.0 to 135.3 |
| Telperion | 1664 to 1608 | 307.6 to 288.4 |
| ghost gum | 212 to 216 (+2.1 %) | 61.2 to 66.0 (+7.7 %) |
| hawthorn | 479 to 481 | 124.2 to 127.3 (+2.5 %) |
| umbrella thorn | 444 to 340 | 235.5 to 239.3 (+1.6 %) |
| crape myrtle | 158 to 159 | 69.2 to 67.2 |
| pomegranate | 463 to 452 | 170.7 to 173.1 (+1.4 %) |

The host's line of 5 percent stands on birch, willow and beech, and all three keep it. The ghost gum, a small tree with 237,000 more leaf places to hold, is past it by 4.8 MiB. It was 6.4 MiB until its parts were joined in eight rounds.

Studio, medians of three rounds, on the earlier base `18eaa4b17`, load 7 to 22:

| Tree | Opened, ms | Whole, GPU ms | Close, GPU ms |
|---|---|---|---|
| silver birch | 4021 to 4386 (+9.1 %) | 5.3 to 5.5 | 7.2 to 5.7 |
| weeping willow | 4683 to 4482 | 6.1 to 6.1 | 8.7 to 8.0 |
| European beech | 4156 to 4481 (+7.8 %) | 10.2 to 6.7 | 10.5 to 10.4 |

three.js, WebGL, 61 frames, medians of four alternating rounds, load 5 to 8:

| Tree | At 40 m, ms | Close, ms |
|---|---|---|
| silver birch | 3.35 to 6.05 (**+81 %**, past the line) | 3.95 to 5.9 (**+49 %**, past the line) |
| weeping willow | 5.25 to 5.0 | 6.3 to 6.3 |
| European beech | 6.65 to 6.5 | 5.35 to 5.6 (+5 %) |

The birch's own time does not come from the pose, the camera angle, the outline mask, the colours, the order of the leaves or the index size: each was changed alone and the time stayed.

`species_measure` now reads a birch's leaf area six times larger. Five of that is the count; the rest is that it had measured only the first and smallest leaf of each shoot. What is drawn has not grown: the triangles are the same number.

## R8

`species_measure` counts stems that began as side shoots at the ground and reports the thickest, and one leaf shrunk to nothing no longer stops it. Crape myrtle: 6 to 8 stems, 16 to 17 cm at 40 years, 25 cm at 60. Still open: a frangipani that forks just above the ground is refused, because no single stem crosses breast height.
