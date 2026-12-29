# Why a beech's side shoots do not become side branches

29 Dec 2026. A throwaway build ([side-shoots-trial.diff](side-shoots-trial.diff)), no product code. It follows from [SURPLUS.md](SURPLUS.md).

**Most are never born, and the cause is age, not light.** A limb starts with its leader's age plus a step, and ages on. For 41 % of its length it is too old to bear any side shoot. A row sets this: `paAgingRate`, by far the highest of the nine species checked. At half the value found before, and with `heightScale` lowered to hold the height, limbs become boughs with side branches and the height follows the yield table to 120 years. But the limbs grow too long, and the crown is still too open and starts too low. **It does not yet look like a beech.**

## The count

Three trees with the new rows, 100 years. Every side shoot on the axis of a limb that stands and is over 2 m long, followed to its end: 345 m of limb.

| A metre of limb | Before | Slow clock |
|---|---|---|
| Possible, if the limb stayed young | 1.83 | 1.86 |
| **Never born** | **1.29** | **1.03** |
| Born | 0.54 | 0.83 |
| of these: too weak from the start | 0.08 | 0.13 |
| ended by the clock | 0.41 | 0.06 |
| ended by too little light at the tip | 0.01 | 0.13 |
| shed with a living tip | 0.04 | 0.05 |
| still growing at 100 years | 0 | 0.45 |
| Own wood reaches 1 m | 0.11 | 0.18 |

The slow tree has 937 m of such limbs, so it carries about 170 side branches of 1 m, against 38. The scans show 1.2 a metre, but there a twig counts towards the metre.

Side shoots by their age, before. "Age" is the vigour their age leaves them; "strength" is what they got at birth; "paid" is the part of the possible length the tree's carbon paid for.

| Years since birth | Growing in a year, three trees | Light at the tip | Earned over due | Strength | Age | Paid | Grown, cm |
|---|---|---|---|---|---|---|---|
| 1 | 185 | .61 | 1.9 | .51 | .46 | .34 | 7.0 |
| 2 | 160 | .49 | 1.8 | .58 | .44 | .33 | 7.2 |
| 3 to 4 | 156 | .38 | 1.7 | .59 | .41 | .30 | 6.2 |
| 5 to 7 | 138 | .33 | 1.7 | .59 | .38 | .28 | 5.0 |
| 8 to 11 | 113 | .31 | 1.6 | .57 | .33 | .23 | 3.1 |
| 12 to 16 | 75 | .27 | 1.6 | .52 | .29 | .16 | 1.6 |
| 17 to 22 | 47 | .23 | 1.6 | .43 | .28 | .12 | 0.7 |
| 23 to 30 | 24 | .17 | 1.5 | .29 | .34 | .31 | 1.6 |

- **Light is not the brake.** At every age the tips earn 1.4 times or more what they owe.
- **What stops births,** worked out on the same limbs: 0.44 a metre as it is; 1.18 if the leader's age were not passed on; 1.03 without one of the two steps; 0.94 if the limb itself did not age. No single one is the whole cause.
- **Age counts twice.** It shortens the possible shoot, and the yearly sharing of carbon weighs by it again (`weight`, `grow/sinks.rs`).
- **After the slow clock the next loss is the sharing:** a side shoot gets about a fifth of what it could grow, for thirty years.

**Not the beech's alone, but worst there.** Of nine species at their own rows and ages only the beech at its shipped rows (0.41 of the length barred), the ghost gum (0.09) and the teak (0.01) have limbs too old for side shoots. The London plane does not age at all.

## The wandering line

| Turn of a limb's axis, degrees a metre | Added up | Left when turns cancel |
|---|---|---|
| Chance (`wanderRadPerM`, `wanderHi`) | **66** | **16** |
| Light seeking | 13 | 7 |
| Pull towards its own angle | 7 | 6 |
| Weight, and wood righting itself | 10 | 3 |

A side bud took over the line in 1 of 74 limbs. So it is chance, a row: our search had set it to more than twice the shipped value to match the scans' winding. With `wanderHi` 1.4 for 2.2 and `wanderRadPerM` 0.45 for 0.65, chance falls to 41, the lines run nearly straight and winding, .06, matches the scans.

## The trial: existing rows only

`paAgingRate` 0.0075 for 0.0153, `heightScale` 50 for 120, less chance. 50 is where [RULES.md](RULES.md) found the beech's water limit to fit; at 120 water never slows it. Nine trees at 100 years, read as points:

| | Scans | Before | Slow clock | Slow clock, wood at 0.6 |
|---|---|---|---|---|
| Height, m | 28 to 38 | 29.8 to 34.2 | 28.4 to 34.2 | 29.8 to 34.9 |
| Trunk, cm | 44 to 90 | 50 to 54 | 66 to 75 | 47 to 54 |
| Side branches a metre | 1.18 | .46 | .77 | .59 |
| Limb over trunk, low crown | .42 | .26 | .30 | .31 |
| Limb length, low crown, share of height | .30 | .27 | .49 | .34 |
| Half width of the crown at 0.5 to 0.6 | .13 | .16 | .30 | .28 |
| Lowest limb, share of height | .41 | .23 | .21 | .25 |
| Lone bough | .46 | 1.05 | .79 | 1.07 |
| Mean gap, 10 figures | .45 | .66 | .64 | .61 |

Differences in the mean gap under about 0.1 say nothing.

**The slow levelling is there,** for the first time. Middle of three seeds, m:

| Years | 40 | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|
| Yield table, class I | 15.4 | 23.1 | 28.6 | 32.5 | 35.4 |
| Slow clock | 13.8 | 19.7 | 25.3 | 31.0 | 35.2 |
| Slow clock, wood at 0.6 | 15.2 | 21.5 | 27.1 | 32.4 | 35.2 |

**To the eye:** with the slow clock alone the limbs are boughs with real side branches, the nearest to the scans so far, and the crown is fuller. But long limbs reach 18 m where scanned ones reach 11, and one of the two trees drawn has thin limbs from low on the trunk. The plates of twigs are still missing. In the taller wood the trunk is right and the limbs are single lines again.

**Tried and no help for the long limbs:** `apicalControl` up to 0.6, more buds, a greater step, clocks between. Each shortens limbs only by taking side branches or height. With 1.1 buds instead of 1.58, limb over trunk reaches .36, with fewer side branches.

## C. The wood around the tree

**Does the wood already space itself by the tree's size? Yes, and about right.** Its gap is 0.10 of the tree's height at closeness 1. In the [Tyrol beech tables](https://tirol.gv.at/fileadmin/themen/umwelt/wald/waldwirtschaft/downloads/ertragstafeln-fuer_tirol.pdf) (site index 31.3 and 33.4, read in the table) each tree's own ground, as a circle, has a radius of .07 of the top height at 40 years, .09 at 100 and .10 at 140. So trees dying and giving room is in it already.

**The wood's height is what is wrong.** The mean tree there is .82 to .84 as tall as the tallest at 40 years and .96 at 100. Ours reaches half.

**But a taller wood does not lift the lowest limb to .41,** at any spacing tried. Slow clock, three seeds, own wood:

| Wood's height, share of the tree's | 0.5 | 0.6 | 0.7 | 0.8 | 0.9 |
|---|---|---|---|---|---|
| Lowest limb | .11 | .23 | .22 | .21 | .25 |
| Trunk, cm | 72 | 51 | 39 | 29 | 21 |
| Side branches a metre | 1.09 | .86 | .66 | .37 | .21 |
| Trunk with a gap of 0.16 | | 63 | 47 | 39 | 30 |

A wider gap gives back some trunk and lowers the first limb again. Our tree starves where real ones stand. My guess, not checked: a real crown fills its gap with leaf, and ours is holes between a few lines, so it catches too little of the light from above.

## What to do next

1. **No new rule yet.** Rows explain the largest loss and the wandering line.
2. **The next thing to find out:** how much of the light over its gap our crown catches, beside a closed beech stand. If it is far less, filling the crown comes before the wood's height.
3. **Then the sharing,** where age counts twice. On paper first: other species rest on it.

## Weak points

- The count is of limbs that still stand. On all limbs ever born the births a metre are alike (0.44 to 0.76 a tree).
- "If it were not passed on" is worked out on limbs as they grew, not grown again.
- Three seeds for the count, the curve and the wood; nine for the main table.
- The rows are a trial, not a preset. At 40 years, the shipped age, the slow tree is 13.8 m with its first limb at .10.
