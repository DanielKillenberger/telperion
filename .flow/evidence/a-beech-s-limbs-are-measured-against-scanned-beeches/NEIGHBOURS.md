# Our beech lives on its neighbours' light

29 Dec 2026. Measured in the throwaway build, no product code. It follows from [SIDE-SHOOTS.md](SIDE-SHOOTS.md).

**The crown does not starve over its own gap. It catches most of that light, and then as much again or more from ground that belongs to its neighbours.** Nothing stands beside the upper crown, so limbs grow out through the place of other trees, find more light there and are paid for it. That explains the long limbs. It may also explain the open crown and the lone bough, but that is not yet shown. In a wood nine tenths as tall as the tree this mostly stops, and then the tree starves for other reasons too: a gap of 0.10 lets in too little light, and side shade turns the tree into a pole.

This corrects my guess in SIDE-SHOOTS.md that the crown catches too little over its gap.

## 1. How much light the crown catches

Middle of three seeds (4, 104, 504), 100 years. Light straight down; the gap has a radius of 0.10 of the height.

| | Before | Slow clock, wood 0.5 | Slow clock, wood 0.6 | Slow clock, wood 0.9 |
|---|---|---|---|---|
| Height, m | 31.7 | 32.5 | 33.3 | 27.0 |
| **Caught over the gap** | **.79** | **.85** | **.68** | **.16** |
| Leaf standing over the gap, m² a m² | 4.7 | 7.0 | 4.5 | .5 |
| Gap with any leaf over it | .97 | .97 | .90 | .32 |
| Caught over .13 of the height, by seed | .65 .70 .61 | .76 .88 .68 | .53 .75 .53 | .12 .24 .12 |
| Ground the crown covers, m² (gap 32 to 35; at 0.9, 23) | 96 | 196 | 113 | 21 |
| Closed ground that would catch as much, m² | 63 | 120 | 64 | 10 |

**Published:**

- Closed beech stands hold 8.4 m² of leaf a m² of ground, and late-successional species, beech among them, let 1 to 3 % of the light through ([Hagemeier and Leuschner 2019](https://www.mdpi.com/1999-4907/10/10/925), read in full). So such a stand catches 97 to 99 %.
- Two single beeches, 22.6 and 25.5 m tall, hold 241 and 237 m² of leaf over crowns of 43 and 52 m², about 5 a m² ([Fleck 2001](https://epub.uni-bayreuth.de/id/eprint/264/1/FleckDiss.pdf), read). Ours hold 2.4 to 3.3 over their own crowns in the first three woods: more ground, thinner leaf.
- I found no published figure for the share one tree catches over its own gap.

A dominant's own ground at .13 of the height is about 55 m². Caught nearly whole, that is close to the 63 m² that feeds our 50 cm trunk. So a full crown on its own ground could feed the tree. That is arithmetic, not a grown tree.

## 2. Does the wood shade from the side?

**Yes, but only below its own top.** Light the wood alone leaves, by distance from the trunk (share of the tree's height):

| Wood's height | At height | 0 | .08 | .12 | .20 | .30 |
|---|---|---|---|---|---|---|
| 0.5 (today) | .3 | .47 | .33 | .14 | .07 | .06 |
| | .4 | .76 | .69 | .34 | .23 | .23 |
| | **.5 and up** | **1** | **1** | **1** | **1** | **1** |
| 0.9 | .5 | .20 | .21 | .13 | .08 | .05 |
| | .6 | .32 | .32 | .18 | .12 | .10 |
| | .8 | .84 | .78 | .54 | .43 | .43 |

So in today's wood the whole upper half of the crown stands free. And **the wood takes light, never space:** a limb may grow into a neighbour's crown and is only shaded there. Beside planted neighbours there is already a pull away from their crowns (`canopy_gap`, `grow/light.rs`); the wood that a parameter stands for gives none.

## 3. Where limbs end, and what they earn there

Slow clock, wood 0.5. Limbs over 2 m that stand at 100 years, three trees. "Earned" is over what the tip owes; above 1 it lives.

| End at height | Inside the gap: limbs, light, earned | Beyond it: limbs, light, earned | Reach, middle and longest, share of height |
|---|---|---|---|
| .30 to .45 | 4, .13, 1.3 | 34, .14, 1.3 | .18, .27 |
| .45 to .60 | 9, .37, 1.5 | 55, .52, 1.4 | .21, .45 |
| .60 to .75 | 6, .36, 1.3 | 33, .59, 1.4 | .15, .34 |
| .75 to .90 | 14, .55, 1.3 | 22, .78, 1.2 | .13, .29 |
| over .90 | 5, .90, 1.2 | 3, .76, 1.2 | .09, .16 |

- **Up to .90 the ends beyond the gap stand in as much light or more, and earn about as well.** Four fifths of all side wood (.83) was laid down beyond the gap of its year, and .93 of that above the wood's top.
- Leaf beyond the gap: .63 of the tree's, in brighter light (.32) than the leaf inside (.24).

**Beside the scans,** read as points: the nine compared scans (224 limbs) and nine of our trees with the slow clock (301).

| | Scans | Ours |
|---|---|---|
| Reach from the trunk, middle, nine in ten below, longest, m | 3.5, 7.0, 11.1 | 5.9, 12.7, 16.1 |
| Limbs ending beyond .10 of the height | .54 | .81 |
| beyond .13 | .37 | .69 |
| Rise from foot to end, middle half | 31 to 62° | 24 to 44° |

Real limbs pass the circle too, a third of them beyond .13. So the edge must not be a hard wall.

**What stops them in a real wood.** In an old mixed forest the sideways growth of crowns was limited mainly by branches striking each other, not by light; over half of the side branches of beech, hornbeam and lime broke at least once in six years ([Hajek, Seidel and Leuschner 2015](https://peeref.com/works/519368), abstract only).

## 4. The trial at 0.9, read again

**The limbs are partly in the wrong place.** Only 13 limbs over 2 m stand in the three trees; 7 end beyond the gap. Between .60 and .90 of the height they reach .15 to .39 of it, at 30° down to flat. Nearly half of the leaf (.46) stands in the neighbours' place.

**But that is not the whole cause of starving,** for two reasons:

- **The gap is too narrow for a dominant tree.** At .6 of the height a wood of 0.9 leaves .32 of the light at the trunk; with a gap of .13 it leaves .42.
- **Side shade turns the tree into a pole.** Shade from the side raises `apicalControl` from .30 to .59 for every axis, and side shoots lose. Held at .30 in the same wood:

| Wood 0.9, three seeds, own wood | Scans | As it is | Held at .30 |
|---|---|---|---|
| Height, m | 32.6 | 28.7 | 25.1 |
| Trunk, cm | 52 | 21 | 28 |
| Lone bough | .46 | 1.91 | .88 |
| Lowest limb | .41 | .25 | .34 |
| Side branches a metre | 1.18 | .21 | .74 |
| Mean gap | .45 | .85 | .55 |

The shape comes much nearer, on a tree far too thin and low. In today's wood the same change does nothing (mean gap .80 and .83).

## 5. Steeper limbs are within existing rows

`lateralPitchHi` 1.15 for .81 gives 43° in the middle third and 49° in the last (scans 47 and 40; before 32 and 36). Height is 31.0 m, side branches 1.11, lone bough .70. **Limbs stay just as long,** so angle is not what holds them in. 1.5 overshoots (52 and 58°). A higher `lateralAngleTarget` or `tropism` overshoots as well and lowers the first limb; `shootOrthotropy` .3 stands limbs upright.

## 6. Age counted twice in the carbon sharing (paper only)

**What the engine does.** A shoot's possible length already holds its vigour: age, strength at birth and drive. Its share of the carbon is weighed by its need, which grows with that length, and by the vigour once more (`weight`, `grow/sinks.rs`). So in a hungry year a shoot at half vigour gets a quarter of the length, not half.

**What a share should depend on:**

- **Need.** Sink strength is the growth a part would make if nothing were short; its fraction is its own over everyone's ([Marcelis 1996](https://doi.org/10.1093/jxb/47.Special_Issue.1281), abstract). Then all are cut by the same part and vigour counts once.
- **The branch's own light, then its rank.** Where light is the main limit a branch lives mostly by itself; its rank against its sisters shifts what it gets ([Sprugel 2002](https://doi.org/10.1093/treephys/22.15-16.1119), abstract). Light is in our weight already.
- **Position.** A known tree model gives the leading axis its preference once, at each fork ([Palubicki et al. 2009](https://algorithmicbotany.org/papers/selforg.sig2009.html)).

None of the three counts age twice. A second count could stand for rank, but then it should be its own cause, not the age again.

**What would change.** The later half of each tree's life, two seeds, as it grew: the year's new axis length kept, shared again with vigour once. Growth against now:

| Preset, age | Leader | Limbs | Their branches | Next order |
|---|---|---|---|---|
| Norway spruce, 40 | **×.42** | ×.71 | ×1.36 | none |
| Scots pine, 76 | **×.62** | ×.74 | ×1.08 | ×1.31 |
| Silver birch, 40 | **×.63** | ×.85 | ×1.30 | few |
| Laurelin, 80 | ×.67 | ×.77 | ×.90 | ×1.09 |
| Telperion, 82 | ×.72 | ×.81 | ×.92 | ×1.05 |
| Weeping willow, 51 | ×.73 | ×.81 | ×.99 | ×1.30 |
| European beech, 40 | ×.75 | ×.85 | ×1.06 | ×1.26 |
| Japanese maple, 48 | ×.75 | ×.80 | ×.91 | ×1.09 |
| Ordinary, 40 | ×.76 | ×.84 | ×1.10 | ×1.46 |
| Oregon white oak, 40 | ×.80 | ×.89 | ×1.07 | ×2.02 |
| Yoshino cherry, 40 | ×.84 | ×.86 | ×.94 | ×1.19 |
| Date palm, 40 | ×1 | none | none | none |

**Eleven of the twelve rest on it,** all but the date palm, which has one axis. The rows are those that set vigour: `paStepBranch`, `paAgingRate`, `apicalControl`. It holds up the leader, most of all in the spruce, the pine and the birch. Counting once would slow their leaders until those rows are fitted again. For the beech the side branches on limbs would gain 6 %, too little to be the next step. **I would leave it alone for now.**

## The one proposal

**Tried since, and it does not deliver: [SPACE.md](SPACE.md).**

**Let the wood take space as well as light.** A shoot that grows into a neighbour's crown, beyond the gap and below the wood's top, is knocked back there, as branches in a real wood break each other. The chance rises with depth into the neighbour, so there is no wall. It is one cause, for every species, dormant at `neighbourCloseness` 0, with no new parameter.

It does nothing while the wood ends at half the tree, so **one throwaway trial has to raise it too:** wood at .82 of the height at 40 years to .96 at 100, as in the yield tables of SIDE-SHOOTS.md, and a gap of .13. Slow clock, `lateralPitchHi` 1.15, three seeds; the same wood without the rule beside it.

- **It delivers** if at 100 years at most .4 of the limbs end beyond .13 of the height, the trunk is over 44 cm, the lone bough under .7 and the lowest limb over .35, and the picture agrees.
- **I expect the limbs to come right and doubt the trunk.** In that wood the light at .6 of the height is still only .32, and leaf in the neighbours' place earns now. If the trunk stays thin, the next suspect is the raised `apicalControl` of section 4.

## Weak points

- Three seeds, one age. The scan table has nine trees each.
- Light is counted straight down; the published share also includes what wood takes and what is thrown back.
- The scans are leafless, so what those beeches catch is not measured.
- The crown's ground counts half-metre columns that hold over .1 m² of leaf a m².
- The gap is a circle. Real neighbours stand on some sides and not on others.
- Section 6 shares again on trees as they grew. Grown anew, light and age would answer, so read it for direction. It keeps length, not carbon.
- How fast the chance of being knocked back rises with depth has no source yet. The trial has to pick a figure, and Hajek's half in six years is the only hold on it.
- Marcelis, Sprugel and Hajek are read as abstracts.
- The `apicalControl` test is one line added to the trial build after [its diff](side-shoots-trial.diff) was saved: `apical_control` in `grow/trait_curves.rs`, read from the environment.

Scripts: [catch.py](catch.py), [reach.py](reach.py), [twice.py](twice.py).
