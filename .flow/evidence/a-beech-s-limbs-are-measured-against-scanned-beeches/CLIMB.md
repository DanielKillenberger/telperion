# A beech from settings alone

29 Dec 2026. No engine change and no new row: 27 form rows of today's beech, searched against the nine compared scans. The preset is not changed yet; that waits for a choice (below).

**At 100 years the new beech is nearly as close to real beeches as they are to each other. Against nine fresh scans, read once and only at the end, it scores .91; a real tree scores .85 and today's beech 1.56.** Lower is better.

By eye it is clearly better at 100 years: 33 m tall instead of 15, a clear trunk, a full top and no lone boughs. At 40 years, the age we ship, it is right for a forest beech but slender, with thin limbs. Today's broad tree has more character there.

## The figures

Nine trees at 100 years with seeds nothing was chosen by, read as points like the scans. Middle values.

| | Scans compared | Fresh scans | Today | New |
|---|---|---|---|---|
| **Score, compared scans** | .83 | | 1.67 | **.80** |
| **Score, fresh scans** | | .85 | 1.56 | **.91** |
| Mean gap of the ten figures, compared / fresh | .51 | .54 | .88 / .84 | .75 / .75 |
| Height, m | 32.6 | 34.2 | 15.2 | 33.7 |
| Trunk, cm | 52 | 56 | 56 | 63 |
| Lone bough | .46 | .55 | .94 | .43 |
| Limb length, low and middle crown | .30, .24 | .35, .24 | .37, .25 | .25, .28 |
| Side branches a metre | 1.18 | 1.14 | .34 | 1.09 |
| Winding | .06 | .06 | .03 | .09 |
| Limb angle: trunk, middle, last third | 40, 47, 40 | 36, 43, 35 | 40, 31, 24 | **21, 54, 56** |
| Lowest limb, share of height | .41 | .38 | .10 | **.20** |
| Limb over trunk, low crown | .42 | .42 | .18 | **.17** |

The score is the mean over eleven groups of figures, with the lone bough and limb length counted twice and the crown's outline one and a half times. It takes the set as a whole and its middle tree in equal parts. The mean gap of the ten figures judges each tree alone. There the gain is smaller, because our trees miss the same three figures every time (in bold).

At 40 years, the nine trees the last hand step was chosen by, so slightly flattered: 16.5 m tall (yield table 15.4), trunk 27 cm, lowest limb at .15 to .29. Today: 10.4 m, 37 cm, .05 to .15.

## The choice: how near its neighbours stand

`neighbourCloseness` decides between a forest beech and a leafier one. Same rows otherwise:

| `neighbourCloseness` | Score at 100 y | Lowest limb at 40 y | Look at 40 y |
|---|---|---|---|
| .97, the forest the scans stood in | .79 | .15 to .29 | slender, clear trunk |
| .60 | .93 | .05 to .23 | between |
| .32, today's value | 1.19 | .03 to .09 | full and leafy, low limbs |
| 0, in the open | 1.43 | under .04 | broad and dense to the ground |

- **I propose .97.** It is what the scans show, and the only one that meets the demand of no first limb at .10.
- **In the open at 100 years the tree stays a column.** A real solitary beech is broad. The scans are all forest trees, so nothing here corrects that. Today's rows reach only 15 m, so they are no better guide.

## How it was found

Another session's search (covariance matrix adaptation, 12 draws a round, new seeds every round), seven starts, about 75 minutes at four threads. Three things were changed on the way, all before the fresh scans were read:

- The crown's outline became a group of its own, because the first trees had pointed tops where the scans are full, and the score hardly saw it.
- 30 to 37 m at 100 years became a condition, because the search bought a better tree at 40 with one that stopped at 26 m.
- The last set is a hand step from the search's result: `boughUpturn` .54 to .2, because the limbs rose too steeply, and values rounded.

## Known limits

- **Limbs are too thin.** Ours are .17 of the trunk, real ones .42, and vary far more.
- **Lowest limb at .20 of the height**, real ones at .38 to .41. A taller wood would clear it, but our crown cannot live there yet ([SPACE.md](SPACE.md), [LEAF.md](LEAF.md)). That is left alone.
- **Limbs leave the trunk flat and turn up**; real ones leave more steeply and level out.
- **Our trees are too alike**: 33 to 34 m, where real ones span 25 to 41.
- The compared figures at 40 years come from a yield table and the eye. There are no scans of that age.
- The fresh scans come from the same forest as the others.
- What the taller tree costs to grow and draw was not measured, nor were the tests run: the preset has not changed.

## The rows

| Row | Today | New |
|---|---|---|
| `heightScale` | 120 | 115 |
| `shootMaxM` | 0.67 | 1.29 |
| `apicalControl` | 0.05 | 0.589 |
| `apicalRelax` | 1 | 0.66 |
| `apicalRelaxHeightM` | 10.5 | 15 |
| `branchReadiness` | 4.45 | 5.1 |
| `paStepBranch` | 0.28 | 0.288 |
| `paAgingRate` | 0.024 | 0.00921 |
| `insertionRad` | 0.66 | 1.16 |
| `insertionPaSlope` | 0.32 | 0.373 |
| `lateralAngleTarget` | 0.2 | 0.284 |
| `lateralPitchHi` | 0.1 | 1.36 |
| `tropism` | 0.43 | 1.26 |
| `tropismHi` | 0.19 | 1.57 |
| `phototropism` | 0.11 | 0.298 |
| `wanderRadPerM` | 0.25 | 0.0753 |
| `wanderHi` | 0.95 | 0.961 |
| `sympodialAbort` | 0.4 | 0.0124 |
| `acrotonyStart` | 0.48 | 0.297 |
| `lateralPlanarity` | 0.38 | 0.392 |
| `crownArrest` | 0.6 | 0.26 |
| `sympodialOrderDecay` | 0.5 | 0.35 |
| `basitony` | 0 | 0.133 |
| `boughUpturn` | 0 | 0.2 |
| `budDecayRate` | 0.03 | 0.107 |
| `budStockPerM` | 145 | 97.8 |
| `neighbourCloseness` | 0.32 | 0.968 |

Rows: [new-beech.json](new-beech.json). Scripts: [climb_beech.py](climb_beech.py), [last_reading.py](last_reading.py).
