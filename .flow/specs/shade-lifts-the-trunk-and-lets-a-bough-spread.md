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

- **R1:** No new row, no species branch, no switch. Without neighbours every tree grows the same to the byte.
- **R2:** In a close wood a beech's longest side branch reaches at least half of its bough, at the mean of twelve trees.
- **R3:** A topped tree's new leader is treated as the trunk. Each of two equal stems is.
- **R4:** The clear trunk stands: the height of the lowest leaves within 5 % of before on each of the twelve presets, or the preset is named here.
- **R5:** Building the twelve takes at most 3 % more work together.
- **R6:** The host judges the twelve, today against new, before the pull request is ready.

## Boundaries

- The beech's own rows for a forest tree, and side branches 1 to 3 m behind a bough's tip, which stay short, come later.
- Shade from above is not touched. Under a closed roof even a beech's leader gives way; the rule, as before, speaks of shade at the side only.

## Decision Context

**Sources.** No source was found that supports this rule as such: none says that shade at the side strengthens the trunk's hold over its boughs and leaves a bough's own hold alone. None was found that contradicts it for shade at the side either. White pine speaks against strengthening even the trunk under shade from above. All were read as abstracts, not in full. The rule rests on the scans and on the look.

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
- R6: the host accepted the look and the rows of pine and willow on 30 Dec 2026. The beech's row waits for the owner, who sees that tree before it changes.

**Two faults beside the rule, cured here.** Both are on master too.

- A bent thick trunk could fold through itself. `relax` (`surface/shoulders.rs`) spreads a sharp bend over the rings beside it, and weighed them by how near they had come, so a tight bend drew its rings together to nothing and the corner went unseen. It now weighs them by how far apart they grew. This changes the drawn wood of thick stems that bend sharply, in the open too; their growth is the same.
- A quick look at a tree (`glimpse`) read only half the leaves of a tree with just over 4,000. It now reads 10,000, evenly spread.

**Tests.** The change moves every shaded tree, and older tests that rest on one tree or a few met others. No bar is moved without the host's word (host, 30 Dec 2026). [TESTS.md](../evidence/shade-lifts-the-trunk-and-lets-a-bough-spread/TESTS.md) has both builds over the same 24 trees.

| Test | State |
|---|---|
| A glimpse of a leaf's hang; a baobab's trunk folds | Cause cured, old bar passes |
| Acacia flattens; walk from beech to spruce; fruit in spring; four baobabs differ | Old bar, fails; the host decides |
| Leaves on a cut limb's wood; a dead limb's rings; a stump below its face; a new leader's needles | The original trees; `a-cut-holds-on-every-seed` cures the causes, and this branch joins it |
| A struck bough whips | One blow for every bough moved stout ones by 5 cm, on 3 of 24 oaks too little to see a twig lag. Struck in proportion now, on 24 oaks, bar of 1 cm unchanged; the least lag is 2 cm |
| A twig follows a bearer of three rings | Fails by one rounding step, 2e-18 m, since the cure of `relax`; the host decides |
| A narrowing cherry shoot | Leaves out a saw that is its bearer's: it was matched to the wrong cut on 1 of 12 |
| Limbs beside a birch's trunk 5, not 4; the beech's coarse wood under 12,100 points, not 11,500 | Readings of a changed tree, accepted by the host |
