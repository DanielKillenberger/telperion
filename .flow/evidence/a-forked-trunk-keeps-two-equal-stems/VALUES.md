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

## Lime (111)

**Chosen: L12.** No seed of six at 70 years reads as a conifer any more (`111-70.jpg`, lowest row; the rows above are L10 and L11). The crown is closed and lobed, the straight side twigs that stuck out are gone, and the
limbs rise from the trunk, arch over and carry their outer part level or falling. At 70 years 15.6 to 20.0 m tall and 19 to 23 m wide, trunk 152 to 166 cm.

What did it. The limbs were flat, straight and in tiers because their set height above the horizon ran from +1.4 to -1.2 with their age, and the pull to it was at its strongest. Now a limb starts steep
(`lateralAngleTarget` 1.2), its set height falls with the distance from the trunk (`boughUpturn` -1.5 over `upturnHalfM` 2.2), and it forks (`paAgingRate` 0.004, `sympodialOrderDecay` 0.4). `shootOrthotropy` 0.33 closes the
crown: at 0 the tiers stay, however steep the limbs are set (L1 to L5).

| still misses | |
|---|---|
| droop | the ends arch but do not hang like curtains; the lobes at the outline still point a little upward. L11 hangs more, and its tiers come back |
| height | 15.8 to 20.2 m at 72 years for the photograph's 22; last round had 19.5 to 23.1 |
| trunk | 64 to 70 cm at 38 years, the photograph 47 cm at about 12.5 m; thicker than last round at 72 years |
| seed 2 | low and broad: 9.5 m at 38 years where the others have 14 to 15 |
| leaves | 508,000 drawn, index 17, far more than a real crown can have by the ordinary range I know (about 5 to 8, no source looked up); so was last round's (15) |

| try | what changed | forks | outer | thin off trunk + limbs | height m | width m | trunk cm | seen |
|---|---|---|---|---|---|---|---|---|
| L0 | last round | 7 | .60 | 81 + 194 | 22.9 | 25.4 | 132 | conifer, spikes |
| L1 | aging .004, order decay .4, abort .35, orthotropy 0 | 7 | .70 | 48 + 134 | 20.2 | 23.1 | 151 | tiers like a cedar |
| L2 | L1, angle .95, pull .6 | 6 | .68 | 57 + 123 | 19.9 | 20.1 | 143 | the same, gaps |
| L3 | L2, `wanderHi` 1.5, shorter twigs | 4 | .69 | 49 + 73 | 19.7 | 20.1 | 137 | thin, tiers |
| L4 | angle 1.2, `lateralPitchHi` .1, `paStepBranch` .2 | 6 | .74 | 49 + 112 | 18.0 | 22.3 | 147 | tiers |
| L5 | L4, `lateralPitchHi` -.4 | 6 | .75 | 48 + 109 | 17.9 | 21.7 | 147 | as L4 |
| L6 | L4, `apicalControl` .3, abort .5, orthotropy .2 | 9 | .81 | 49 + 96 | 15.1 | 18.6 | 115 | **the first broadleaf**; seed 2 only 9.7 m |
| L7 | `apicalControl` .45, abort .25, orthotropy .3, `shootMaxM` .55 | 8 | .75 | 60 + 95 | 18.4 | 20.7 | 136 | round, lobes point up |
| L8 | L7, `lateralPitchHi` -.9 | 8 | .76 | 61 + 95 | 18.6 | 21.1 | 138 | as L7 |
| L9 | L7, `apicalControl` .3, decay .7, orthotropy .4 | 9 | .77 | 49 + 131 | 17.1 | 18.5 | 126 | steep, seed 2 12.3 m |
| L10 | L7, `boughUpturn` -1.5 over 3 m, pull 1.2 | 6 | .74 | 52 + 96 | 19.5 | 22.8 | 143 | limbs arch |
| L11 | L10 over 1.5 m, pull 1.6 to 2, step .25, orthotropy .25 | 8 | .62 | 51 + 118 | 21.8 | 25.0 | 144 | hangs most, tiers |
| **L12** | L10 over 2.2 m, pull 1.3 to 2, orthotropy .33, `shootMaxM` .6 | 8 | .74 | 48 + 89 | 19.9 | 23.4 | 141 | **chosen** |

Medians of three trees at 72 years; trunk as the grower has it.
