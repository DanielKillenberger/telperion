# Three growth rules tried on the beech, on paper

29 Dec 2026. A throwaway build ([rules-trial.diff](rules-trial.diff)), no product code. It asks whether three rules close the gaps found in [our beech beside scanned ones](RESULT.md).

**None of the three earns its place yet.** New values for existing rows bring the beech from 15 to 32 m and near the yield table up to 80 years. The rules add little to that. Over the 12 figures the mean gap goes from 0.68 to 0.62 at best, where real beeches lie 0.46 apart. To the eye no combination looks like a beech: the crowns are too thin, or cones, and begin too low.

## What each rule brings to the beech

Each set of rules got its own search over the same 14 rows of the beech, on three seeds, against the first half of the scans. The table then reads nine trees of each at 100 years as points, like the scans.

| | Height, m | Trunk, cm | Mean gap | Lone bough, middle |
|---|---|---|---|---|
| Scans, first half | 28 to 38 | 44 to 90 | 0.46 | 0.46 |
| Today, closeness 1 | 14.5 to 16.2 | 43 to 50 | 0.68 | 1.28 |
| New rows, no rule | 29.8 to 34.2 | 50 to 54 | 0.64 | 1.05 |
| 1, the leader does not age | 31.8 to 34.6 | 49 to 54 | 0.81 | 1.19 |
| 1 and 2, main axes first | 29.8 to 35.3 | 60 to 71 | 0.62 | 1.12 |
| 1, 2 and 3, a taller wood | 30.5 to 33.4 | 49 to 54 | 0.75 | 0.61 |

Two separate searches gave 0.65 and 0.64 for the rows and 0.76 and 0.81 for rule 1. Differences of less than about 0.1 say nothing. The search was not quite even: the new rows and rule 1 had 192 tries, the second half of them also scored on the yield table and begun from the best trees of all sets. The last two sets had 96. In the set "1 and 2" the search turned rule 2 almost off (leader 1.07 times, side axes 0.78).

| Top height, m, mean of 4 seeds | 40 years | 60 | 80 | 100 | 120 |
|---|---|---|---|---|---|
| Yield table, class I | 15.4 | 23.1 | 28.6 | 32.5 | 35.4 |
| New rows, no rule | 15.9 | 25.4 | 31.6 | 32.6 | 32.5 |
| Rule 1 | 17.3 | 25.8 | 32.8 | 33.6 | 33.6 |
| 1, 2 and 3 | 17.4 | 24.1 | 29.2 | 32.2 | 32.7 |

All of them stop near 100 years. The real tree gains almost 3 m more by 120. No set gives the slow levelling.

## 1. Height slows the leader, not its years

**Tried:** the trunk's own age stands still. What slows the leader is the law the engine has, `hydraulic_g`: supply halves where height and path reach about 1.1 × `heightScale`. At today's 120 that is 132 m, about where [Koch et al. 2004](https://doi.org/10.1038/nature02417) put the limit of the tallest redwoods (122 to 130 m; read as abstract). For a beech, which [Kew](https://powo.science.kew.org/taxon/urn:lsid:ipni.org:names:305836-2/general-information) gives up to 42 m (read in a search summary), 44 to 50 fits the curve. So no new law is needed, only a true row.

**The clock** would keep ageing limbs from their birth, and no longer the trunk. Letting the trunk age but not its vigour was tried too: limbs near the top are then born old and the top stays bare.

**Result:** it works, but the beech does not need it to reach the height, and it does not give the levelling. The leader now stops because its light no longer pays for its upkeep, which is again a sudden end.

**Other trees:** at their own age, 21 of 23 change by 1.1 m or less; the beech preset loses 2.3 m and the date palm gains 2.4. At twice the age the Scots pine falls from 40 to 29 m, the date palm grows from 31 to 38, the birch falls from 22 to 20.

**Source:** [Mencuccini et al. 2005](https://doi.org/10.1111/j.1461-0248.2005.00819.x), four species: size, not age, accounts for the decline; grafts of old trees grow like young ones. Read as abstract. It supports the direction, not a formula.

## 2. The leader in the light keeps its share

**Is the shared carbon the reason a well-forked beech stays low? Yes, but not alone.** `paStepBranch` 0.14 against 0.28, years 30 to 49:

| Seed | Longest possible shoot | It gets, at 0.28 | At 0.14 | Leader's light | Height at 100 |
|---|---|---|---|---|---|
| 4 | 0.65 m in both | 45 % | 31 % | 0.61, 0.49 | 30.0, 21.8 m |
| 604 | 0.59 m in both | 46 % | 29 % | 0.61, 0.36 | 28.5, 19.7 m |
| 304 | | 42 % | the leader died at 12 years | | 26.4, 10.4 m |

The leader could grow as far in both trees and gets less. Its own limbs also shade it, and in seed 304 they overtook it. With ten times the weight it reaches 33 to 37 m at 0.14.

**Tried:** the leader's weight in the yearly sharing times 1 to 10, and each further order of side axis times 0.1 to 1. A leader strictly first starves the limbs: with the beech's own ageing a bare pole is left. Mild values bring height and shorten limbs in the same measure. It moves the trade-off, it does not lift it.

**What lifted it was a row:** `branchReadiness` 4.45 to about 1.6. Fewer side shoots a year leave more for each.

**Other trees:** at weight 2 and side axes 0.4, trees of 7 m and more grow up to 62 % taller (oak 11 to 15 m, plane 20 to 26, Laurelin 34 to 56) and most crowns narrower. Every species would have to be fitted again.

**Sources:** [Palubicki et al. 2009](https://algorithmicbotany.org/papers/selforg.sig2009.html), read in the paper: at each fork the main axis gets λQm / (λQm + (1−λ)Ql) of what arrives, by the light each side catches, with λ between 0.46 and 0.54. A small bias is enough there because it counts again at every fork. Ours was tried by order, not by fork. [Wilson 2000](https://pubmed.ncbi.nlm.nih.gov/10811784/), read as abstract: a side branch under a strong leader sends more of its own carbon to the stem and can run short.

## 3. The neighbours stand as tall as the tree

**It does not do what was hoped.** On the tree with all three rules:

| Wood's height, share of the tree's | 0.4 | 0.54 | 0.7 | 0.85 | Scans |
|---|---|---|---|---|---|
| Lowest limb, share of height | 0.13 | 0.15 | 0.15 | 0.16 | 0.41 |
| Trunk, cm | 69 | 51 | 35 | 24 | 52 |
| Lone bough | 0.61 | 0.69 | 0.91 | 1.15 | 0.46 |

On the tree with rules 1 and 2 the lowest limb rises from 0.21 to 0.28, with a trunk of 26 cm and a lone bough of 1.86. The tree starves before its low limbs go. Left free, the search chose 0.54, which is today's 0.5. The spec that built the wood found the same for the pine ([its paper](../../specs/a-clear-trunk-comes-from-the-tree-s-neighbours.md), "The wood"). So neither a rule nor a row; my own guess in the earlier result was wrong. An open-grown tree has no wood and stays as it is.

## 4. The rows that move

The best values without a rule. They are a place to start fitting by eye, not a preset: this tree is still too thin and too crooked.

| Row | Today | Found | |
|---|---|---|---|
| `crownArrest` | 0.6 | 0, set | the flat-top law |
| `branchReadiness` | 4.45 | 1.6 | the strongest new lever |
| `paAgingRate` | 0.024 | 0.015 | |
| `paStepBranch` | 0.28 | 0.23 | |
| `sympodialAbort` | 0.4 | 0.02 | |
| `shootMaxM` | 0.67 | 0.83 | |
| `neighbourCloseness` | 0.32 | 1 | for a tree in a wood |
| `lateralPitchHi`, `lateralAngleTarget` | 0.1, 0.2 | 0.81, 0.49 | limbs rise more |
| `tropism`, `tropismHi` | 0.43, 0.19 | 0.48, 0.39 | |
| `insertionPaSlope` | 0.32 | -0.12 | |
| `wanderRadPerM`, `wanderHi` | 0.25, 0.95 | 0.65, 2.2 | too crooked to the eye |

Six more were tried off that tree and hardly move the figures: `sympodialOrderDecay`, `budStockPerM`, `acrotonyStart`, `lateralPlanarity`, `phototropism`, `insertionRad`. `shootOrthotropy` 0.5 makes it worse.

## What is still missing

With new rows and no rule, against the scans:

- **The crown is too thin.** A real limb carries 9 to 14 m of wood a metre, ours 6 to 8 (four scans, two of our trees, read the same way). It is not that ours carry it further in: 0.35 to 0.37 of it leaves the outer half, real 0.29 to 0.43.
- **Limbs are too thin beside the trunk,** 0.26 against 0.42, and carry 0.5 long side branches a metre against 1.2.
- **The lowest limb** stands at 0.23 of the height against 0.41. Nothing tried lifts it past 0.28 in a tree whose trunk is 40 cm or more.

One cause could lie behind all three: our tree may earn too little for its height, so it can have a tall trunk or a full crown and not both. That is a guess. The check is to compare our tree's leaf area and yearly wood with measured beech stands before any rule is written. Checked since, and wrong: [CARBON.md](CARBON.md).

## Recommendation

1. Build none of the three rules now.
2. Check the beech's yearly carbon against measured stands. It costs no engine change.
3. Only then fit the beech's rows by eye, starting from the table above.
4. If a rule is wanted for its own sake, take 1: it needs no new parameter and moves the other trees least at their own ages. It must first be looked at on the old Scots pine and the date palm.

## Weak points

- The search is a rough one: 96 to 192 tries over 14 to 18 rows. A better tree may exist in every set.
- The search read trees from their own wood and gave height more weight; the table reads them as points. That is why their order differs.
- Rule 1's row and the leader's weight were fitted on the beech alone.
- The effect on other trees is two seeds each and measured, not looked at.
- Nine further scans by the same rule were fetched for a final check. They are unread, because no rule is ready to be judged.
