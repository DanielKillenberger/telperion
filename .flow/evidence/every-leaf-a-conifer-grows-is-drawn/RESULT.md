# Every leaf a conifer grows is drawn: result

## Correction, 28 Dec 2026

The shares below and in `BASE.md` rest on a miscounted leaf area. `AREA.md` has the corrected table. The Scots pine draws 73 / 79 / 87 % of its leaf at 12 / 30 / 60 years, not 33 / 36 / 40. The other losses stand: weeping willow 52 / 67 / 70, dawn redwood 8 / 10 / 15, Japanese larch 13 / 17 / 22. Of 179 library species, 100 are under 98 %.

## Before any change (R1)

28 Dec 2026, on a681a9888. `BASE.md` has every species. The share is the leaf area drawn over the leaf area the grower counted, one side of each leaf, at full leaf whatever the day. The tool is `cargo run --profile ci -p telperion-core --example leaf_drawn`; 144 shipped trees take 5 s on 4 cores and 570 library trees 18 s on 8.

- Shipped species: seeds 1 to 4. Library species: their own seed, once.
- The library species are the 190 families of 23 Dec (`species/two-hundred`, d46426b44). Four rows retired since (`crownClearFrac`, `crownClearStrength`, `limbLift`, `divergence`) and all bark rows are taken out, and rows added since stand at the baseline's value. So their form may differ a little from the tree seen in December.

The last column of the tables splits the loss by the step of the packer that causes it. The steps multiply, and each is given at its worst age, so they do not add up to the share.

| Word | What the packer does |
|---|---|
| no twig | A needle shoot gets one place per shoot length of twig. Shoots past that are dropped (`allocate_conifer_spans`). |
| twig too short | A shoot whose twig is too short for it is dropped. |
| shrunk | A shoot is made smaller to fit a short twig, or to make room for its neighbours, and nothing makes up the area (`fitted_scale`, `sc.min(cap)`). |
| short twigs | A species with short twigs has fewer leaves (host, 23 Dec 2026). |
| tip tuft | `apicalTuft` makes leaves at free tips smaller (kept on purpose, host, 23 Dec 2026). |
| bare twigs | `cauline` below 1 leaves that share of the twigs bare. |
| bare foot | `basalShedding` bares the foot of the plant. |

## After the change (R2, R3)

28 Dec 2026. A leaf's area is read from its outline and each limb draws the leaf it grew. On-purpose rows are off in the library count, as they leave leaf out by the host's decision.

| | trees | least drawn | most drawn |
|---|--:|--:|--:|
| Shipped species, 5 to 60 years | 44 | 99.9 % | 100.1 % |
| Library species, 12 and 30 years | 358 | 99.9 % | 100.5 % |

Measured again on the joined base 16b8fcf55: the same.

`tests/leaf_drawn.rs` holds 98 to 102 % for every shipped species at 5, 12, 30, 60 and 100 years. It failed on the base.

## Rows (R4)

No physiology row moved.

- Scots pine: needle 1.5 mm wide, 1.8 before. The crown stays open; no form row had to move.
- Norway spruce: needle 1.5 mm wide, 2.8 before the area was read from the outline; `forwardLean` 0.5 for 0.67.
- Dawn redwood: none. An earlier picture showed it brown because the test copy had lost the tree's colours; with them it is as green as the photograph.

## Cost (R5)

Seed 7, base 8b6dbf2f5 against the finished change. Build times are from a busy machine.

| Tree | Shoots | All steps, MB | Build, ms |
|---|--:|--:|--:|
| Scots pine 12 | 620 → 992 | 0.14 → 0.14 | 204 → 216 |
| Scots pine 30 | 3,864 → 7,040 | 0.99 → 1.00 | 251 → 293 |
| Scots pine 60 | 22,075 → 37,178 | 4.80 → 4.85 | 772 → 953 |
| Norway spruce 40 | 111,456 → 167,759 | 12.60 → 12.63 | 1,564 → 2,392 |
| Weeping willow 40 | 173,940 → 269,685 | 9.82 → 9.82 | 1,311 → 2,285 |
| Silver birch 30 | 112,340 → 130,185 | | |
| European beech 30 | 47,352 → 47,508 | | |
| Oregon white oak 30 | 18,121 → 20,896 | | |
| Japanese maple 30 | 23,794 → 47,358 | | 460 → 703 |
| Yoshino cherry 30 | 2,460 → 2,926 | | |
| Dawn redwood 30 | 690,422 → 779,879 | 21.0 → 18.5 | 5,370 → 7,141 |
| Japanese larch 30 | 96,238 → 217,238 | 3.94 → 3.76 | 754 → 1,600 |

The steps' triangles move by 1 to 3 % for most and by 15 % for the maple, under the quarter that would have gone to the host. A tree drawn whole has more triangles by the ratio of its shoots, times what a finer needle saves. A wood of eight young trees was counted on 16b8fcf55: from the ground at the finest the lit pass has 10.7 million vertices for 6.6 and costs what "Cost on the card" below says. The Wasm grows by 9,253 bytes, to 1,981,004 of 2,000,000.

## A first step out of a species

A millionth of the way from one species to another moved the placements by up to 68 times. The leaf was right each time; four older switches answered to the first trace of a row. Each now works by degree:

| switch | what it did | now |
|---|---|---|
| a trace of `rosetteFronds` or `rosetteLeafCap` | placed every needle alone | a shoot carries less of its leaf as whole fronds take it over |
| `leafletCount` 1.999999 | made a pair of needles one | the leaflet that begins is built at its size, its length and width by the fraction, so it adds its own leaf and no more |
| a trace of `acanthophylls` | made a whole needle a spine | the last spine comes in by its size |
| a trace of a frond | put `axillaryFlush` out | it fades with the shoots' share |

Placements at 25 years, the species' own and a millionth of the way on:

| from → towards | before | now |
|---|---|---|
| Norway spruce → date palm | 75,994 → 5,143,647 | 75,994 → 75,967 |
| Scots pine → date palm | 4,549 → 563,352 | 4,549 → 4,530 |
| Scots pine → Oregon white oak | 4,549 → 7,883 | 4,549 → 4,554 |
| Weeping willow → date palm | 107,255 → 57,347 | 107,255 → 108,090 |

A frond among shoots holds its own leaf in too many small blades, for the tree has one element: `a-frond-among-shoots-is-drawn-with-its-own-leaflets`. Fronds on bare twigs keep their own.

The leaf drawn stays at 100.0 % of the leaf carried. A younger spruce with 24 m² of leaf, walked from no frond to one, goes through 8,505, 13,984 (0.4), 41,503 (0.8), 161,057 (0.95) and 610,675 (0.99) to 584,462 placements. Beside fronds a needle keeps the area of its own blade: a reviewer's frond among shoots held 19 times its leaf before that. Trees whose rows are whole are unchanged byte for byte: 12 shipped species, 183 library trees (11 palms, the two-needle pines), two ferns and two tree ferns.

The field's plan and the placed leaves agree by cell: at 30 years on 8 cells a side 1 to 3 % of the leaf lies in another cell, cherry 9 %, date palm 7 %, willow 12 % (`tests/leaf_drawn.rs`). Leaves strewn evenly over the crown would be 62 to 70 % off. Their number is not comparable, since the plan reckons with a nominal leaf.

## Cost on the card

RTX 3080, 1920×1080, 28 Dec 2026. Before is master at 39765fc80, after is b428f58fc.

Our own forest, 48 Norway spruces of 20 to 60 years 8 m apart, median of 60 frames, mean of two runs. **A stand of spruces is 5 to 7 % slower and takes 10 to 13 % more of the card's memory.**

| seen from | before | after | | triangles | card memory |
|---|---|---|---|---|---|
| eye height in the stand | 37.4 ms | 39.3 ms | +5 % | 74.3 → 76.0 M | 668 → 754 MB |
| eye height at its edge | 53.6 ms | 57.1 ms | +6 % | 124.9 → 121.0 M | 805 → 882 MB |
| above, 90 m | 3.56 ms | 3.80 ms | +7 % | 3.18 → 3.38 M | |

A small mixed wood of eight young trees (`forest/cost_tests.rs`), before against the head joined with #500, two runs each: **from the ground at the finest 4.5 ms for 3.6, +25 %** (3.49 and 3.72 before, 4.50 and 4.51 after; 10.7 million vertices lit for 6.6), as a forest begins 2.5 ms for 2.3, +11 %, from high 0.75 ms for 0.74.

Three.js, `bench:game`'s map of 3,788 spruces with two near views added, colour and shadow together: no change that can be measured, since its steps are cut to an error in pixels.

| seen from | before | after | triangles |
|---|---|---|---|
| eye height | 2.558 ms | 2.559 ms | 9.91 → 10.04 M |
| 25 m | 0.822 ms | 0.811 ms | 3.24 → 3.35 M |
| 60 m | 1.344 ms | 1.310 ms | 5.94 → 6.03 M |
| 150 m | 1.761 ms | 1.745 ms | 6.98 → 7.13 M |

Its meshes take 38.9 MB for 38.5.

## Look (R6)

- Scots pine 30: leaf covers 7.3 % of the picture for 6.9 % today; from 3 m 20.5 for 21.3 %. Few twig ends are bare.
- Norway spruce 40: from 3 m near equal. From afar wood covers 2.4 % of the picture for 1.8 % today, on the lowest boughs. Today's tree draws 9 % more leaf than it carries.
- `conifers.jpg`: the 22 library conifers whose drawn leaf changes by more than a tenth, today and after, 30 years, seed 7, from the least drawn to the most.
- **Eight of them drew 16 to 49 % more than they carry and are thinner now.** The giant sequoia, the coast redwood, the sugi, the western red cedar and the hinoki show more brown twig. The surplus leaf had hidden a gap in their rows: `/material/shootRadius` was 0, so no wood of theirs was young and every twig took the bark's brown, where scale leaves really cloak it. With it at 0.005 and the shoot in the leaf's colour the twigs are green and the crowns read closed (host, 28 Dec 2026). Those rows go to the series that makes the conifers again; the library is not written here, and the tree maker's guides now say it in a line.
