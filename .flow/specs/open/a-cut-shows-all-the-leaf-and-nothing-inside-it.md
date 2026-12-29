---
id: a-cut-shows-all-the-leaf-and-nothing-inside-it
title: "A cut shows all the leaf and nothing inside it"
after: [the-yoshino-cherry-is-broad-again]
---

## Goal

After a cut a tree draws all the leaf it still bears, no leaf or flower has its foot inside the cut, and what stands keeps its width and its place.

## What is known

Four checks of the core are red on the shipped cherry since `the-yoshino-cherry-is-broad-again`. The engine did not change there. Asked over more seeds on 29 Dec 2026, each fault was there with the cherry before it too; the seeds of the checks did not meet it.

| check | bar | reading | cherry before | cherry now |
|---|---|---|---|---|
| `a_cut_tree_is_drawn_with_the_leaf_it_grew` | 1 | 0 of 8 keep it, worst 2.17 | 37 of 48 over the bar | 44 of 48 |
| `a_cut_leaves_nothing_drawn_inside_it` | 1 mm | 3.9 mm, seed 42, plane at 0.6 | 6 of 48 trees, up to 10.8 mm | 15 of 48, up to 8.0 mm |
| `a_narrowing_side_shoot_cut_past_its_middle_keeps_its_width` | 5 % | 2.6 to 2.8 mm across | 7 of 165 shoots | 8 of 140 |
| `no_wood_stirs_in_the_year_of_a_cut_whatever_leaf_hangs` | 0.001 mm | 0.002 mm, seed 3 | 3 of 48 trees | 3 of 48 |

- What somebody sees: in the year of the cut 9 % of the leaf is missing on average and 24 % in the worst tree (before: 7 and 20 %). Ten years on none is missing.
- Inside the cut stand the feet of leaves and flowers, never wood.
- A few widths differ a lot, 2.7 against 8.4 mm. The check may have met the face of a neighbouring limb there; not looked into.
- The willow misses the bar of leaf in 4 of 16 trees. The width check, asked of maple, spruce, pine and beech, misses in many of their shoots.

- A stub of short pieces bends as one piece does, but for 2 of 119, off by 0.002 degrees at most (before: 0 of 358). Its check passes.
- Not readable on Telperion and Laurelin: the leaf check stopped at two cuts that ended differently, and the feet stood 0.2 to 0.8 m inside. Left unexplained.

## Acceptance Criteria

- **R1:** The cause of each of the four is named from a run.
- **R2:** The four checks pass on the shipped cherry at the bars they have.

## Boundaries

- The cherry's crown does not change for this, no bar moves, and no check moves to another tree.

## Decision Context

- 29 Dec 2026, host: the checks keep the shipped cherry and stay red until the fault is cured. The session that works on cuts takes them.

## Open Questions

- None.
