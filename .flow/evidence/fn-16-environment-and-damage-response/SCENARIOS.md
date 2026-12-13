# fn-16 scenarios: a wall beside the tree, and its top cut off

R14's record. Each of the six natural presets is grown twice from one starting specimen at seed 1001, once left alone and once given an event, and both are measured 1, 2, 5 and 15 years on. `sheets.sh` beside this file runs it all again: the example `crates/telperion-render/examples/environment_scenarios.rs` prints these tables and renders the panels, and `montage` lays each preset's eight out as one sheet. Run on 13 Dec 2026 at the `ci` profile, on an NVIDIA GeForce RTX 3080.

## Event histories

| scenario | starting specimen | event | then |
|---|---|---|---|
| wall | the preset at year 10, open sky | `set_occluders`: one opaque wall, its face 3 m from the trunk on +X, 8 m tall, 20 m long, 0.5 m thick | grown to year 25 |
| top cut | the preset at year 25, open sky | `cut`: everything at or above half the drawn height | grown to year 40 |

Before each event the two specimens' crown summaries are asserted equal, so every difference below follows the event.

## Metrics

Each cell is `left alone / with the event`. Height is the top of the drawn mesh's bounds. Leaf area, crown radius and the crown centre's offset toward the wall (+X) are the session's `crown_summary`.

| scenario | years on | height m | leaf area m² | crown radius m | centre x m |
|---|---|---|---|---|---|
| ordinary, wall | +1 | 4.90 / 4.82 | 12.3 / 11.6 | 0.55 / 0.54 | +0.03 / +0.02 |
| ordinary, wall | +2 | 4.87 / 4.87 | 14.1 / 12.8 | 0.61 / 0.59 | +0.03 / +0.01 |
| ordinary, wall | +5 | 5.79 / 5.52 | 20.5 / 16.9 | 0.82 / 0.78 | +0.02 / -0.02 |
| ordinary, wall | +15 | 9.22 / 8.42 | 51.6 / 38.7 | 1.71 / 1.49 | -0.04 / -0.10 |
| ordinary, top cut at 4.61 m | +1 | 9.58 / 5.40 | 55.7 / 37.0 | 1.81 / 2.36 | -0.05 / -0.10 |
| ordinary, top cut at 4.61 m | +2 | 9.66 / 5.67 | 60.2 / 45.0 | 1.90 / 2.61 | -0.05 / -0.09 |
| ordinary, top cut at 4.61 m | +5 | 10.41 / 6.55 | 74.2 / 61.7 | 2.20 / 3.35 | -0.07 / -0.11 |
| ordinary, top cut at 4.61 m | +15 | 13.13 / 9.10 | 134.9 / 119.2 | 3.18 / 5.11 | -0.05 / -0.24 |
| oregon-white-oak, wall | +1 | 6.24 / 6.18 | 19.4 / 18.6 | 0.91 / 0.89 | +0.14 / +0.13 |
| oregon-white-oak, wall | +2 | 6.19 / 6.18 | 22.7 / 21.2 | 1.06 / 0.99 | +0.13 / +0.13 |
| oregon-white-oak, wall | +5 | 7.97 / 7.78 | 31.9 / 27.9 | 1.42 / 1.29 | +0.11 / +0.09 |
| oregon-white-oak, wall | +15 | 11.74 / 11.48 | 72.9 / 61.5 | 2.58 / 2.28 | -0.01 / -0.14 |
| oregon-white-oak, top cut at 5.87 m | +1 | 12.50 / 6.50 | 79.7 / 48.1 | 2.69 / 3.25 | -0.03 / +0.10 |
| oregon-white-oak, top cut at 5.87 m | +2 | 12.79 / 6.67 | 85.2 / 57.3 | 2.87 / 3.32 | +0.00 / +0.11 |
| oregon-white-oak, top cut at 5.87 m | +5 | 13.66 / 7.51 | 106.4 / 82.8 | 3.23 / 3.65 | +0.03 / +0.08 |
| oregon-white-oak, top cut at 5.87 m | +15 | 16.64 / 10.04 | 187.6 / 145.4 | 4.35 / 4.94 | +0.14 / -0.09 |
| norway-spruce, wall | +1 | 3.29 / 3.24 | 15.9 / 14.8 | 0.46 / 0.45 | +0.01 / +0.01 |
| norway-spruce, wall | +2 | 3.57 / 3.49 | 19.9 / 17.3 | 0.50 / 0.49 | +0.01 / +0.00 |
| norway-spruce, wall | +5 | 4.61 / 4.36 | 32.7 / 24.2 | 0.70 / 0.64 | +0.00 / -0.02 |
| norway-spruce, wall | +15 | 8.64 / 7.72 | 143.4 / 84.9 | 1.62 / 1.31 | +0.01 / -0.09 |
| norway-spruce, top cut at 4.32 m | +1 | 9.07 / 4.79 | 160.7 / 120.5 | 1.73 / 2.14 | +0.01 / -0.00 |
| norway-spruce, top cut at 4.32 m | +2 | 9.49 / 4.88 | 179.6 / 148.3 | 1.83 / 2.44 | +0.01 / -0.00 |
| norway-spruce, top cut at 4.32 m | +5 | 10.85 / 6.04 | 241.5 / 224.7 | 2.16 / 3.27 | +0.01 / -0.02 |
| norway-spruce, top cut at 4.32 m | +15 | 15.48 / 9.49 | 512.8 / 574.3 | 3.29 / 6.25 | +0.04 / +0.00 |
| european-beech, wall | +1 | 4.68 / 4.65 | 33.0 / 28.8 | 1.07 / 1.14 | -0.04 / -0.06 |
| european-beech, wall | +2 | 4.82 / 4.75 | 39.9 / 34.6 | 1.20 / 1.23 | -0.04 / -0.08 |
| european-beech, wall | +5 | 5.92 / 5.72 | 64.0 / 52.5 | 1.53 / 1.49 | -0.07 / -0.11 |
| european-beech, wall | +15 | 8.94 / 8.51 | 189.3 / 137.1 | 2.73 / 2.59 | -0.13 / -0.31 |
| european-beech, top cut at 4.47 m | +1 | 9.25 / 5.03 | 205.1 / 153.3 | 2.85 / 3.35 | -0.13 / -0.23 |
| european-beech, top cut at 4.47 m | +2 | 9.56 / 5.42 | 221.8 / 179.5 | 2.99 / 3.62 | -0.12 / -0.23 |
| european-beech, top cut at 4.47 m | +5 | 10.24 / 6.11 | 276.3 / 245.2 | 3.37 / 4.26 | -0.12 / -0.23 |
| european-beech, top cut at 4.47 m | +15 | 13.39 / 8.89 | 486.6 / 503.0 | 4.66 / 6.28 | -0.05 / -0.31 |
| silver-birch, wall | +1 | 6.05 / 5.95 | 12.6 / 12.1 | 0.52 / 0.52 | +0.04 / +0.04 |
| silver-birch, wall | +2 | 5.95 / 5.84 | 15.0 / 14.0 | 0.59 / 0.57 | +0.04 / +0.03 |
| silver-birch, wall | +5 | 7.76 / 7.32 | 23.5 / 20.1 | 0.84 / 0.77 | +0.00 / -0.01 |
| silver-birch, wall | +15 | 12.67 / 11.64 | 68.4 / 53.4 | 2.01 / 1.76 | -0.14 / -0.18 |
| silver-birch, top cut at 6.33 m | +1 | 12.91 / 6.96 | 74.2 / 54.2 | 2.13 / 2.71 | -0.15 / -0.11 |
| silver-birch, top cut at 6.33 m | +2 | 13.42 / 7.38 | 80.6 / 67.8 | 2.26 / 3.00 | -0.16 / -0.12 |
| silver-birch, top cut at 6.33 m | +5 | 14.72 / 8.45 | 101.4 / 94.2 | 2.66 / 3.67 | -0.19 / -0.14 |
| silver-birch, top cut at 6.33 m | +15 | 18.28 / 12.47 | 186.7 / 193.6 | 3.92 / 5.70 | -0.27 / -0.23 |
| date-palm, wall | +1 | 10.03 / 10.04 | 118.0 / 118.0 | 0.32 / 0.32 | -0.11 / -0.11 |
| date-palm, wall | +2 | 11.03 / 11.02 | 118.0 / 118.0 | 0.32 / 0.32 | -0.13 / -0.13 |
| date-palm, wall | +5 | 11.41 / 11.41 | 118.0 / 118.0 | 0.32 / 0.32 | -0.23 / -0.23 |
| date-palm, wall | +15 | 16.04 / 16.04 | 118.0 / 118.0 | 0.32 / 0.32 | -0.47 / -0.48 |
| date-palm, top cut at 8.02 m | +1 | 16.45 / 6.83 | 118.0 / 0.0 | 0.32 / 0.00 | -0.50 / +0.00 |
| date-palm, top cut at 8.02 m | +2 | 17.38 / 6.83 | 118.0 / 0.0 | 0.32 / 0.00 | -0.52 / +0.00 |
| date-palm, top cut at 8.02 m | +5 | 18.40 / 6.83 | 118.0 / 0.0 | 0.32 / 0.00 | -0.62 / +0.00 |
| date-palm, top cut at 8.02 m | +15 | 21.92 / 6.83 | 118.0 / 0.0 | 0.32 / 0.00 | -0.77 / +0.00 |

## What a cut took, and what it cost

| preset | cut height m | axes cut | segments removed | carbon kg | reserve kg | µs a cut |
|---|---|---|---|---|---|---|
| ordinary | 4.61 | 2 | 143 | 8.144 | 0.016 | 151 |
| oregon-white-oak | 5.87 | 2 | 154 | 18.852 | 0.565 | 190 |
| norway-spruce | 4.32 | 1 | 452 | 18.874 | 0.010 | 579 |
| european-beech | 4.47 | 9 | 502 | 21.293 | 0.013 | 1004 |
| silver-birch | 6.33 | 5 | 233 | 12.453 | 0.007 | 484 |
| date-palm | 8.02 | 1 | 5 | 119.140 | 10.729 | 18 |

A cut cost between 18 µs and 1.0 ms in this run: one sag solve a pass, and one pass more wherever the wood sprang back into the region once its load was gone. An axis the cut meets again on a later pass is counted once.

## Growth time with obstacles

Microseconds a growth year, averaged over years 10 to 25: in the open, beside the one wall, and among eight opaque pillars (2 m square, 8 m tall, 6 m out on a ring).

| preset | µs a year, open | beside the wall | among 8 pillars |
|---|---|---|---|
| ordinary | 254 | 284 | 751 |
| oregon-white-oak | 361 | 542 | 1845 |
| norway-spruce | 784 | 663 | 942 |
| european-beech | 835 | 936 | 2251 |
| silver-birch | 417 | 610 | 1080 |
| date-palm | 121 | 320 | 1638 |

An occluder costs one chord per lattice node, sky ray and solid, so eight solids cost 1 to 14 times a year in the open. One run on a desk in use: the first digit holds, the rest is noise (the spruce's wall year is not faster than its open year).

## Stills

One sheet a preset, eight panels, each pair through one camera framed on both trees. The top row is the cut: the tree left alone at year 40, then the cut tree as cut, 2 and 15 years on. The bottom row is the wall at year 25, open beside walled, from the side and from above. The red outlines are drawn over the picture by the example: a 2 m square at the cut height, and the wall's near face. The figure is 1.75 m tall.

| preset | sheet |
|---|---|
| Ordinary | [ordinary.jpg](ordinary.jpg) |
| Oregon white oak | [oregon-white-oak.jpg](oregon-white-oak.jpg) |
| Norway spruce | [norway-spruce.jpg](norway-spruce.jpg) |
| European beech | [european-beech.jpg](european-beech.jpg) |
| Silver birch | [silver-birch.jpg](silver-birch.jpg) |
| Date palm | [date-palm.jpg](date-palm.jpg) |

What the builder saw in them, for the owner to confirm or overrule:

- **Top cut, the five branching presets.** The top is gone at the mark. Two years on little has changed to the eye; the sprouts R9 counts are too small for this frame. Fifteen years on each has a new leader above the cut and stands 0.6 to 0.7 of the untouched tree's height.
- **Top cut, date palm.** The palm has one apex and no buds, so it dies. The stump is drawn bare at once and stays.
- **Wall.** The crown is thinner on the wall's side and its centre has moved 0.04 to 0.18 m away. The tree is shorter and carries 16 to 41% less leaf. The palm does not change.

## Fidelity limits

1. **No root reserve.** A stump regrows only from the reserve its surviving sapwood holds, so regrowth from a low cut is weak (host call, 13 Dec 2026). A date palm cut below its crown dies in the first year.
2. **Released carbon goes to the limbs that are left.** Fifteen years after its top is cut the spruce's lower limbs reach a crown radius of 6.3 m against 3.3 m untouched, and the broadleaves' 4.9 to 6.3 m against 3.2 to 4.7 m. The model has no rule that holds a released lateral back.
3. **An occluder takes light and stops no wood.** Light is zero inside an opaque solid and buds starve there, but a shoot long enough to cross a thin wall in one year grows on beyond it (the oak and the beech from above).
4. **Light is the nine sky rays on a 0.5 m lattice.** An obstacle's loss is exact on those rays at a lattice node and in the sky outside the lattice (R4). Between nodes, and within one cell of the lattice's face, a sample blends those exact values, so an obstacle smaller than a cell is resolved to the cell. Nothing is reflected off a wall and no ray lies between the nine.
5. **A cut tests the wood's centreline in the grown summer pose.** Leaves on wood that stays may reach into the region. On a rosette palm the drawn stem stands below the grown one by its establishment drop, so the stump is drawn lower than the plane: cut at 8.02 m, drawn 6.83 m tall.
6. **A palm's crown is drawn from its table.** The rosette is drawn at the stem's apex whatever light it had, so a wall changes a palm's height only, and by a centimetre. A stem a cut ended bears no rosette. Whether a palm that dies uncut keeps its drawn crown was not checked.
7. **Wounds are a release, not a disease.** A wound wakes buds for about eight years (255 halved yearly) and has no decay, no callus and no cost.
