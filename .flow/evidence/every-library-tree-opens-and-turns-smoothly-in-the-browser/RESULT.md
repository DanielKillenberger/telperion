# Result: every library tree opens and turns in the browser

23 Dec 2026. Mac: M3 Max, headless Chrome with WebGPU, 1440 x 900 at density 2, production build. Milliseconds a picture while turning, median. Chrome paces pictures at 60 a second, so numbers step by about 17.

**Shoots, compound leaves and flowers now have the steps they lacked.** The five trees that lost the graphics device on current master draw and turn; the worst turned at 2 s a picture and now takes 0.1 s. 19 of the 190 species measured are still clearly over 50 ms.

## R2: the trees that crashed, three runs each (edd48261, load 2.0 to 2.9)

| Tree | Before | After |
|---|---|---|
| 70 French tamarisk | device lost | 83, 83, 84 |
| 150 Monterey cypress | device lost | 83, 84, 84 |
| 151 Western red cedar | device lost | 85, 92, 84 |
| 152 Hinoki cypress | device lost | 67, 67, 67 |

No run lost the device. The first picture takes up to 0.4 s, 2 s in one cold run.

## R3: what stays over 50 ms

All 190 species with a family file and 11 built-in trees were turned once on a build of ee164952d; outliers were measured again on 7e1347e97 at load 5 to 10. On edd48261, at load 3 to 4, the cedar, the krummholz pine and the gorse read 100, 67 and 99 again. "Before" is the one run in `STUDIO.md` on `species/two-hundred`.

| Tree | Before | After |
|---|---|---|
| 135 Cedar of Lebanon | over 1000, later device lost | 100 |
| 20 Common gorse | 979 | 99 |
| 151 Western red cedar, 150 Monterey cypress, 70 French tamarisk | device lost | 84, 84, 83 |
| 121 European rowan | 198 | 83 |
| 40 Bridalwreath spirea | 165 | 83 |
| 152 Hinoki cypress | device lost | 67 |
| 132 Alpine krummholz pine | 2039 | 67 |
| 164 English yew | 371 | 67 |
| 189 Tamarind | 237 | 67 |
| 161 Deodar cedar, 138 Southern live oak, 93 Silver wattle | 91, 91, 91 | 67, 66, 67 |
| 75 Japanese flowering crabapple, 79 Southern magnolia, 133 Moreton Bay fig | 73, 73, 73 | 67, 66, 65 |
| 8 Mountain mugo pine | 55 | 66 |
| 22 Common hawthorn | 90 | 53 |

17 more sit at 50.0 to 50.4, on the edge of a pacing step (1, 5, 6, 7, 53, 54, 66, 72, 87, 96, 104, 106, 114, 118, 149, 180, 197). Built in: Laurelin 65 in that sweep (master 83) and Telperion 67, then 33 on edd48261; Scots pine 33, Yoshino cherry 33 and Norway spruce 48 on edd48261.

**Why.** Each still draws tens of millions of leaf triangles at a size where the next coarser step would show: the cedar 103 million, the red cedar 70. The mugo pine is a step slower than its one earlier run, because a long needle now counts as wide sooner; its needles would otherwise look broad.

**Not measured:** 136 Great Basin bristlecone pine (109 ms before) has no family file in the archive.

**One loss seen.** The tamarind lost the device once in a sweep of an earlier build (f6ab40532), on a loaded machine. It did not in the full sweep after, nor alone.

**On the last code** (d0e3a14a6, with #336, #340 and #341, load 2.4 to 4.7), once each: 135 103, 132 66, 20 83, 70 84, 150 83, 151 83, 152 66, 83 50, Scots pine 34, Norway spruce 48, Yoshino cherry 33, date palm 17. No run lost the device.

## Where the threshold comes from

A step is used while no blade is more than half a pixel off, a long needle a quarter. Half a pixel was the rule `select.wgsl` had. The price of a finer one, in ms, on an earlier build:

| Threshold | 132 krummholz | Scots pine | 135 cedar |
|---|---|---|---|
| 0.5 | 50 | 33 | 67 |
| 0.35 | 65 | 33 | 82 |
| 0.25 | 85 | 34 | 96 |

The long needle's quarter pixel took the cedar from 68 to 99 afterwards.

## R4: the picture

- Master and this branch were drawn natively from one camera, since master loses the device in Chrome on five of them: 150, 151, 152, 135, 132 and 20 from ten distances each, 70 from three. Whole and near pairs of 70, 132, 135, 150, 151 and 152 were looked at and match (`western-red-cedar.jpg`, `cedar-of-lebanon.jpg`: master, now, master near, now near). Gorse, Scots pine and Yoshino cherry were compared in Chrome on an earlier build.
- **A difference remains in numbers.** Mean colour of the plant stays within 5 of 255 on most, up to 6 lighter on Monterey cypress and up to 7 darker on gorse at some distances.
- `element_steps.rs` holds six plants to the finest level: covered area within 2 % (the test allows 5 %), colour within 6 % over three suns.
- **A shoot from every side.** The steps hid the right sky on average but, on the Norway spruce, only 0.82 of the full shoot from 45°, and 1.13 from the other side: each round needle's blade was turned by the angle the needles themselves stand by. With another turn the middle steps cover 0.98 to 1.00 at 45° and 0.99 to 1.00 on average from 5 to 20 m, 0.94 from the worst side; a core test holds it. Beyond that the cheapest two levels are drawn, which are master's.
- 14 library flowers gain the owner's card below 4 px (6, 21, 22, 23, 39, 55, 56, 69, 78, 104, 126, 186, 191, 196): their finest level is measured now, not a coarser one.

## R5, R6

- A lost device is told in plain words on the Studio, landscape and gift pages, and **Retry build** or another tree starts afresh.
- No species, tree size or cap is named in the rule.

## R7: RTX 3080

`rtx3080.md`, on 9ae5ab957, before the last colour work and the long-needle rule, which may cost the pines and cedars a little: tamarisk 500 to 50, Monterey 3067 to 50, red cedar 1212 to 33-50, Hinoki 3004 to 33-36, Cedar of Lebanon 622 to 50, krummholz 269 to 33, gorse 266 to 50, Scots pine 33 to 17, cherry 17 to 17, spruce 49 to 33. Opening takes 5 to 12 s on both builds and no run lost the device. The tamarisk has one frame of 3 to 7 s while opening, on both.

## Cost elsewhere

- **Growing.** In the browser, ms before to now: krummholz 1166 to 1463, gorse 356 to 370, Cedar of Lebanon 2311 to 2820, Scots pine 575 to 631, spruce 589 to 638, cherry 379 to 394. The before is an older master, now was read at load 6 to 8, and #333 and #335 are in the difference too. Natively, where wood and leaves are built side by side, against today's master: krummholz 603 to 657, gorse 109 to 120, cedar 1937 to 2017, red cedar 2112 to 2180, Scots pine 407 to 407, spruce 361 to 367.
- **Where it goes.** The steps are laid once for each kind of shoot, not for each shoot: 397 ms natively on the cedar's 18,004 scales, 141 on the krummholz pine, 21 on the Scots pine, 11 on the spruce. On the cedar three quarters of it is the search for each step's width, ten tries each. The krummholz pine and the gorse laid them twice, once for a shoot that is only measured; that is gone.
- **To make it cheaper still.** A search that starts from the step before would need about half the tries, some 150 ms on the cedar. Laying the steps after the first picture would need the leaf buffers to be replaced on a tree already shown; until then such a tree would turn as slowly as before. Neither is built.
- GPU buffers: Cedar of Lebanon from 850 to 1670 MB at its peak; the others about the same.
- `telperion.wasm`: 1,436,948 bytes with master up to #341, ceiling 2,000,000.

## The forest

The valley page (256 trees) was run live, in MergeFoundry's browser and scripted in Chrome beside an older master build: trees are promoted while the camera moves, the picture is still after a stop, and pictures in motion took 67 ms at the 95th percentile against 250. The script's own limit of 55 ms fails on both builds on this Mac.

## Unreal

- #336 grows a coarser flower until it covers what the finest does. The cherry's coarser levels now cover 99.7 to 100.8 % of the finest by themselves (77 % before), so the growing, which follows the measured ratio, comes to about 1 and draws no flower too large. `ffi_smoke.cpp` holds both.
- To recook before a release: `M_TelperionDefaultFoliage.uasset` and `M_TelperionDefaultFoliageRt.uasset`, now graph 5.9. A packaged game rejects the shipped older assets until then.
- The Unreal C++ was not compiled here and its picture was not seen.
