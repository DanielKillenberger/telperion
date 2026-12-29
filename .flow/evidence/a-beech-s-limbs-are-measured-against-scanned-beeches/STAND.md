# Why a forest limb keeps growing

29 Dec 2026. Throwaway engine on the head of #541. No row, no preset.

**The stand is too low, so its shade ends halfway up the tree. Our wood is half as tall as the beech in it. A limb rises over it within a few years and then grows in open light for life. In a wood of .6 to .7 of the tree's height limb length, crown width and trunk come close to the scans, with no other change. The lone beech is untouched. The price: at .7 the tree is too thin. I would try .6.**

## One low limb, year by year

Dome rows, closeness .968, seed 42: the lowest large limb, born in year 13. Its account is in shares of what its leaves earn that year. "Owed" is what the same leaves would bring elsewhere, by half.

| Year | Tree, m | Foot, share of height | Reach, m | Best light on it | Mean light on its leaf | Leaves | Upkeep | Wood ring | Owed | Left | Its part of the tree's gain |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 20 | 7.4 | .66 | 1.2 | .82 | .42 | 22 | 17 | 1 | 22 | 38 % | 11 % |
| 30 | 11.3 | .43 | 2.7 | .76 | .34 | 23 | 18 | 3 | 20 | 36 % | 13 % |
| 50 | 18.8 | .26 | 5.6 | .81 | .31 | 24 | 24 | 10 | 18 | 25 % | 10 % |
| 70 | 24.9 | .20 | 8.7 | .85 | .32 | 24 | 27 | 14 | 15 | 21 % | 8 % |
| 100 | 33.8 | .15 | 12.1 | .75 | .28 | 25 | 32 | 22 | 11 | 10 % | 4 % |

- **The stand takes nothing from its best tip in any year.** That tip always sees the whole sky above the wood. Seeds 41 and 43 read the same.
- **When a real one goes.** The scanned beeches bear their first limb at .41 of the height. If that held all their lives, this limb would have died near year 32, and those of seeds 41 and 43 near years 42 and 20.
- **What keeps it.** `in_debt` sheds a limb that fails to pay for two years. This one never fails. The rule works; the light is wrong.
- Why it is long: it adds length each year it has light and a surplus. Nothing stands in its way.

## The stand against a real one

Sky left by the neighbours alone, at 100 years, seed 41:

| Height over the tree's | At the trunk | 6 m out |
|---|---|---|
| 0 (ground) | .11 | .09 |
| .2 | .20 | .06 |
| .4 | .76 | .25 |
| .5 and up | **1.00** | **1.00** |

- With the tree's own leaves the ground gets 4 to 7 %. Published: 0.9 to 2.1 % under beech stands of 100 to 150 years, median 1.3 % ([Hagemeier and Leuschner 2019](https://www.mdpi.com/1999-4907/10/10/925/htm), text read). In a mature beech and spruce stand beech lets through under 1 % ([Leuchner and others 2011](https://www.sciencedirect.com/science/article/abs/pii/S0168192311001432), search extract only).
- **So the ground is too bright by three to five times, but that is not the fault.** The fault is the height at which the shade stops. Real neighbours in an even-aged stand are about as tall as the tree. I found no source with their height as a share.
- `wood.rs` says why it is .5: the drawn tree is "the one that got ahead". The numbers there are chosen, not sourced.

## A taller stand, same rows

Read as the scans are read. Nine new seeds, 61 to 69. "Low" is the set with the limbs lowered, from `LIMBS.md`.

| Rows | Wood over tree | Tall | Trunk | Widest | Limb, low / middle crown | Lowest limb | Angles | Score |
|---|---|---|---|---|---|---|---|---|
| Scans | | 32.6 | .52 | 11.8 | 8.9 / 7.2 | .41 | 41 / 48 / 37 | .92, one against the others |
| Dome | .5, today | 34.4 | .66 | 17.4 | 18.4 / 10.5 | .09 | 53 / 59 / 62 | 1.18 |
| Dome | .6 | 35.2 | .48 | 13.4 | 13.4 / 8.8 | .20 | 48 / 57 / 57 | .91 |
| Dome | .7 | 32.9 | .40 | 10.1 | 10.4 / 7.0 | .21 | 48 / 56 / 55 | 1.00 |
| Low | .5, today | 32.4 | .76 | 21.3 | 16.7 / 9.1 | .16 | 42 / 39 / 42 | 1.10 |
| Low | .6 | 32.8 | .55 | 16.2 | 12.9 / 8.3 | .21 | 42 / 36 / 37 | .89 |
| Low | .7 | 31.9 | .42 | 12.0 | 8.8 / 7.1 | .29 | 42 / 37 / 39 | **.87** |

- **Still too low: the first limb.** At .7 most limbs start above .3 to .4, but a stray one or two hang on below. They were born early and climbed with the tree.
- **The lone beech keeps its dome.** It has no wood round it, so it is the same tree to the digit.
- Taller still, .85 to 1.0: the tree starves (31 to 21 m tall, trunk .34 to .16). Our wood is a wall that never gives way, where real neighbours share the light. So .7 is about as far as this wall can go.
- The shade does it, not the leader's hold, which also grows with shade. With that held as it was, the limbs still shorten and the score is better (.86, six seeds).

**By eye:** .6 with the low rows is a good forest beech: clear trunk, layers, no heavy skirt. At .7 it is thin and some lean by 7 to 15 degrees. The shipped beech (40 years, closeness .32) looks better at .7 too, with a clean trunk.

**Too thin, in numbers:** leaf falls from 860 m2 at .5 to 405 at .6 and 228 at .7 (low rows). Hagemeier and Leuschner give 8.4 m2 of leaf over each m2 of ground for beech; ours has about 1 to 2.5 under its crown, at .5 to .7.

## Which rows move it

In today's stand, three seeds, dome rows:

- **`apicalControl` .05 to .5** shortens the limbs (8.9 / 8.0 m, 11 m wide) but the lone beech is a cone again: .5 heavy limbs instead of 3.5. The first limb stays at .14.
- **`paAgingRate` .0025 to .012** shortens them to 10.0 / 9.3 m and makes the tree 41 m tall.
- `neighbourCloseness` 1, `budStockPerM`, `budDecayRate`, `basitony`, `heightScale`, `shootMaxM`: no help.
- **No row raises the first limb, and none sets the wood's height.** It is `TOP` in `wood.rs`, one number for all species.

## What I would do

1. Make the wood's height a row, today's .5 as default, so no other tree moves. It says how far the tree got ahead of its neighbours, which is a cause and goes by degree. For the beech try .6.
2. Do not raise it for all. `a-clear-trunk-comes-from-the-tree-s-neighbours` took .7 back to .5 because cherry, Laurelin and Telperion then kept one tuft alone at the foot. Beech did not: 0 of 16, at closeness .7 on its rows of that day.
3. Then judge the angle again.

The next question after that is the thin crown. Real beech has cheap, thin leaves in shade; ours cost the same everywhere. Halving leaf respiration and thinning all leaves by a third gave twice the leaf at .7 (228 to about 460). That is a test, not a proposal: those rows need a source.

## Weak points

- How tall real neighbours are is not sourced, and light by height in a beech stand was behind paywalls.
- .6 was picked after seeing the results. The score cannot tell .6 from .7.
- The scans' ages are unknown. Shorter real limbs may partly be younger ones.
- The limb traces are three seeds, the pictures one. Row tests are three seeds, two for the count of heavy limbs.
- Only the beech was grown. A row with today's default needs no other species checked; a changed constant would.
- Leaf over ground is taken from wood within 95 % of its spread for ours, and per stand in the source. Compare it loosely.
