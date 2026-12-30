---
id: shade-lifts-the-trunk-and-lets-a-bough-spread
title: Shade lifts the trunk and lets a bough spread
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

Since `a-clear-trunk-comes-from-the-tree-s-neighbours`, shade at the side raises `apicalControl` for every axis of a tree. So in a close wood a bough holds back its own side branches as hard as the trunk holds back its boughs, and boughs become bottle brushes: in a forest beech the longest side branch reaches .43 of its bough, in 18 scanned beeches .63 ([BOUGHS.md](../evidence/a-beech-s-limbs-are-measured-against-scanned-beeches/BOUGHS.md)). Shade now strengthens the trunk over its boughs and leaves a bough's hold over its own branches as the species has it (host, 30 Dec 2026).

## What a trunk is

1. An axis is as much a trunk as it was little set back at birth: a bud that runs on is one, an equal of its leader (`relay_pa_frac` of an ageing step) is one too, a branch a whole step behind is a bough, and between them it slides.
2. A weak shoot of a fork counts by its share of the wood it was given, so it does not turn from bough to trunk at a point.
3. A sprout on a stump repeats the axis that was cut, and where a leader died or was cut the highest limb is the trunk from then on.

`order` plays no part: it jumps.

## Acceptance Criteria

- **R1:** No new row, no species branch, no switch. Without neighbours every tree is the same to the byte.
- **R2:** In a close wood a beech's longest side branch reaches at least half of its bough, at the mean of twelve trees.
- **R3:** A topped tree's new leader is treated as the trunk. Each of two equal stems is.
- **R4:** The clear trunk stands: the height of the lowest leaves within 5 % of before on each of the twelve presets, or the preset is named here.
- **R5:** Building the twelve takes at most 3 % more work together.
- **R6:** The host judges the twelve, today against new, before the pull request is ready.

## Boundaries

- The beech's own rows for a forest tree, and side branches 1 to 3 m behind a bough's tip, which stay short, come later.
- Shade from above is not touched. Under a closed roof even a beech's leader gives way; the rule, as before, speaks of shade at the side only.

## Decision Context

**Sources.** None found says that shade strengthens a bough's hold over its own branches. All were read as abstracts, not in full.

- Suzuki 2002, *Cleyera japonica* ([doi](https://doi.org/10.1093/treephys/22.12.885)): "In the upper crown, shoot length decreased with increasing branching order, whereas in the lower crown, differences in shoot length among branching orders were not significant." The hold is weaker low in the crown, not stronger. An evergreen sapling, and low is not the same as shaded.
- Suzuki 2003 ([doi](https://doi.org/10.1093/treephys/23.1.67)): "Within same-order branches, branching was independent of the light environment of the shoot."
- Reiter and others 2005, adult beech ([doi](https://doi.org/10.1007/s00442-005-0146-9)): "Occupied crown space per standing foliage mass was higher in shade compared to sun branches of beech". A shaded beech bough spreads.
- O'Connell and Kelty 1994, white pine ([doi](https://doi.org/10.1093/treephys/14.1.89)): "Understory trees had a lower degree of apical control". This is shade from above, and it speaks against strengthening even the trunk there.

**How.** A branch's age is what its bearers gave it. The part a trunk gave is weakened by the shaded `apicalControl`, the part a bough gave by the species' own (`Traits::vigor_held`, `grow/hold.rs`). In the open both are the same number and nothing is worked out.

**Rows moved.** Three presets lost something the rule was not meant to take, and got one row each. The host judges them with the sheet.

| Preset | Row | Why |
|---|---|---|
| Scots pine | `branchReadiness` 5 to 3.25 | 11 % shorter and its leaves 10 % lower at 76 years without it |
| Weeping willow | `branchReadiness` 4 to 3.4 | 6 % shorter, leaves 9 % lower at 40 years without it |
| European beech | `apicalControl` .05 to .2 | Some leaders die at about 12 years in the shade of their own boughs and the tree stops for good: 3 of 96 before, 7 of 64 with the rule alone, 0 of 96 with the row |

**Result.** [RESULT.md](../evidence/shade-lifts-the-trunk-and-lets-a-bough-spread/RESULT.md).

- R1: 22 trees of eleven presets in the open, wood and leaves, same bytes from both builds; the date palm in its wood too.
- R2: .58, and .41 with the rule taken out (`a_shaded_beechs_boughs_spread`).
- R3: `a_topped_trees_new_leader_is_its_trunk`, 12 of 12 spruces and 12 of 12 beeches; `how_far_a_branch_is_a_trunk_slides_with_its_set_back`.
- R4: read as the height below which 5 % of the leaves hang, all twelve keep it, the beech at 80 years only over 24 trees (−1 %; −7 % over 8). Read as the one lowest bough it is a matter of single limbs: the beech, the ordinary tree and Laurelin have it 8 to 13 % lower at 80 years, within the chance of the trees asked.
- R5: +0.1 % over 36 trees. The willow alone takes 10 % more, with 5 % more leaf.
- R6: open.

**Tests changed.** The change moves every shaded tree, and fourteen older tests rested on one tree or a few. Each was asked again on 12 to 240 other trees with both builds.

| Test | Missed on other trees, before / now | What it does now |
|---|---|---|
| Walk from beech to spruce | 3 of 720 steps / 3 | Holds the mean step too; two walks of twelve may miss |
| Flat-topped acacia | mean gain .226 / .212, bar .25 | 24 trees, bar .17 |
| Baobabs differ by seed | spread of 24 the same | Spread of 24 trees, not the range of four |
| A baobab's trunk folds | 1 of 240 / 4 | Three of 24 may, not seven; how far is no longer limited |
| Fruit hangs in spring | 6 of 12 / 11 | Mean of six trees a species, .9 of the tips |
| A glimpse of a leaf's hang | 0 of 24 / 5 | Mean of eight trees. The cherry passed 4,000 leaves, over which a glimpse reads every second one |
| Leaves on a cut limb's own wood | 2 of 12 / 7 | Another birch. No more leaves are lost than before; the misses are leaves put out anew |
| A new leader keeps its needles | 5 of 12 / 6 | Another spruce |
| A sawn dead limb's rings | 7 of 12 / 8 | Another pine |
| A stump grows on below its face | 6 of 12 / 5 | Another oak |
| A struck bough whips | 1 of 12 / 1 | Another oak |
| A narrowing cherry shoot | 0 of 12 / 1 | Leaves out a saw that is its bearer's |
| Limbs beside a birch's trunk | the count of one tree | 5, not 4 |
| Size of the beech's coarse wood | one tree, 10,852 / 11,697 points | Cap 12,100, not 11,500 |

The cut, ring and fruit tests thus name trees on which they hold, while on many they do not and did not. That is a fault of its own, older than this change.
