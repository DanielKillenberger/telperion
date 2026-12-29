# The wood takes space: tried on the beech, and it does not deliver

29 Dec 2026. A throwaway build ([space-trial.diff](space-trial.diff), on top of [side-shoots-trial.diff](side-shoots-trial.diff)), no product code. It is the trial proposed in [NEIGHBOURS.md](NEIGHBOURS.md), with its pass figures as written there before the run.

**It fails three of four pass figures, and the eye agrees: these are thin poles with a few plumes, further from a beech than the trees in the lower wood.** The rule works as meant but has almost nothing to strike: in a wood this tall few limbs reach the neighbours anyway. Holding `apicalControl` at .30 helps more than the rule and is not enough.

**The missing carbon is not wasted. It is never earned, because the leaf is missing.** At 100 years the tree holds 1.5 to 3.3 m² of leaf over each m² of its own ground; a beech stand holds 5 to 8. The shaded lower crown pays for itself. From about 60 years the leaf stops increasing while the tree goes on getting taller.

## The four arms

Wood .82 of the height until 40 years, rising to .96 at 100; gap .13; slow clock; `lateralPitchHi` 1.15. Seeds 4, 104, 504 at 100 years, read as points like the scans.

| | Scans | To pass | Neither | Space | Control .30 | Both |
|---|---|---|---|---|---|---|
| Limbs ending beyond .13 of the height | .37 | at most .40 | .20 | .16 | .37 | .35 |
| Trunk, cm | 52 | over 44 | **28** | **28** | **33** | **32** |
| Lone bough | .46 | under .70 | **1.33** | **1.07** | **.76** | **.95** |
| Lowest limb, share of height | .41 | over .35 | **.20** | **.20** | **.29** | **.26** |
| Height, m | 32.6 | | 32.8 | 33.8 | 29.0 | 28.0 |
| Side branches a metre | 1.18 | | .19 | .27 | .59 | .65 |
| Mean gap, 10 figures | .45 | | .83 | .79 | .64 | .64 |

The first figure passes even without the rule, so it says nothing for it. The arms hold 55, 56, 51 and 51 limbs in three trees.

**`neighbourCloseness` 0 is the same to the byte** as before the change, with every switch on (one seed, 100 years). So is a tree in today's wood with every switch off.

## The rule as built

- **The existing pull cannot carry it alone.** `canopy_gap` only turns a shoot away from a planted crown; nothing stops a shoot that grows in. I let the wood give the same pull, as six crowns as wide as the gap that touch it. Alone, that moves little (trunk 28 cm, lone bough 1.26 against 1.33, read from their own wood).
- **So both act, and for both kinds of neighbour.** One function says how deep a point stands in a neighbour's crown, planted or of the wood.
- **Struck, not vanished.** Each winter a limb's tip inside a neighbour's crown is struck with a chance that grows with its depth: 11 % a year at 1 m, which is half of all branches in six years (Hajek 2015). It breaks somewhere on the stretch inside. It leaves what a cut leaves: a stub, a wound that wakes buds, and the lead passed to a side shoot.

| In 100 years, middle of three trees | Space | Both |
|---|---|---|
| Limbs struck | 23 | 112 |
| Wood lost, m | 18 | 61 |
| Carbon lost, kg | 3.5 | 13.5 |

## Where the carbon goes

A year at 100 years, kg of carbon, middle of three trees. For comparison, the same rows in a wood of 0.6 with a gap of .10, whose trunk is 50 cm.

| | Neither | Space | Control .30 | Both | Wood 0.6 |
|---|---|---|---|---|---|
| **Earned** | **20** | **21** | **30** | **31** | **84** |
| Upkeep | 8 | 8 | 12 | 11 | 30 |
| Leaf, roots and wood grown | 12 | 13 | 19 | 19 | 54 |
| Thrown away | 0 | 0 | 0 | 0 | 0 |
| Leaf, m² | 86 | 91 | 120 | 122 | 295 |
| Leaf over own ground (.13), m² a m² | 1.5 | 1.7 | 2.9 | 3.3 | 5 |
| Light caught over it | .27 | .39 | .47 | .54 | .54 |
| Earned a m² of that ground, kg | .33 | .37 | .70 | .78 | 1.44 |

Measured stands earn 1.4 to 1.9 kg a m² ([CARBON.md](CARBON.md)).

**1. The lower crown is not the drain.** With both changes, side wood and leaf below half the height earn 2.1 kg and cost 1.9; with neither they earn 5.8 and cost 4.6.

**2. The trunk is the large fixed cost, and its share grows with height.** Its upkeep and the rings that replace old sapwood take about .3 of the income at 100 years, in the thin tree and the thick one alike.

**3. The leaf is too little, and it stops increasing.**

| Years | 20 | 40 | 60 | 80 | 100 |
|---|---|---|---|---|---|
| Height, m, both changes | 6 | 11 | 17 | 23 | 27 |
| **Leaf, m²** | 21 | 67 | **107** | **110** | **118** |
| Leaf over own ground, m² a m² | 13 | 10 | 7 | 4 | 3 |
| Share of income left over after all upkeep | .43 | .36 | .23 | .15 | .08 |
| Leaf, m², wood 0.6 | 39 | 126 | 249 | 315 | 292 |
| Share left over, wood 0.6 | .46 | .34 | .29 | .20 | .12 |

At 40 years the tree fills its own ground. From 60 to 100 years that ground more than doubles and the leaf gains a tenth. Until 40 years the thin tree keeps the same share of its income as the thick one: it wastes nothing, it only has half the leaf to begin with.

**4. The light would be there.** The same leaf spread evenly within .13 of the height would earn 34 to 36 kg instead of 30 with `apicalControl` held, and 27 to 29 instead of 20 without. At 8 m² of leaf a m² it would earn 63 to 94. Part of the loss is that our leaf stands in clumps: with both changes the wood leaves .57 of the light at .7 to .8 of the height, and the leaf there gets .21.

**But even a full crown would only just do.** At 8 m² it keeps 24 to 35 kg after paying for its leaves; the 50 cm tree in the lower wood keeps 44. So 44 cm in this wood is not certain even then. That is arithmetic, not a grown tree.

**5. What holds the leaf back: few tips grow.** With both changes 400 to 760 living side tips stand above .6 of the height, and only one in ten to one in twenty adds a shoot in a year, 7 to 13 cm long. All of them earn more than they owe. The thick tree shows the same share. I have not measured why the others get nothing.

## What it means

- **Neither change is worth building now.** The space rule is sound and costs nothing in the open, but it mends limbs that a tall wood already keeps short. In today's wood, where limbs do run out, it has little to strike above half the height.
- **The tall wood is right and our crown cannot live in it yet.** The low wood hid that: it fed the tree on its neighbours' ground.
- **The next question is why leaf stops at 60 years** while a quarter of the income is still left over at 60 years and a twelfth at 100. What does the sharing do with that carbon, and what does a new square metre of leaf cost in wood on a tall tree? I would measure that before any further rule or row.

## Weak points

- Three seeds, one age for the figures.
- The scans have no leaf, so their carbon and leaf cannot be set beside ours.
- The rate is read from an abstract. That it grows evenly with depth, by the metre, is my choice.
- A strike breaks thick wood as easily as thin. It is rare here, and would matter in a crown that fills its place.
- The wood's nearest six crowns always stand in the same directions, so the pull is slightly six-sided.
- Strikes by planted neighbours are written but were not run.
- The wood is held at .82 below 40 years; the tables do not go lower.
- The full crown in point 4 is a cylinder from half the height up, with even leaf and no wood to carry it.
- "Wood 0.6" differs in its gap too (.10), so it shows a fed tree, not the effect of height alone.
- What is struck off leaves the books as litter.

Scripts: [balance.py](balance.py), [even.py](even.py), [spare.py](spare.py), [tips.py](tips.py), with [catch.py](catch.py) and [reach.py](reach.py).
