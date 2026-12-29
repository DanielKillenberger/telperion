---
id: the-yoshino-cherry-is-broad-again
title: "The Yoshino cherry is broad again"
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

The shipped Yoshino cherry is the broad, low tree it was in 0.6.2, a cloud of flowers on limbs that start at 1 to 2 m. Since #487 it stood taller and narrower, with thin limbs near the ground and a quarter fewer flowers.

## What is known

Measured on 29 Dec 2026 at 40 years, seeds 1 to 11 and 42, mean and standard deviation. Height and width are those of the drawn leaves; width is the mean over twelve bearings without the outermost 0.5 % on each side. The first limb is the lowest that carries at least 1 % of the shoot tips. Share of three limbs: what the three largest carry of all shoot tips. Rise: the limbs' angle above level over their first 1.5 m.

| | 0.6.2 | before this change | after |
|---|---|---|---|
| height, m | 7.07 ± 0.46 | 7.77 ± 0.55 | 7.11 ± 0.57 |
| crown width, m | 6.27 ± 0.71 | 5.74 ± 0.81 | 6.00 ± 0.73 |
| width / height | 0.89 ± 0.08 | 0.74 ± 0.08 | 0.84 ± 0.07 |
| first limb, m | 1.50 ± 0.42 | 0.67 ± 0.41 | 1.51 ± 0.60 |
| leaf in the top third | 0.48 ± 0.08 | 0.38 ± 0.11 | 0.49 ± 0.08 |
| flowers, thousands | 124.0 ± 19.3 | 91.7 ± 8.8 | 123.8 ± 13.8 |
| share of three limbs | 0.59 ± 0.10 | 0.43 ± 0.08 | 0.41 ± 0.05 |
| rise of the limbs, degrees | 47 ± 5 | 52 ± 4 | 39 ± 4 |

Seeds 13 to 24 took part in the fitting. Seeds 25 to 40 did not: there 0.6.2 stands 6.83 m high, 0.86 as wide as high, first limb at 1.44 m, 115,900 flowers; after this change 7.26 m, 0.80, 1.43 m and 115,700; before it 7.57 m, 0.74, 0.70 m and 91,200.

At other ages, width / height and flowers in thousands:

| age | 0.6.2 | before | after |
|---|---|---|---|
| 10 | 0.60, 7.6 | 0.61, 5.5 | 0.63, 5.8 |
| 20 | 0.72, 33.9 | 0.64, 23.5 | 0.70, 31.2 |
| 80 | 0.92, 243 | 0.87, 258 | 1.04, 350 |

**What moved it.** #487 (`8d61604e3`) alone. The tree of the commit before it reads 7.41 m, 0.84, first limb 1.50 m and 110,800 flowers, and the tree of #487 is the tree of today. Three things in it did it, told apart by putting rows back: a tree starts as a real seedling and no longer as a bare half-metre stem, so its first limb is near the ground whatever the other rows say; the wood round it makes it narrower (0.76 with it, 1.01 without, at the old leader); the raised leader (`apicalControl` 0.13 to 0.35) costs about half of the lost flowers. Every leaf drawn (#499) moved no measure by more than 0.02, and the woken shoots (#501) moved none.

## Acceptance Criteria

- **R1:** Over the twelve seeds the means of height, crown width, width / height, first limb, leaf in the top third and flowers lie within one standard deviation of 0.6.2's, and hold on seeds that were not fitted.
- **R2:** It reads as a Yoshino cherry beside photographs, in flower, in leaf and bare, at seeds 42, 1, 2 and 3. The host judges.
- **R3:** Only rows under `/traits/form` move, through `tune`; no physiology row, no engine code, no other tree.
- **R4:** The generated tables are current, and the tests that name the cherry pass.

## Boundaries

- No parameter is added. A tree people saved keeps its own values.
- The exact outline of a 0.6.2 seed does not come back; the character does.

## Decision Context

- 28 Dec 2026: the host judged the cherry of #487 better on one tree and as good on the other, and the owner agreed (`a-clear-trunk-comes-from-the-tree-s-neighbours`, R8). 29 Dec 2026, host: over twelve seeds it is too narrow, so its habit comes back for 0.7.
- 29 Dec 2026, builder: `apicalControl` stays at 0.35, so the line in the changelog about five stronger leaders stays right. Putting it back to 0.13 returns flowers but neither the width nor the first limb.
- 29 Dec 2026, builder: twelve rows move, because no single one does it. `branchReadiness` alone lifts the first limb, to 0.93 m at most. Fewer side buds (1.9 for 3.6) with longer yearly shoots lift it to 1.5 m, wide insertion with a lower target angle spreads the crown, tips that end more often keep it low, and `budStockPerM` with `fineShootLeafM2` set the flowers. `crownArrest`, `apicalRelaxHeightM` and `wanderHi` were tried and put back: they changed nothing at 40 years, and the first two made the tree of 80 years 1.27 times as wide as high.
- **What did not come back:** 0.6.2's few stout limbs. The crown now stands on about eleven limbs of similar size where three carried most of it, and they leave flatter. Two sets of rows that did bring them back spread the width of the twelve trees about twice as far as 0.6.2 and left some with crowns in storeys. No form row says how long a sapling stays unbranched, which is what the old bare stem did by accident; that would be an engine change.

- 29 Dec 2026, builder: five of the core's own checks of cuts, wind and a planted wood failed with the new crown. They keep the crown they were measured on, as `controls::narrow_cherry`, with every assertion as it was; the spruce's do so with `controls::rising_spruce`. What they show on the new crown is real for a cherry that is cut, and is `a-cut-cherry-shows-all-its-leaf-and-no-wood-in-the-cut`. The planted wood is chance: over four times nine trees the wood's bare share differs by 0.04 on average, the bar is 0.08, and the nine of the check differ by 0.09.

## Open Questions

- None.
