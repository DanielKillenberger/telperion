---
id: a-twig-keeps-the-way-it-once-grew
title: A twig keeps the way it once grew
after: [fruit-stays-on-the-tree-through-the-winter]
---

## Goal

When the buds open in spring, the twigs of last year's wood are laid out anew: a few turn or shorten, and one in twenty to one in four is gone at once. A twig should keep the way it once grew, and those the tree gives up should thin out over the spring.

## Acceptance Criteria

- **R4** *(done, in `fruit-stays-on-the-tree-through-the-winter`)* A young tree keeps its height on the day its buds open. The rest of this spec stays parked.
- **R1** A twig that stands before and after bud burst keeps its direction and its length, apart from what its limb's own bend and growth move it. The red test is the cherry's far tip (Decision Context).
- **R2** The twigs a tree gives up go over the weeks of spring, none of them in one moment. The red test counts the tips of last year's wood day by day over bud burst.
- **R3** [inferred] Growth takes at most 5 % more time and memory on a spruce of 100 years.

## Boundaries

- How many leaves a tree bears in summer does not change.
- No species branch.

## Decision Context

- Host, 29 Dec 2026: allowed at bud burst for the winter's spec, and to be a spec of its own.
- **The cherry's far tip**, Yoshino cherry, 24 years: 31 cm away between autumn and spring. Its foot moves 3 cm. Its side twig turns by about 25 degrees and is 5 cm shorter, while the mother twig keeps its way within about 2 degrees.
- **A limb that grows on shortens its twigs**, one of them from 0.69 to 0.49 m.
- **Of the tips standing before bud burst there stay**, at 12 / 24 / 40 years: spruce 91 / 91 / 93 %, pine 76 / 86 / 88 %, cherry 74 / 83 / 87 %, birch 87 / 93 / 95 %.
- Likely cause, read in the code: a twig is laid each year as if it had grown in that year's light and by that year's limb (at the cherry's tip the light fell from 0.55 to 0.38). Which of the two turns it is not isolated.
- For flowering ends the winter's spec already keeps what their twigs were laid by, until last year's fruit has fallen (`pipeline/grow/autumn.rs`). For all twigs of the 99-year spruce the same rows are 6.9 MB, a third of what its session holds.

- **First step taken, 30 Dec 2026 (host's choice, rule 1 below).** A limb lays its twigs as last summer did until its new shoots have their length. R1, R2 and older trees stay here.
- **Why a tree got lower.** In winter its top is a twig on last year's topmost limb. When the buds open that limb bears a new one and no longer ends. By the law its twigs then stand elsewhere, are another number and reach less far; its wood and its light changed as well. Keeping the lengths alone left 119 trees lower, the worst by 32 %.
- **The three rules tried**, on 576 trees (oak, birch, spruce, beech; 1, 2 and 4 years; 48 seeds), counting those more than 0.3 % below their winter height:

| What a limb keeps | The day after bud burst | At the birthday | Price |
|---|---|---|---|
| nothing | 194, worst 40 % | 32, worst 14 % | none |
| 1. last summer's layout until the new shoots have their length | 7, worst 1 % | 32, worst 14 % | 1.6 MB on the 100-year spruce |
| 2. the same for a whole year | 19, worst 12 % | 2, worst 5 % | 5 to 10 % more twig wood at 40 years |
| 3. what it was first laid by, for life | 8, worst 2 % | 3, worst 2 % | 53 to 124 % more twig wood at 40 years, 15 % more leaves on the spruce |

- **What rule 1 puts off.** About nine weeks after bud burst the twigs are laid anew, on every limb in one moment, for all new shoots have their length on the same day. 36 of the 576 trees are then lower than in winter, the worst by 15 %. Rule 3 is the real cure, and changes every mature tree.

## Open Questions

- Whether a twig keeps the light of its first year, or follows it slowly.
