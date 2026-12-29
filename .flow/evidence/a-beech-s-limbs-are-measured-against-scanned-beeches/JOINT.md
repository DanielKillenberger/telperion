# One beech for the forest and the open

29 Dec 2026. No engine change, no new row, the preset is untouched. The rows are in [both-beech.json](both-beech.json). `neighbourCloseness` is .968 in the forest and 0 in the open; all else is the same.

**The same settings now give a slim beech with a bare trunk among close neighbours and a broad, full one in the open. Against scans no search had seen, both are clearly nearer to real trees than today's beech. Against the beech of [CLIMB.md](CLIMB.md) the open tree is clearly nearer and the forest tree by about the noise. They are not there yet: in the forest low limbs are little more than half as thick as they should be, and in the open the tree is a cone where an old lone beech is a dome.**

## The one last reading

Nine new seeds, read once. Lower is better. Forest trees are 100 years old, open ones 70, because the scanned open trees are 17 to 25 m tall.

| Against unseen scans | Today's beech | Beech of CLIMB.md | **This one** | A real tree |
|---|---|---|---|---|
| Forest, nine scans, as a set | 1.29 | 1.05 | **.96** | |
| Forest, each tree alone, middle | 1.25 | 1.12 | **1.01** | .82 |
| Half open, three scans, as a set | 1.79 | 1.43 | **1.22** | .60, 1.12, 1.78 |

The score is not the one of CLIMB.md. It weighs limb thickness and the crown's outline three times, and counts how full of wood the crown is. Three open scans are few: the three real ones differ from each other as much as ours from them.

| Middle values | Forest scans | This one | Open scans, three unseen | This one |
|---|---|---|---|---|
| Height, m | 34.2 | 33.2 | 19.0 | 24.4 |
| Trunk, cm | 56 | 66 | 102, 70, and one wrong in the table | 74 |
| Limb over trunk, low crown | .38 | **.21** | .32 | .27 |
| Limb over trunk, middle crown | .50 | **.27** | .53 | **.35** |
| Limbs a metre of crown | 1.0 | 1.4 | 1.1 | 1.5 |
| Side branches a metre of limb | 1.1 | 1.0 | 1.4 | 1.5 |
| Limb angle: trunk, middle, last third | 34, 42, 36 | 48, 55, **57** | 39, 39, 23 | 52, 57, **57** |
| Lowest limb, share of height | .38 | **.13** | .12, pruned | .01 |
| Cells with wood in a half-metre cube | 23 | 18 | 22 | 19 |

## With no neighbour at all, at 100 years

Six seeds: 28 to 32 m tall, 19 to 23 m wide, trunk 1.0 to 1.2 m. Beside a photograph of a lone beech at Dobbin (much older):

- **Right:** broad, full to the ground, no thicket, no column.
- **Wrong:** the real one is as wide as it is high, its trunk parts low into a few heavy limbs, and its limb ends hang. Ours keeps one leader to the top, its limbs are light (.19 to .24 of the trunk) and their ends turn up.

At 40 years and the closeness we ship (.32): 15 to 18 m tall, 8 to 10 m wide, trunk 34 to 42 cm, limbs .31 to .37 of the trunk.

## What moved

Against the beech of CLIMB.md: limbs age more slowly (`paAgingRate` .0092 to .0053), fewer buds make shoots (`branchReadiness` 5.1 to 2.3), the leader rules less (`apicalControl` .59 to .42), and shoots turn up less (`tropismHi` 1.57 to .56, `lateralPitchHi` 1.36 to .97, `boughUpturn` .2 to -.11).

## What the rows did not do together

- **Thick limbs and a tall forest tree.** The plane's form rows alone give .39 to .41 of the trunk ([THIN-LIMBS.md](THIN-LIMBS.md)), but on a tree of 24 m at 100 years. The search had thickness at triple weight and still took .21 to .28. No rule is blamed: the two were not shown to exclude each other.
- **Level limb ends and a crown of the right width.** A level aim gave 22 to 37 degrees, as real, with a crown half as wide again as it should be.
- **A high crown in the forest.** The lowest limb is the worst figure and got worse. A few low limbs stay alive.
- **Low shoots that hang:** see [TILT.md](TILT.md).

## Weak points

- Ours were read from their own wood, the scans from points. Limb thickness and shoots come out alike both ways; side branches come out up to half higher from wood.
- The search was short: 24 rounds, 20 rows, two seeds a place. It had stopped gaining after eight rounds. Its noise is about a tenth of the score, so rows apart by less are not told apart.
- The rows were chosen among six candidates on six seeds, all against the fitted scans, and by looking.
- The first reading of the open trees fell back to the fitted scans because of a wrong folder. It was run again before anything was chosen by it.
- Ages of the Munich trees are not known. Age 70 was picked so that heights meet.
- The width of open crowns was also held to the published width for the trunk.

## Run it

`joint.py climb | table`, `lastly.py`, `full.py` (the plane's builder's count), `duo.py` (pictures), `open_trees.py` (the Munich clouds after `clouds.py` of [#553](https://github.com/DanielKillenberger/telperion/pull/553)). The folders at their tops are this machine's.
