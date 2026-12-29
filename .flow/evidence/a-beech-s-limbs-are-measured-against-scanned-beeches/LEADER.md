# Why one leader always wins in the open

29 Dec 2026. No engine change, no new row, the preset is untouched. The rows are in [dome-beech.json](dome-beech.json).

**Settings alone turn the open cone into a broad dome on about three heavy limbs, so no new rule is asked for. The cause was the leader's hold (`apicalControl`), then how fast its shoots age (`paAgingRate`). The price is paid in the forest: that tree gets as tall as it should and its limbs thicken from .22 to .32 of the trunk (real .38), but its crown is too wide and too low, and it scores worse than before. The leader still ends 3 to 6 m above the next limb; a real old beech has often lost it.**

## The leader with age

Mean of nine seeds, no neighbour. "Heavy limbs" carry more than 10 % of the leaf.

| Beech | Age | Tall, m | Wide, m | Leader over the next strongest limb, m | That limb's share of the leaf | Heavy limbs |
|---|---|---|---|---|---|---|
| [both-beech.json](both-beech.json) | 60 | 21 | 15 | 4.1 | .16 | .5 |
| | 100 | 31 | 21 | 4.8 | .16 | .9 |
| | 150 | 41 | 27 | 4.0 | .14 | 1.1 |
| **dome-beech.json** | 60 | 18 | 16 | 2.0 | .33 | **2.8** |
| | 100 | 27 | 26 | 3.1 | .25 | **2.8** |
| | 150 | 36 | 37 | 5.7 | .22 | **2.5** |

The lone beech at Dobbin is about as wide as it is tall. So is this one.

## Which row weakens the leader today

One row moved at a time from both-beech.json, three seeds. The number is the leader's lead in metres at 60, 100 and 150 years.

| Row | Lead | What it does |
|---|---|---|
| as it is | .7, 2.3, 3.4 | the lead grows |
| `apicalControl` .42 to .1 | .1, .6, 3.2 | weakest leader, most heavy limbs (4 at 60 years) |
| `apicalRelax` 1 | .5, 1.6, 2.7 | lowers the hold as the tree nears a height, not an age |
| `apicalRelaxHeightM` 26 to 8 | 1.5, .5, .4 | the tree stops at 14 to 16 m |
| `crownArrest` 1 | 3.6, 2.4, .7 | **an umbrella**: a flat plate at one height |
| `sympodialAbort` .09 to .8 | 1.8, 2.7, 2.5 | three heavy limbs, but 24 m at 150 years |
| `paAgingRate` .005 to .02 | 5.2, 10, 10 | ageing **strengthens** the leader: my reading: it tires the limbs first |

**Nothing in the engine weakens the leader with age or with the crown's width.** Two rows go by height. The chance to fork even falls as the trunk ages, and a fork never replaces the leader, it only bends it. A real beech goes the other way. That is a real gap, but the dome did not need it.

## What made the dome

Six rows changed. Each was put back alone, four seeds, 100 years:

| Put back | Tall / wide, m | Heavy limbs |
|---|---|---|
| nothing | 26 / 26 | 2.8 |
| `apicalControl` .05 to .42 | 31 / 23 | **.8** |
| `paAgingRate` .0025 to .0053 | 30 / 24 | **1.2** |
| `sympodialAbort` .05 to .09 | 24 / 25 | 2.8 |
| `branchReadiness` 1.5 to 2.3 | 23 / 24 | 3.2 |
| `lateralPlanarity`, `shootMaxM` | 26 / 25 to 26 | 2.5 |

## Against the scans, both read from points

This settles the fault that ours were read from their own wood. Same nine seeds, forest at 100 years, half open at 70. Lower is better.

| | Forest: real | both-beech | dome | Half open: real | both-beech | dome |
|---|---|---|---|---|---|---|
| One tree, middle | .82 | **.96** | 1.12 | .60, 1.12, 1.78 | **.92** | 1.07 |
| As a set | | **.88** | 1.08 | | 1.16 | 1.12 |
| Height, m | 34 | 33 | 34 | 19 | 24 | 21 |
| Limb over trunk, low crown | .38 | .22 | **.32** | .32 | .28 | .39 |
| Limb over trunk, middle | .50 | .29 | .37 | .53 | .36 | .61 |
| Limb angle: trunk, middle, end | 34, 42, 36 | 35, 55, 57 | 38, 59, 63 | 39, 39, 23 | 32, 55, 57 | 36, 57, 56 |
| Limb length over height, low | .29 | .37 | **.49** | .75 | .50 | .65 |
| Side branches a metre of limb | 1.1 | 1.0 | **2.2** | 1.4 | 1.5 | 2.3 |
| Lowest limb | .38 | .14 | .12 | .12 | .05 | .06 |

- **The angle at the trunk was never wrong.** From wood it read 50 degrees, from points 35, and the scans say 34. The limb ends are truly too steep, 57 to 63 degrees above level where real ones stand at 36: they read the same or worse from points. (Corrected the same day; this line first called them flat.)
- The rest agrees with the reading from wood within the noise, so the verdicts of [JOINT.md](JOINT.md) stand.

## The score did not find it

Two climbs that began at a dome walked back to the single leader, because the forest scans are slim and the half-open ones narrow. A third was paid for width and laid the limbs flat like a cedar. A fourth held the leader's rows and got no better. The dome came from drawing trees each round. **The forest and the lone beech ask for opposite things of `apicalControl`**, and no setting tried here satisfied both.

## A rule that was tried and is not proposed

Botanical idea: a leader loses its hold as the crown broadens. In a throwaway engine the chance to fork rose with the leaf's reach over the tree's height. That number parts the two places well (.15 to .20 in the open, .10 to .15 in the forest) and grows with age. One seed, four settings: alone it left the cone standing, and with a weak leader it looked like the settings do without it. Light beside the top does not work as a signal: our neighbours are lower than the tree, so the top stands free in the forest too.

If somebody takes it up, the better place is the hold itself: `apicalRelax` already lowers it by height and could go by the crown's breadth. That was not tried.

## Who draws the shoots we measure

Shoots of 1 to 2.5 m at 100 years, two seeds, share drawn by the twig rule and not kept from growth ([twig_share.py](twig_share.py), with the axes of the plane and lime study):

| | Forest | Open |
|---|---|---|
| Today's beech | 87, 92 % | 97, 98 % |
| [new-beech.json](new-beech.json) | 67, 81 % | 60, 79 % |
| both-beech.json | 68, 77 % | 50, 60 % |
| Dome beech, `sympodialAbort` .08 | 96 % | 96 % (one seed each) |

**So neither cure in [TILT.md](TILT.md) was a fair test.** Both changed growing tips and old wood. On today's beech nine in ten measured shoots could feel that only through the limb they stand on; on the new beech about seven in ten. "Aim by light does not hold" should read "aim by light was not tried where the shoots are drawn". Trying it in the twig rule is worth it.

The twig rule also scales with `shootMaxM`: at 1.9 m a forest beech carries 11,000 to 14,000 twigs over a metre, at 1.02 about 300 to 500. Longer yearly shoots are no free way to a taller tree.

## Weak points

- The candidate was chosen by looking, mostly on seeds 41 to 43, and by a reading on seeds 51 to 59 against the scans kept for last. **Those scans are no longer unseen.**
- Too many side branches: twice the real number. The weak leader hands its vigour to every shoot.
- The half-open scans are street trees. No scan of a lone old beech was found, so the dome is judged against one photograph.
- 36 m tall at 150 years in the open is on the high side; no source was checked.
- Lead and heavy limbs scatter widely between seeds: the lead of three seeds differs by up to 6 m from that of three others.
- The first count of the twig share said 100 %. One axis was mirrored between the two files. The script now stops if thick wood does not match.

## Run it

`leader.py <rows> <closeness> <ages> <seeds> [set.json]` (`PIC` and `PHOTO` draw the trees), `joint.py`, `lastly.py` (`HOW=points`), `twig_share.py`. They need the traced build of [follow.py](follow.py); folders at their tops are this machine's.
