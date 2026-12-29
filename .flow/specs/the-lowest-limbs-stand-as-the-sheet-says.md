---
id: the-lowest-limbs-stand-as-the-sheet-says
title: The tree maker's fit holds on trees it did not try, and its lowest limbs open
---

## Goal

Trees fitted by the tree maker carry lowest limbs nearer the angle their sheet gives, and measure the same on seeds the fit never saw.

## What is known

Four of the five refits of 0.7.0 hold their lowest limbs too steep. 129 of the 134 sheets with both angles say the lowest limbs lie flatter than the middle ones, and every start of the maker has the reverse (29 Dec 2026).

Two causes, both in the fit:

- **It keeps the luckiest try.** Of hundreds of tries at seeds 1 and 2 the best is mostly the luckiest: teak solved at 42 degrees stood at 27 on seeds 11 to 18.
- **It pays for a narrow crown with steep shoots.** `lateralAngleTarget`, how far above level young side shoots aim, stands at 1.1 to 1.5 (65 to 86 degrees) in teak, ghost gum, hawthorn and acacia. The presets fitted by hand hold about 0.4. A fit that starts there does not come back by itself. Opened to 0.4 the crown of these starts grows wider; `apicalControl`, how far the leader leads, takes most of that back at 0.3, where the same four hold 0.05 to 0.08 (six seeds each).

Tried and dropped: a lighter outline, slopes shared between starts, a lower price for leaving the start, limbs at weight 2, and trying the opened start beside the other for a part of the time.

## Acceptance Criteria

- **R1** The two best tries of a round are grown at four more seeds, and what is kept is judged over all six. The seeds are none of those the record is checked at. `a_tree_that_is_right_only_at_the_seeds_it_was_tried_at_is_not_kept` is red without it.
- **R2** Which tries are proven allows for how the other seeds were seen to differ, so the fit still reaches what is asked (`the_solver_reaches_a_height_and_a_leaf_by_the_rows_given`).
- **R3** A start whose lowest limbs stand steeper than asked has its side shoots opened before the first fit, and no other start is touched.
- **R4** A limb's angle read off a photograph counts as much as the outline read off it.

## Result

Ghost gum, teak, hawthorn and London plane, each fitted 16 seconds from its start, measured on eight seeds the fit never saw. Cost is the sum over all aims at the old weights, lower is better.

| Species | Asked | Lowest limbs before | after | Cost before | after |
|---|---|---|---|---|---|
| Ghost gum | 40 to 70 | 14 | 30 | 44 | 2.8 |
| Teak | 45 to 75 | 26 | 32 | 4.2 | 10 |
| Hawthorn | 45 to 80 | 32 | 45 | 26 | 14 |
| London plane | 35 to 65 | 35 | 38 | 17 | 14 |

Means of two draws; single draws differ by 5 degrees and by a factor of two in cost.

## Boundaries

- No start and no finished tree is fitted again here. The series and the refits run with it.
- Hawthorn and plane reach the range, ghost gum and teak come nearer and do not arrive: their lowest limbs are second leaders nearly as long as the tree is high. What is left is the grower's, not the fit's.
- A refit still takes the aims of the tree's last record, which may lack angles the sheet has.

## Decision Context

- The host asked for the one cause, a red test and a small reviewed pull request before the series, so that the fault is not repeated 180 times (29 Dec 2026).
