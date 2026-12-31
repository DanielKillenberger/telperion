---
id: a-limb-lays-as-much-twig-as-its-leaves-need
title: A limb lays as much twig as its leaves need
after: [each-leaf-of-a-crowded-twig-has-its-own-spot]
---

## Goal

A limb's leaf and its twigs come from the same leafy shoots, so there is twig enough for every leaf to stand at a joint of its own. Today some limbs carry hundreds of leaves on a hand's width of twig. Those leaves cost drawing time and shade the crown, and most of them hide in each other.

Who asked: the host, 30 Dec 2026. **Draft, parked. It changes how crowns look, so the owner decides whether it is built.**

## What is known

Read and measured on 30 Dec 2026, on the join of #600, #594, #612, #614 and #616.

A limb's leaf is that of all its counted leafy shoots. How many twigs it lays goes by about the square root of that number, and no further than the buds along the limb allow (`LaidBy::new` in `grow/twigs.rs`). How long a twig is follows the species, the light and its own draw. Nothing compares the twigs with the leaf.

Two limbs, at 12 years, on the preset's seed:

| | Leaf | Leaves drawn | Twig laid that bears leaf | Leaves per cm |
| --- | --- | --- | --- | --- |
| Weeping willow | .42 m² | 735 | 12 + 5 + 6 cm | 33 |
| Silver birch | .48 m² | 550 | 20 + 8 + 9 cm | 15 |

With one leaf every 2.5 cm the willow's limb would need some 18 m of twig and the birch's some 14 m. The 2.5 cm is a round figure to show the size of the gap, not a sourced value.

How many limbs have five or more leaves in one spot, a sign of such crowding: 535 of 2,622 on the willow of 50 years, 97 of 2,896 on the birch.

## Acceptance Criteria

- **R1:** The length of leafy twig a limb lays follows from the leaf it bears and the species' own distance between leaves, by degree and with no cap.
- **R2:** The leaf a tree carries, and how its wood grows, do not change. If they must, the builder stops and asks.
- **R3:** No limb carries more than a stated number of leaves per joint, set before the build from sources on the species.
- **R4:** Willow, birch, maple, oak, beech, both conifers and the cherry are shown before and after, whole and one bough from 3 m, beside photographs. The owner judges them.
- **R5:** The spec reports growing time, memory and the time of a frame before and after. More twig costs all three.
- **R6:** Every shipped species still meets its own measures, or is fitted again.

## Boundaries

- No species is named in the code.
- Where leaves stand on the twigs there are, and how they turn, is the work this one follows.

## Too many shoots, or too little twig?

Measured on 30 Dec 2026, on the preset's seed. Medians of the most crowded tenth of limbs beside the tenth round the middle, ordered by counted shoots per metre of leafy twig. A counted shoot is what the grower feeds and shades: 10 cm with 600 cm² of leaf on the willow, 6.9 cm with 400 cm² on the birch.

| | Counted shoots per m of twig | Drawn shoots per m of twig | Counted shoots per m of limb | Twig laid by the limb |
| --- | --- | --- | --- | --- |
| Willow, 12 years | 17.3 / 2.1 | 487 / 30 | 23 / 28 | 29 / 167 cm |
| Willow, 30 years | 6.6 / 1.7 | 174 / 19 | 27 / 26 | 41 / 128 cm |
| Willow, 50 years | 4.6 / 1.2 | 113 / 13 | 27 / 26 | 57 / 152 cm |
| Birch, 12 years | 16.7 / 2.9 | 125 / 26 | 34 / 37 | 47 / 159 cm |
| Birch, 30 years | 9.3 / 2.8 | 80 / 24 | 36 / 37 | 46 / 107 cm |
| Birch, 50 years | 8.0 / 2.4 | 68 / 20 | 37 / 37 | 43 / 89 cm |

Crowded / median. The crowded tenth bears 15 to 19 % of the tree's leaf.

- **It is not a growth fault of these limbs.** For their length they count no more shoots than the median limb. Nearly all are filled to their capacity (`bearer_n_cap`), which goes by the limb's length and thickness: half at birth, the rest renewed and added up to it.
- **It is too little twig.** Crowded and median limbs both lay one twig, and the crowded one's is a half to a sixth as long. A twig's length goes by the species' reach, the light, the limb's thickness and a draw (`twigs.rs`, `reach` and `of_primary`), never by the leaf it is to bear. The crowded limbs are the thicker ones: 20 mm in radius against 9 on the young willow, 24 against 9 on the birch, and over half of the willow's are its main stem.
- **The tree as a whole has twig enough:** 143 m on the willow of 12 years for 33 m of counted shoots, 208 m for 43 m on the birch. It lies on other limbs.
- **What a real tree has: unknown.** For the birch one number was found, two or three leaves on a short shoot (Kull 2003, PMC4242242); its text gives no shoots per metre and no share of leaf on short shoots. For *Salix babylonica* or *alba* nothing was found. So whether the capacity itself, 4.6 shoot lengths per length of limb for every species (`spray_pack`), is too high for all limbs is open too.

## Recommendation

Written by the builder, 30 Dec 2026. The owner has not decided.

- **Willow: more twig on the limbs that have too little,** which is this spec, but narrower than first drafted: only those limbs, not the crown. The median limb has four to eight times the twig its shoots count.
- **Birch: short shoots first** (`buds-that-stay-short-carry-a-tree-s-inner-leaves`). The crowded limbs are its thicker ones, no darker than the rest; older wood is where a birch bears its stubs. Stubs stand on the limb itself, so they take leaves off the short twig. How far that is enough has to be measured.
- **No growth fix.** Before R1 to R3 are built the numbers per metre need a source.

## Open Questions

- **A third leaf at a joint of a two-sided twig lies over the first.** On the witch hazel 20.4 % of the pairs in one spot point alike for that (30 Dec 2026). With twig enough such a joint could take one set of leaves only. Tried without more twig on the Japanese maple of 50 years, that left 53 % of its leaves at joints instead of 90 %.
- **More twigs or longer ones?** A real willow shoot is long; a birch bears most leaves on stubs. `buds-that-stay-short-carry-a-tree-s-inner-leaves` gives the birch such stubs. How much of the crowding is left after it is unknown, and it may be the better cure there.
- The cost in triangles and time was not estimated.
