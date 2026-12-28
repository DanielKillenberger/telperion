# Old limbs hang by their load

One law (`bend_year`, `grow/sag.rs`): what a year adds to a limb's load bends the wood that is there to bear it, and the bend stays. The new ring pulls with `reactionStrain` and turns the piece back towards the pitch it was laid at, or upright for a stem, and never past it. A cut springs the wood back at once. It replaces the relaxing creep, the shade opening, `limbLift` and `limbSettleYears`.

`reactionStrain` is 1,840 microstrain, from Thibaut and Gril 2021 (Peer Community Journal 1:e46, table 2: tension wood 2,427 less opposite wood 587, 36 trunks of 30 species). Its pull grows with the lean up to 30 degrees and no further (Yamashita et al. 2007, Annals of Botany 99:487, abstract only). Not taken: a value of the trunk's own, and a fitted 2,000.

## Measured, 27 Dec 2026

The tables were measured before the review's fixes to the law (a ring never overshoots, a crown to one side bends an upright stem, a cut springs back). Those moved the mean heights at 40 years by 1 % at most, and beech and birch at 80 years keep their widths within 0.1 m. The shoot's own body came after that and moved the heights at 40 years by up to 2 % (spruce), the widths by up to 4 %, the pine's by 10 % (5.0 to 4.5 m; 9.4 to 8.4 m at 80).

Height / width in m at 80 years, mean of 16 seeds, common landing `c8cefa956` to this branch:

| Species | Before | Now | | Species | Before | Now |
|---|---|---|---|---|---|---|
| Norway spruce | 30.1 / 11.9 | 30.7 / 12.5 | | Japanese maple | 6.5 / 8.8 | 7.6 / 9.7 |
| Scots pine | 13.1 / 10.0 | 13.1 / 9.3 | | Weeping willow | 13.2 / 10.9 | 15.2 / 13.2 |
| Silver birch | 28.4 / 16.8 | 28.9 / 9.9 | | Yoshino cherry | 9.1 / 9.0 | 10.1 / 9.1 |
| Oregon white oak | 14.5 / 15.9 | 16.4 / 16.6 | | Laurelin | 11.1 / 10.8 | 12.2 / 10.3 |
| European beech | 14.9 / 11.3 | 14.4 / 7.6 | | Telperion | 11.3 / 10.8 | 12.4 / 10.5 |

Trunks leaning past their limit, of 64 seeds, and the worst in % of the height: maple 4 (19.7) to 2 (19.6), oak 1 (22.4) to 0 (14.7), beech 0 (10.1) to 0 (4.9). The trunk is the first axis while it is half as thick as at its foot. The maple's thin top arches further than it did: 12.4 % at the mean over the whole first axis, from 7.5.

## The width of beech and birch

The beech's limbs are as long as before (6.3 m along the ten longest, from 6.1) and leave the trunk at the same pitch (48 degrees, from 44), but their outer halves stand at 58 degrees, from 5. `shootOrthotropy` (0.04) turns every new shoot towards the sky, and the old yearly creep pulled the limb down again whatever it carried; its light limbs now stay where they grew. Mean of 12 seeds at 80 years:

| Trial | Height | Width | Outer half |
|---|---|---|---|
| Before the law | 15.4 | 11.2 | 5 degrees |
| As is | 14.9 | 7.7 | 58 |
| `shootOrthotropy` 0.02 | 15.1 | 8.9 | 49 |
| `shootOrthotropy` 0 | 15.5 | 10.1 | 36 |
| `shootOrthotropy` 0, `lateralAngleTarget` 0.4 | 15.8 | 11.0 | 30 |
| `limbMoeShare` 0.28, no source for it | 15.0 | 10.1 | 37 |

No light, tropism, creep or strain row does as much.

The birch is narrow for the same reason (`shootOrthotropy` 0.06). It was 16.8 m wide before the law, at the mean of 16 seeds; of 12 seeds at 80 years:

| Trial | Height | Width | Outer half |
|---|---|---|---|
| As is | 29.1 | 10.3 | 62 degrees |
| `lateralAngleTarget` 0.4 | 29.4 | 12.7 | 59 |
| `shootOrthotropy` 0 | 29.3 | 16.0 | 37 |
| `shootOrthotropy` 0.03, `lateralAngleTarget` 0.4 | 29.4 | 15.9 | 42 |
| both 0 and 0.4 | 29.4 | 18.5 | 9 |

None of these is shipped; they were measured, not looked at. Spruce (0.2) and pine (0.17) carry the same row and kept their width.

## Trees the law keeps small

A shoot now bends with the body it was born with, not with its first sliver of wood alone: a radius of 0.4 of `primaryRadiusM`, the reference radius the shoots' droop already used, added to the wood's section (a stem's section already holds a share of it). Its stiffness is taken as the wood's; no source was found for that. With it the white oak whose stem may bear 100 m2 of leaf at its tip (`rosetteLeafCap`) stands again (it had stayed at 1.5 m at 19 years, from 7.9). The full `primaryRadiusM` was tried and not taken: 6 mm is far too thick for a spruce's shoot, thin shoots stopped sinking and the pine came out a fifth narrower at 40 years.

Counted on random points of the space, each a blend of three presets, then with some `/traits/form` rows drawn anywhere in their bounds. Trees with leaves before, at 40 years, below 0.75 of the height they had under the old creep, with the same seedling. Found with 4 seeds a point, confirmed with 12:

| Points | Below 0.75 | Of |
|---|---|---|
| Blends of presets | 1 | 200 |
| and 3 random rows | 3 | 195 |
| and 10 random rows | 13 | 180 |

- 10 of the 17 are trees that cannot carry themselves; with weightless wood they come to three quarters of the old height or more. Their stem thickens little (`secondaryGrowth` of 0.31 or less), or the tip of a thin stem may bear 400 m2 of leaf and more.
- The other 7 stay below that with weightless wood too. Three of them have a crooked axis (`wanderRadPerM` above 2): the old creep pulled any stem upright for nothing, and now only a new ring does. The cause of the other four was not looked for.

| Random rows / point | Height, of before | Cause | `secondaryGrowth` | `rosetteLeafCap` | `primaryRadiusM`, mm | `fineShootLeafM2` |
|---|---|---|---|---|---|---|
| 3 / 44 | 0.06 | weight: stem hardly thickens | 0.06 | 0 | 8 | 0.01 |
| 3 / 151 | 0.49 | weight: over 400 m2 of leaf a tip | 1.00 | 478 | 7 | 0.01 |
| 10 / 44 | 0.54 | weight: stem hardly thickens | 0.06 | 410 | 8 | 0.01 |
| 10 / 46 | 0.72 | weight: stem hardly thickens | 0.31 | 82 | 211 | 1.96 |
| 10 / 135 | 0.72 | weight: stem hardly thickens | 0.01 | 130 | 102 | 0.93 |
| 10 / 142 | 0.73 | weight: stem hardly thickens | 0.19 | 0 | 6 | 0.01 |
| 10 / 152 | 0.67 | weight: over 400 m2 of leaf a tip | 1.00 | 482 | 6 | 0.03 |
| 10 / 172 | 0.73 | weight: over 400 m2 of leaf a tip | 1.00 | 457 | 6 | 0.05 |
| 10 / 188 | 0.62 | weight: over 400 m2 of leaf a tip | 1.00 | 485 | 8 | 0.03 |
| 10 / 192 | 0.66 | weight: stem hardly thickens | 0.09 | 0 | 6 | 0.02 |
| 0 / 89 | 0.69 | not looked for | 0.83 | 20 | 54 | 0.48 |
| 3 / 22 | 0.55 | crooked axis | 0.04 | 114 | 287 | 2.71 |
| 10 / 26 | 0.39 | crooked axis | 0.48 | 62 | 159 | 1.48 |
| 10 / 51 | 0.53 | not looked for | 0.07 | 419 | 7 | 0.03 |
| 10 / 123 | 0.64 | not looked for | 0.88 | 98 | 42 | 0.35 |
| 10 / 147 | 0.53 | crooked axis | 0.41 | 70 | 179 | 1.69 |
| 10 / 189 | 0.25 | not looked for | 1.00 | 170 | 9 | 0.01 |

The seedling keeps more trees small than the law does, under the old creep as under this law. It starts with nothing in reserve and as long as its first leaves dress. At 19 years, below 0.75 of the height a half-metre start gave: 2 of 200, 12 of 195, 30 of 180. No blend is without leaves then, but 2 of 195 and 9 of 180 are (2 and 6 under the old creep), where 3 of all are with the half-metre start. It hits points whose one shoot bears 3 m2 of leaf or more (14 of 21; the shipped presets end at 2.81): the seedling opens three such shoots at once and cannot pay for them. Not changed here.

A first shoot cut to what a seed can pay was tried and makes it worse. The leaf a shoot carries is one fixed size, so the small seedling can never save up for its first whole shoot. At 19 years, against the half-metre start under this law (200, 195 and 177 points):

| Start | Below 0.75 | Without leaves | Date palm |
|---|---|---|---|
| As is | 3, 14, 27 | 0, 2, 7 | 8.9 m |
| First shoot's leaf cut to 20 g of carbon | 40, 44, 63 | 34, 37, 53 | 0.5 m |
| Its length cut too | 39, 45, 62 | 38, 42, 54 | dies |
| Every shoot's leaf at most 0.2 m2 + 4 x height squared | 2, 11, 27 | 0, 3, 9 | 7.6 m |
| The same, all its parts scaled | 0, 14, 31 | 0, 3, 10 | 7.7 m |
| First stem long enough for 12 m2 of leaf a square metre of its height, at most a year's shoot | 1, 5, 14 | 0, 3, 1 | 8.9 m |

The last one moves no other shipped preset by more than 0.6 % at 19 years. Points die of their own shade: 12 to 140 m2 of leaf on a stem of 10 to 50 cm, until one lean year takes it all.

## Known limits

- On a tree whose top was cut, the limbs below swing up and their twigs turn with them, by up to 90 degrees over ten years (the test's bar).
- A twig on a shoot within a few degrees of plumb may turn by up to about 120 degrees round it in one year.
- On swollen, strongly focused trunks a ring folds past its neighbour on 23 of 60 trees, from 12, mostly by a millimetre or two; on amphora trunks on none, from 3. A swollen baobab's trunk folds past the test's bar on 6 of 48, from 2, the furthest to 0.96, from 1.76.
- A far spruce of 30 years takes a third more triangles (247 from 186 at the mean of 12) for a fifth more leaf area.

## Waiting for the fitted rows

- `every_step_of_a_young_birch_keeps_its_shape`: 26 of 48 past a bar, up to 2.9 of it; 12 before, up to 1.54.
- `every_step_keeps_the_height_the_outline_and_the_cover`: its young cherry, 13 of 48 past a bar, up to 3.79 of it; 5 before, up to 2.00.
- `wood_geometry_footprint_stays_bounded_across_all_six_species`: its caps are sizes of one tree a species. The shipped maple is up to 13 % over, the control willow up to 4 %, the shipped and the control spruce up to 1 %.
- The digests of grown trees and the generated parameter docs.
- Growing time: a birch of 40 years read 45 ms, from 30, on a busy machine. Not repeated on a quiet one.
