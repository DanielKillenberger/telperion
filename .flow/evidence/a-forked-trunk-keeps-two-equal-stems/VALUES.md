# Four species by values, 24 Dec 2026

Same method as `LIMBS.md` and `FULLNESS.md`: values only, at most 12 tries a species, each try grown on seeds 1 to 3 (offsets 0, 100, 200) and drawn beside the photographs. No row under
`/traits/wood` was moved by me. For each species: `<index>-rows.txt` (all rows, the later one wins), `<index>-pairs.tsv` (photograph, last round, new), `<index>-sheet.jpg` (the same as one
picture), `<index>-60.jpg` or like it (many seeds at the age we publish), `<index>-tries.txt`. "Last round" is the builder's round of 24 December. The large stills are in
`/tmp/forked-trunk/large/<index>/`, the photographs in `/tmp/sp3/large/ph/`. The words under the table are my reading of the pictures; no one else has judged them.

## Ghost gum (71)

**Chosen: G10.** Few, separate, spreading limbs, a bare inside, leaf clouds at the ends, lazy curves in place of corkscrews. At 180 years 24.5, 27.0 and 28.8 m tall for 27.0 measured, trunk 126, 135
and 148 cm for 141. The leaf value is honest again: `fineShootLeafM2` 0.08 on a shoot of 15 cm, about 35 leaves, where A20 had about 60 on 9 cm.
At 60 years twelve seeds were drawn (`71-60.jpg`, upper row): 11.5 to 14.7 m, none looks broken.

| still misses | |
|---|---|
| leader | visible to the top on seeds 1 and 3 at 180 years; only seed 2 parts like the photograph |
| crown | flatter and wider (29 to 40 m) than the real one, which is a round head of several clouds |
| low limbs at 60 years | one or two long, thin and bare |

| try | what changed | forks | bare | thin off trunk + limbs | strong | five hold | index | height m | trunk cm | seen |
|---|---|---|---|---|---|---|---|---|---|---|
| G1 | A20, `wanderHi` 3.5 to 1.5 alone | 6 | .41 | 12 + 19 | 1 | | | 26.6 | 143 | corkscrews gone, seed 4 at 60 years whole again |
| G2 | leaf .05, `twigForkProb` 1, reach 1.3 | 9 | .47 | 31 + 43 | 4 | | | 28.2 | 134 | spiky twigs |
| G3 | leaf .06, shoot .12, order decay .1 | 8 | .56 | 29 + 38 | 1 | | | 26.0 | 140 | |
| G4 | leaf .08, shoot .18, reach .8, clear .65 | 7 | .51 | 18 + 32 | 4 | | | 27.0 | 117 | leaf clouds |
| G5 | G4, abort .55 | 9 | .58 | 19 + 43 | 3 | | | 24.8 | 125 | |
| G6 | G4, `acrotonyStart` .8 | | | | | | | | | as G4 |
| G7 | G4, readiness .85 | | | | | | | | | the leader is back |
| G8 | G4, `apicalControl` .25 | | | | 0 | | | | | weak limbs |
| G9 | shoot .15, clear .62, abort .5, `insertionRad` .95, `tropism` .45 | 9 | .51 | 22 + 36 | 5 | .77 | 2.3 | 25.9 | 133 | wide, but a bundle of like limbs |
| **G10** | G9, `limbLift` 0, clear .68 | 6 | .63 | 21 + 13 | 0 | .18 | 1.9 | 27.0 | 120 | **the bundle is gone** |
| G11 | G9, `phototropism` .6, `wanderHi` 1.8 | | | | | | | | | the bundle stays |
| G12 | G9, `limbLift` .01, clear .6, abort .6 | 9 | .56 | 28 + 53 | 2 | .41 | 2.8 | 23.6 | 151 | fuller, flatter, 37 m wide |

Medians of three trees, columns as in `FULLNESS.md`; the trunk here is the grower's, the captions carry the drawn one at 1.3 m. G10 counts no strong limb by the measure of a third of the trunk, yet shows more separate limbs than any other:
the count did not decide, the pictures did.
