# A fork with two leaders, and the beech that did not need it

30 Dec 2026. The trial that [ROOF.md](ROOF.md) proposed as candidate A.

**Finding.** The fork row is not needed, and neither is the held-back side branch of #580. A beech with a clear trunk, real boughs and a closed crown grows on today's engine by moving rows it already has: 24.4 m at 100 years and 27.7 m at 130. The rows are in [free-beech.json](free-beech.json). It misses three of the bars written before the trial, all at 100 years.

## The fork row

The row lets the shoot that takes over beside a lost leader repeat the trunk, 0 to 1. The engine change is kept as [fork-trial.diff](fork-trial.diff), made on master with #580 in it. At 0 beech, Norway spruce and silver birch are the same to the byte as without the change. At 1 the spruce is still the same.

Medians, 100 years, forest. Radii are shares of the widest.

| Beech | Seeds | Fork | Height, m | Radius at .975 | at .925 | at .825 | Leaders at .75 | at .6 |
|---|---|---|---|---|---|---|---|---|
| #580, abort .05 | 6 | 0 | 28.3 | .18 | .26 | .44 | 1.0 | 1.0 |
| | | 1 | 28.2 | .28 | .29 | .42 | 1.0 | 1.0 |
| #580, abort .08 | 6 | 0 | 27.6 | .18 | .27 | .44 | 1.0 | 1.0 |
| | | 1 | 24.3 | .29 | .54 | .74 | 3.2 | 2.5 |
| #580, abort .13, forks only above about 12 m | 6 | 1 | 26.2 | .47 | .56 | .67 | 1.5 | 1.0 |
| Free (no #580) | 12 | 0 | 19.4 | .24 | .40 | .62 | 3.5 | 1.6 |
| | | 1 | 19.2 | .26 | .42 | .60 | 3.3 | 1.7 |
| New rows below | 6 | 0 | 24.6 | .31 | .46 | .62 | 1.0 | 1.0 |
| | | 1 | 23.0 | .32 | .44 | .63 | 1.0 | 1.0 |

- **With #580** the fork closes the crown only when forks are kept off the lower trunk. The chance of a fork is the same at every height, so most come too low and each costs height. The version with a lowest height for forks was a switch in the trial only: the parked spec forbids such a height, and alone that tree is a cone with a column on top.
- **Without #580** the free crown is round already, and the fork changes nothing beyond chance.
- So the sheet of twelve presets was not drawn.

## Where the free beech lost its height

The free beech was 19 to 20 m tall with a crown 17 m wide and a trunk of 85 cm. Its side branches started almost as young as the leader (`paStepBranch` .05) and took the leader's carbon. One row at a time, three seeds, against 21.4 m:

| Row | Height, m | |
|---|---|---|
| `paStepBranch` .12 / .25 | 28.5 / 36.9 | boughs weaker, and at .2 single lines |
| `branchReadiness` 1.4 | 28.4 | half the leaves over the ground |
| `paAgingRate` .012 / .02 | 26.1 / 16.2 | a pointed tip |
| `apicalRelax` .1 | 25.2 | |
| `apicalControl` .8 | 24.6 | |
| neighbours at .7 / .9 of its height | 22.1 / 23.6 | crown 17 / 8 m wide |

`heightScale` was not tried again; it had moved this tree by about a metre before ([SIDE-SHOOTS.md](SIDE-SHOOTS.md)). No carbon was added.

## The new rows

Against #580's beech: `paStepBranch` .05 to .13, `branchReadiness` 2.75 to 3, `crownArrest` .3 to .7, `apicalRelaxHeightM` 26.2 to 22, neighbours .6 to .65 of its height, and `sideAxisReach` gone. Plain master grows the same bytes as the trial's engine, in the forest and alone.

Twelve seeds not used for choosing (109 to 120), medians, forest:

| Years | 40 | 60 | 80 | 100 | 130 |
|---|---|---|---|---|---|
| Height, m | 12.7 | 17.3 | 20.8 | 24.4 | 27.7 |
| Yield table, class II, top height | 12.3 | 19.6 | 24.8 | 28.5 | |
| Trunk, cm | 25 | 36 | 47 | 57 | 71 |

Class II stands for the middle site. The table gives the tallest trees of a stand, so an average tree is somewhat lower. Ours is right at 40 years and 4 m short at 80 and 100.

| | .975 | .925 | .825 | .725 | .625 | .525 | crown width / height |
|---|---|---|---|---|---|---|---|
| Scans, forest, up to 30 m | .52 | .74 | .94 | .94 | .81 | .51 | .34 |
| New, 100 years | .31 | .49 | .60 | .79 | .90 | .98 | .53 |
| New, 130 years | .64 | .81 | .79 | .80 | .91 | .98 | .51 |
| Scans, half open, 20 to 25 m | .44 | .62 | .86 | .93 | .96 | .97 | .68 |
| New, alone (6 seeds) | .26 | .38 | .55 | .69 | .81 | .88 | 1.03 |
| First free, alone (6 seeds) | .29 | .39 | .58 | .72 | .84 | .90 | 1.29 |

## Against the bars

| Bar, 100 years | New rows | |
|---|---|---|
| 2 to 3 leaders at .75 | 1.05 | missed |
| one stem at .6 | 1.0 | met |
| radius at least .40 at .975 | .31 | missed at 100, .64 at 130 |
| at least 26 m, failure below 24 | 24.4 | missed, not a failure; at least two of twelve trees are under 24 |
| a dome when alone | by eye yes | met |

## By eye

It reads as a beech: clear trunk, rising boughs with side branches, a dome alone. The roof is still a little pointed at 100 years and closed at 130.

A tree with `paStepBranch` .2 beat this one on every figure (25.5 m, .49 .62 .71, 28.5 m at 130) and is no beech: a pole with short single boughs. It was dropped by eye.

**The long bare arm.** It is shed only sometimes. On tree 112 the lowest left arm goes between 90 and 100 years. The right one keeps leaves at its tip and stands bare below them from 90 to 140.

## Weak points

- The forest crown is half as wide again as a scanned one, and thinner: leaves are 3.8 times the ground under the crown, real beeches have 4.2 to 5.6.
- At 130 years and more the topmost boughs grow long, and some crowns widen upward. That is `crownArrest`, and older trees will show it more.
- Alone it is still as wide as it is tall; .6 to .7 is wanted.
- Trees of one setting differ by up to 4 m. The three seeds first used for choosing were 2 m taller than most, which is why the last tables use others.
- The six seeds of the fork comparison in the new rows are half of the twelve.
- The shape was chosen by eye by its maker. The owner has not seen it. No preset was changed.
