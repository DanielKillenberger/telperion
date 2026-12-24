# The limbs of the ghost gum, 24 Dec 2026

A diagnosis with values only; no engine change. The 180-year ghost gum (pilot values), seeds 1 to 3, 25 tries. Sheet: `LIMBS-sheet.jpg`.

## Result

The limbs were held straight and leafy by the gum's values, not by the grower. Oregon white oak has limbs near the photograph's at 150 years (at its shipped 40 years it is
nearer than today's gum, but not near), all but their crookedness, and rows reach that too. Nine rows (try 22) bring the forks from 3 to 9, the wander from 1.07 to 1.15, the
bare part from 0.23 to 0.44 and the outer leaves from 0.37 to 0.73. The forks are one above the photograph's range and the outer leaves just below it. The crown is round
and the limbs fork. It is still not the photograph: the crown is too full (1,231,000 leaves for 583,000 today), too many thin branches fill its inside, no separate clouds
of leaves with sky between them, and the trunk is 157 cm for 141.

`r` 0.5 on top adds nothing that can be seen reliably. Seed 2 opens into two halves, seeds 1 and 3 become lower and flatter (22.6 and 22.5 m for 25.2 and 26.5).

## Rows

| row | today | try 22 | what shows that it matters |
|---|---|---|---|
| `paAgingRate` | 0.009 | 0.004 | alone (try 11): forks 3 to 6, bare 0.23 to 0.32. The strongest single row |
| `shootOrthotropy` | 0.65 | 0 | put back (23): wander 1.15 to 1.07, outer 0.73 to 0.64, limbs are upright rods again |
| `sympodialOrderDecay` | 0.95 | 0.4 | alone at 0 (7): five limbs hold 0.69 of the leaves for 0.37, but the tree is 17 m tall |
| `sympodialAbort` | 0.6 | 0.4 | moved only together with other rows (19), to keep the height at the lower decay |
| `wanderHi` | 0.5 | 3.5 | not taken back alone. `wanderRadPerM` stays at 0.9: at 3.5 the trunk snakes (21) |
| `crownClearFrac`, `crownClearStrength`, `tropismHi`, `phototropism` | 0.4, 8, 0.7, 0.11 | 0.44, 12, 0.25, 0.25 | the four put back together (24): bare 0.44 to 0.40, outer 0.73 to 0.69, pictures alike. They can stay as they are |

So five rows do nearly all of it. `branchReadiness` below 1.1 makes the crown thinner but brings the leader back and gives a tall narrow tree (20, 25).

Tries 14 and 16 (all the oak's rows with more wander) also meet the ranges, but their five thickest limbs hold 0.28 of the leaves, for 0.62 in try 22, and the trunk snakes.

## The two suspected causes in the code

The species builder named two (`SECOND-LOOK.md`, branch `species/pilot-ten`). Each was made a throwaway value (`limbs-trial.patch`) and tested alone, together and on top of try 22, after
the rows and not before them, because the instruction was read late. Pictures: `LIMBS-cause.jpg`. **Neither is the cause.**

1. `d_bark_m`, the thickness at which wood stops bearing leafy shoots (`grow/traits.rs:190`, `:446`). At 0.03 and 0.015 today's bare part stays at 0.19 and 0.22 (0.23) and the outer leaves at
   0.37 and 0.34 (0.37). The tree only gets fewer leaves and thinner wood. On try 22, 0.015 takes 29 % of the leaves and brings the trunk from 157 to 134 cm, but the crown looks as full, and the five
   limbs hold 0.30 of the leaves for 0.62.
2. The connected bend, for the trunk only (`grow/propose.rs`, `s.order == 0`). Given to every axis with a phase of its own, at 1, 3 and 10 times the trunk's strength, it leaves the wander at 1.07, 1.07
   and 1.09 (1.07), and on try 22 at 1.12 (3 times) and 1.13 (10 times) for 1.15. That the pull to the set angle takes the bend back is likely, not tested.

The oak at 150 years has the same constant and no bend on its limbs, and is bare to 0.40 with 0.73 of its leaves outside.

| tree | forks | wander | first leaf | bare | outer | five hold | thickest / trunk | height m | width m | trunk cm | leaves |
|---|---|---|---|---|---|---|---|---|---|---|---|
| today | 3 | 1.07 | 0.08 | 0.23 | 0.37 | 0.37 | 0.36 | 23.7 | 35.7 | 117 | 583k |
| bark.03 | 3 | 1.07 | 0.10 | 0.19 | 0.37 | 0.39 | 0.34 | 22.3 | 31.9 | 109 | 486k |
| bark.015 | 3 | 1.04 | 0.09 | 0.22 | 0.34 | 0.33 | 0.35 | 22.6 | 28.2 | 89 | 330k |
| bend1 | 3 | 1.07 | 0.12 | 0.22 | 0.40 | 0.34 | 0.31 | 23.8 | 32.3 | 120 | 630k |
| bend3 | 2 | 1.07 | 0.14 | 0.24 | 0.41 | 0.39 | 0.35 | 23.8 | 33.3 | 121 | 632k |
| bark.03+bend3 | 2 | 1.07 | 0.09 | 0.24 | 0.36 | 0.32 | 0.33 | 23.8 | 32.8 | 108 | 493k |
| bark.015+bend3 | 5 | 1.03 | 0.09 | 0.22 | 0.35 | 0.44 | 0.38 | 21.2 | 29.5 | 88 | 297k |
| 22 | 9 | 1.15 | 0.24 | 0.44 | 0.73 | 0.62 | 0.43 | 25.4 | 33.3 | 157 | 1231k |
| 22+bark.03 | 9 | 1.14 | 0.27 | 0.41 | 0.66 | 0.59 | 0.46 | 26.2 | 31.8 | 146 | 1089k |
| 22+bark.015 | 9 | 1.13 | 0.27 | 0.38 | 0.66 | 0.30 | 0.33 | 27.3 | 29.4 | 134 | 880k |
| 22+bend3 | 9 | 1.12 | 0.21 | 0.43 | 0.72 | 0.68 | 0.43 | 25.8 | 33.8 | 160 | 1286k |
| 22+bark.03+bend3 | 9 | 1.09 | 0.29 | 0.41 | 0.72 | 0.33 | 0.33 | 26.6 | 31.9 | 148 | 1118k |
| bend10 | 3 | 1.09 | 0.09 | 0.22 | 0.36 | 0.36 | 0.36 | 22.8 | 34.9 | 115 | 566k |
| 22+bend10 | 8 | 1.13 | 0.26 | 0.44 | 0.77 | 0.37 | 0.36 | 24.8 | 31.1 | 154 | 1192k |

## Photograph, read by eye

Forks 5 to 8 a limb, wander 1.15 to 1.35, bare part 0.35 to 0.55, outer leaves 0.75 to 0.90. One photograph, one side, no scale on the limbs: ranges, not measurements.
The four numbers do not see how many thin branches stand between the limbs or whether leaves stand in clouds. "Five hold" was added for that and is only a part of it.

## Table

Medians over the five thickest limbs of three seeds (15 limbs); `outer`, a mean of three trees. `LIMBS-tries.txt` has each try's rows. "+r.5" is `FORK_R` 0.5 with the
yearly uprighting off, which on this species is "only stems born at the ground", since it bears none. With the uprighting off and no `r` the medians equal try 22's.

| tree | forks | wander | first leaf | bare | outer | five hold | thickest / trunk | height m | width m | trunk cm | leaves |
|---|---|---|---|---|---|---|---|---|---|---|---|
| gum180 | 3 | 1.07 | 0.08 | 0.23 | 0.37 | 0.37 | 0.36 | 23.7 | 35.7 | 117 | 583k |
| oak | 6 | 1.08 | 0.06 | 0.23 | 0.62 | 0.51 | 0.37 | 10.6 | 10.2 | 39 | 31k |
| oak150 | 7 | 1.08 | 0.20 | 0.40 | 0.73 | 0.24 | 0.28 | 24.9 | 32.8 | 181 | 470k |
| beech | 3 | 1.11 | 0.16 | 0.33 | 0.48 | 0.49 | 0.45 | 13.2 | 11.7 | 43 | 92k |
| birch | 3 | 1.05 | 0.04 | 0.24 | 0.43 | 0.34 | 0.31 | 15.1 | 12.1 | 40 | 203k |
| maple | 12 | 1.10 | 0.11 | 0.63 | 0.91 | 0.74 | 0.52 | 5.9 | 7.2 | 28 | 47k |
| cherry | 11 | 1.05 | 0.49 | 0.62 | 0.90 | 0.70 | 0.51 | 7.7 | 7.5 | 32 | 4k |
| 1all-oak | 7 | 1.06 | 0.22 | 0.48 | 0.80 | 0.26 | 0.30 | 25.4 | 38.3 | 175 | 1447k |
| 2ageing | 7 | 1.03 | 0.17 | 0.32 | 0.46 | 0.44 | 0.40 | 28.3 | 39.5 | 141 | 1051k |
| 3buds | 0 | 1.13 | 0.10 | 0.19 | 0.44 | 0.64 | 0.45 | 21.7 | 32.4 | 93 | 292k |
| 4shedding | 1 | 1.06 | 0.19 | 0.29 | 0.42 | 0.20 | 0.28 | 28.1 | 25.3 | 91 | 361k |
| 5apical | 1 | 1.06 | 0.09 | 0.19 | 0.34 | 0.30 | 0.31 | 23.2 | 36.0 | 117 | 621k |
| 6tropisms | 2 | 1.19 | 0.17 | 0.27 | 0.41 | 0.17 | 0.25 | 34.5 | 33.3 | 145 | 835k |
| 7orderdecay | 4 | 1.11 | 0.08 | 0.19 | 0.39 | 0.69 | 0.51 | 17.2 | 26.1 | 84 | 251k |
| 8age+shed | 5 | 1.03 | 0.24 | 0.34 | 0.46 | 0.47 | 0.38 | 24.8 | 33.8 | 109 | 639k |
| 9age+shed+trop | 3 | 1.08 | 0.27 | 0.45 | 0.62 | 0.17 | 0.26 | 26.1 | 35.4 | 126 | 746k |
| 10age+trop | 5 | 1.07 | 0.23 | 0.38 | 0.54 | 0.18 | 0.27 | 30.4 | 42.3 | 165 | 1301k |
| 11rate-only | 6 | 1.02 | 0.19 | 0.32 | 0.48 | 0.49 | 0.40 | 28.3 | 38.3 | 151 | 1222k |
| 12oak,decay0 | 11 | 1.15 | 0.20 | 0.64 | 0.88 | 0.57 | 0.43 | 16.9 | 29.5 | 158 | 1312k |
| 13oak,decay.5 | 10 | 1.12 | 0.27 | 0.51 | 0.88 | 0.34 | 0.33 | 22.5 | 33.7 | 173 | 1461k |
| 14oak,wander3 | 8 | 1.33 | 0.19 | 0.44 | 0.75 | 0.28 | 0.30 | 24.5 | 32.3 | 154 | 1119k |
| 15oak,ready1.1 | 4 | 1.12 | 0.37 | 0.47 | 0.63 | 0.21 | 0.28 | 31.3 | 39.7 | 151 | 1073k |
| 16oak,w2.5,d.7,b1.5 | 8 | 1.18 | 0.24 | 0.45 | 0.76 | 0.29 | 0.29 | 23.5 | 31.5 | 156 | 1205k |
| 17oak,w3,b1.4 | 7 | 1.43 | 0.21 | 0.38 | 0.63 | 0.24 | 0.29 | 26.4 | 32.6 | 139 | 883k |
| 18rate,w,shed,d0 | 5 | 1.15 | 0.27 | 0.35 | 0.43 | 0.53 | 0.65 | 24.0 | 31.5 | 141 | 1004k |
| 19 18+abort.4 | 7 | 1.10 | 0.23 | 0.42 | 0.62 | 0.52 | 0.45 | 27.7 | 32.8 | 138 | 1012k |
| 20 19,w3.5,ready.7 | 2 | 1.18 | 0.26 | 0.38 | 0.56 | 0.36 | 0.38 | 32.5 | 25.5 | 105 | 597k |
| 21 19,w3.5,trop | 8 | 1.30 | 0.19 | 0.39 | 0.69 | 0.65 | 0.49 | 24.9 | 26.5 | 132 | 867k |
| 22 21,wLo.9 | 9 | 1.15 | 0.24 | 0.44 | 0.73 | 0.62 | 0.43 | 25.4 | 33.3 | 157 | 1231k |
| 23 22,ortho.65 | 7 | 1.07 | 0.23 | 0.36 | 0.64 | 0.67 | 0.45 | 25.3 | 35.2 | 144 | 1121k |
| 24 22,five rows | 10 | 1.15 | 0.17 | 0.40 | 0.69 | 0.64 | 0.42 | 25.7 | 33.2 | 159 | 1284k |
| 25 22,wLo1.8,r.85 | 6 | 1.23 | 0.34 | 0.45 | 0.65 | 0.22 | 0.28 | 30.5 | 26.7 | 137 | 917k |
| 22+r.5 | 9 | 1.13 | 0.30 | 0.46 | 0.81 | 0.44 | 0.41 | 22.6 | 30.8 | 157 | 1233k |
| 22,upright off | 9 | 1.15 | 0.24 | 0.44 | 0.73 | 0.62 | 0.43 | 25.4 | 33.3 | 157 | 1231k |
| today+r.5 | 5 | 1.08 | 0.11 | 0.24 | 0.36 | 0.74 | 0.57 | 24.5 | 31.7 | 136 | 826k |

- **forks**: places on the limb where a second axis is at least half as thick and at least 5 % of the tree's height long.
- **wander**: way along the limb over the straight distance.
- **first leaf**, **bare**: way along the wood from the trunk to the nearest leaf, and to the nearest 5 % of the limb's leaves, over the limb's length.
- **outer**: share of the leaves beyond two thirds of the way from the crown's middle to its edge, in 96 directions.
- **five hold**: share of the tree's leaves on the five thickest limbs.

## Files

`limbs.rs` (an example of the core crate, on the local trial branch) measures, `limb.py` grows the tries, `pic.py` draws. Seeds 1 to 3 are 3, 103 and 203, in the table and on the sheet.
