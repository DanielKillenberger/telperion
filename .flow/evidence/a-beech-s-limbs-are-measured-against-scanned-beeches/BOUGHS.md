# Why our boughs are bottle brushes

30 Dec 2026. Follows [FREE-BEECH.md](FREE-BEECH.md).

**Finding.** In the wood, a bough holds back its own side branches as hard as the trunk holds back its boughs. One rule does both: the neighbours' shade raises `apicalControl` for every axis of the tree (`Traits::shaded`, `grow/trait_curves.rs`, since #487). The same rows grown alone, where the rule rests, give side branches as long as the scanned ones. No existing row tells the trunk from the boughs here. The best existing rows cure the brush and pay with height and width.

## Measured the same way on both

A bough is what leaves the trunk above .3 of the height; the twelve with the most wood count. The way on at each parting is the child with the most wood beyond it. Side branches under .3 m are dropped in both. The scans split well enough into boughs: all 18 forest beeches could be read. Medians, 100 years:

| | 18 scans | Rows of FREE-BEECH | Range over the scans |
|---|---|---|---|
| Bough length, m (share of height) | 8.1 (.25) | 7.7 (.32) | 5.0 to 15.1 |
| Greatest width of the spray over its length | .39 | .36 | .31 to .50 |
| First strong side branch, share of the length | .17 | .08 | .08 to .27 |
| Longest side branch over the bough | **.63** | **.43** | .50 to .74 |
| Mean of the three longest | **.51** | **.39** | .42 to .59 |
| Share of the spray within a tenth of its length of the axis | **.45** | **.54** | .35 to .61 |

"Strong" is a quarter of the bough's length or more. Ours are seeds 131 to 136. Other sets of seeds gave .39 to .44 for the longest side branch and .54 to .61 for the last row.

**So the width is not the difference.** A few side branches reach out in ours too. What is missing is the many long ones between.

**Clearest is how side branches lengthen behind the tip.** The longest two a bough, m, at each distance back from its tip:

| Metres behind the tip | 0 to 1 | 1 to 2 | 2 to 3 | 3 to 4 | 4 to 6 |
|---|---|---|---|---|---|
| 18 scans | .55 | 1.26 | 1.78 | 2.28 | 3.65 |
| Ours, in the wood | .55 | .67 | .89 | 1.28 | 2.60 |
| **Ours, the same rows alone** | .62 | 1.35 | 2.06 | 2.71 | 4.08 |

A real side branch gains about .6 m for each metre its bough gains. Ours stands still for three metres. There are enough of them, so births are not the fault.

## The suspects, one at a time

Four seeds, 100 years, in the wood. Scans: .63, .51, .45.

| | Longest | Three longest | Near the axis | Height, m |
|---|---|---|---|---|
| Rows of FREE-BEECH | .44 | .38 | .54 | 25.1 |
| `paStepBranch` .05 instead of .13 | .64 | .58 | .27 | 20.1 |
| `branchReadiness` 2 / 5 instead of 3 | .43 / .40 | .39 / .36 | .57 / .53 | 27.0 / 22.3 |
| `apicalControl` .25 / .7 instead of .48 | .47 / .39 | .43 / .35 | .47 / .62 | 23.9 / 25.7 |
| `crownArrest` 0 instead of .7 | .42 | .37 | .57 | 26.8 |
| `paAgingRate` .004 instead of .008 | .49 | .46 | .43 | 22.5 |
| `sympodialAbort` .2 / .4 instead of .05 | .60 / .70 | .52 / .60 | .38 / .27 | 22.8 / 19.9 |
| `lateralPlanarity` 1 instead of .05 | .43 | .37 | .56 | 24.9 |
| **Shade rule off** (test build) | .62 | .56 | .32 | 19.9 |
| **Shade rule off only for what boughs bear** (test build) | .60 | .53 | .38 | 23.1 |

- **`paStepBranch` is half of it.** It works on boughs as on the trunk: a side branch of a bough starts two steps old. By itself that costs little. An axis's vigour is (1 − age) to the power λ / (1 − λ), λ being `apicalControl`. Shade lifts λ toward .95, the power climbs steeply, and the second step is crushed. Alone the same step does no harm.
- **`branchReadiness`, `crownArrest` and planarity are not it.** Light inside the bough was not tested by itself; with the shade rule off the boughs are right under the same light, so it is not the main cause.
- The test build is [bough-rule-diagnosis.diff](bough-rule-diagnosis.diff). It is a measuring tool, not a change to take.

**Can existing rows tell trunk from bough?** Not here. `sympodialOrderDecay` tells them apart, but only to make boughs fork less than the trunk; we need the reverse.

## The best by existing rows

`sympodialAbort` .2, `paStepBranch` .24, `branchReadiness` 2.5, `paAgingRate` .005, neighbours at .7 of its height, the rest as in FREE-BEECH: [bough-beech.json](bough-beech.json). Six seeds not used for choosing (131 to 136), three of them alone.

| | Wanted | FREE-BEECH, 100 / 130 years | Best rows, 100 / 130 | Test build with `paStepBranch` .17, 100 / 130 |
|---|---|---|---|---|
| Longest side branch over the bough | .63 | .43 / .40 | .61 / .61 | .56 / .54 |
| Spray width over length | .39 | .36 / .34 | .43 / .40 | .47 / .50 |
| Near the axis | .45 | .54 / .59 | .40 / .42 | .45 / .45 |
| Height, m | 24, rather 26 | 24.6 / 28.0 | **23.5** / 26.6 | 24.3 / 27.5 |
| Crown width over height | .34 | .51 / .45 | **.58 / .57** | .34 / .33 |
| Leaf area over ground | 4.2 to 5.6 | 4.1 / 5.0 | **3.3 / 3.8** | 5.7 / 6.5 |
| Radius at .975 of the height | .40 | .32 / .71 | .31 / .39 | .49 / .59 |
| Alone, width over height | .6 to .8 | .95 | **.99 / 1.06** | .91 / not measured |

- **By eye** the best rows give real leaf masses, and no boughs shoot out at the top at 130 years. But two or three lone arms stand out low on the trunk, and the tree is squat. I would not adopt them.
- **By eye** the test build looks most like scans B and D: a narrow, full column.
- A near rival by existing rows (`sympodialAbort` .2, `paStepBranch` .21, `branchReadiness` 4.5) had height, width and leaf area right at 100 years (24.6 m, .34, 5.8; seeds 121 to 126) and was a brush again at 130 (.31, .85 near the axis). Dropped.
- **Why boughs turn to brushes with age:** the ageing clock adds to the two steps. A slower `paAgingRate` cures that and costs about 1.5 m.

## Proposal, not built

**Shade strengthens the trunk over its boughs, not a bough over its own branches.** `Traits::shaded` keeps raising `apicalControl` between the trunk and what it bears. Between a bough and what the bough bears, the species' own `apicalControl` counts. No new row.

- **The cause in the plant:** what the rule was made for is the race for height, trunk against limbs. Its input is the sky taken from the stem as a whole, so it says nothing about one bough. That a shaded beech bough spreads flat and wide is common knowledge, but no source was read for it here, and one should be before building.
- **What it touches:** 11 of the 12 shipped presets stand among neighbours, so they would all change; trees in the open would not. All need a look before and after.
- **To settle first:** a stem that has become a second trunk (`reiter`) should count as trunk. The test build ignores that.
- **Not solved by it:** 1 to 3 m behind the tip its side branches are still short (.70 and 1.22 m against 1.26 and 1.78), leaf area at 130 years is above the wanted range, and alone the tree is still too wide.

## Weak points

- A laser loses thin twigs, and we have two to four times as many side branches a metre near the tip. Leaving out our wood under 1.5 mm radius in the table by distance, and counting quarter-metre cells for the share near the axis, softens this. Dropping everything under 2 mm made ours look worse (.39), not better.
- The method was not tried on a tree of ours scanned and rebuilt as the scans were. The scans' skeletons may join branches wrongly; the earlier test of a reader on such trees is in [RESULT.md](RESULT.md).
- The scans have no known age. They are 28 to 38 m tall, ours 24.
- The share of the crown's hull filled was measured too: .44 in the scans and .61 in ours at .7 to .8 of the height, .57 and .62 above .9. It counts our fine twigs in full, so it is not used as proof.
- Results on six seeds move: the best rows had 24.6 m on the four seeds they were chosen by and 23.5 m on fresh ones.
- Choices by eye are their maker's. No preset was changed.
