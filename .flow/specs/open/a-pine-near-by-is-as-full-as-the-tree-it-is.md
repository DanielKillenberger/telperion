---
id: a-pine-near-by-is-as-full-as-the-tree-it-is
title: A pine near by is as full as the tree it is
---

## Goal

In our own forest renderer, a Scots pine of 40 years seen from 25 m is as dense in the detail a forest begins with as the full tree. Since #487 it covers 3.9 % more sky on average, and a single tree up to 6.2 % more.

The owner let this land as a known limit on 28 Dec 2026: "Yes, merge with the two limits written down". The test `a_far_scots_pine_is_as_full_as_the_tree_it_is` allows 1.04 on average and 1.065 for one tree there; it was 1.035 and 1.05.

## What is known

All measured on 28 Dec 2026, pine of 40 years, sun behind, as shares of the full tree. "Core" is worked out without a card.

Sixteen seeds, detail as a forest begins:

| | 25 m | 50 m | 100 m | 200 m |
|---|---|---|---|---|
| #487 | 1.0385 | 0.999 | 1.012 | 1.023 |
| Master before it (e51fcfdfd) | 1.031 | 0.997 | not measured | not measured |

Six of the sixteen are over 1.05 at 25 m (seeds 1, 5, 8, 10, 13, 15), none before.

**It is not the size of the groups.** On the card, seeds 1, 5 and 13, the finest groups there are cover 1.040, 1.048 and 1.057, and a detail factor of 4 covers 1.008, 1.009 and 1.013.

**Two causes, which together give the card's figure:**

1. A group's width is worked out with the leaf's coarsest mesh (`crown_levels` in `steps/levels.rs`), 6 triangles. Near by the group is drawn with finer meshes, and stretched over a group these cover more. Core, groups of 0.21 to 0.24 m:

   | Mesh | seed 1 | seed 5 | seed 13 |
   |---|---|---|---|
   | 6 triangles | 1.003 | 1.004 | 1.015 |
   | 64 | 1.008 | 1.012 | 1.019 |
   | 256 | 1.016 | 1.021 | 1.028 |
   | 3,416 | 1.025 | 1.033 | 1.037 |

2. A twig is drawn at least about a pixel wide, in the full tree too. Its needles then hide behind it, while a group stands beside it. With twigs a pixel wide the last row becomes 1.038, 1.048 and 1.048; the card reads 1.040, 1.048 and 1.057.

A birch does not have the first cause: all its meshes cover the same to 0.01.

**Why #487 shows more of it:** its pines hold more needles for their wood. The wood by itself hides 64 to 67 % of what the tree does, and 70 to 75 % before.

**A cure was tried and works in part.** The width of each size of group is worked out with the mesh it wears where it is widest, just before it splits. One rule for every tree, about 60 lines, not in #487:

- The pine's average goes from 1.0385 to 1.0338 at 25 m, from 0.999 to 0.993 at 50 m, and stays at 100 and 200 m.
- Seed 5 stays at 1.051: its groups are just wide enough to be asked with the 64 triangles, while at 25 m they are drawn with 256.
- Every other far-cover test stayed green (24 of 25, the pine's own failed by that one tree).
- Making the groups took 73 ms instead of 49 for a pine; five other species showed no clear change (one machine, not quiet).

It is to be kept on the branch of this spec's name.

## Acceptance Criteria

- **R1:** `a_far_scots_pine_is_as_full_as_the_tree_it_is` passes with 1.035 on average and 1.05 for one tree at 25 m, and the limit is out of the test.
- **R2:** One rule for every tree. No pine case, no species branch.
- **R3:** Every other far-cover test keeps its bar.
- **R4:** The time to make a crown's groups is measured on a quiet machine for the six species of `far_cover.rs`, before and after.
- **R5:** Large pictures of a pine at 25 and 50 m, before and after.

## Boundaries

- How a pine grows stays as it is.
- Its brightness belongs to `a-distant-tree-in-the-forest-has-the-light-of-the-tree`.
- The leaf's change from one mesh to the next belongs to `a-distant-crown-keeps-its-cover-while-its-leaves-change-shape`.
- `every-leaf-a-conifer-grows-is-drawn` moves the same groups: measure again after it.

## Decision Context

- 28 Dec 2026, owner: may land as a known limit, written down.
- 28 Dec 2026, host: the search for the cure stops for #487; this spec takes it over. The text is #487's builder's.

## Open Questions

- Guess: the finest groups should be asked with the mesh they wear where the tree becomes a near one, since they do not split before. Written but never measured.
- Can the second cause be mended without changing how thin twigs are drawn?
- Why does a detail factor of 2 cover more (1.053) than 1 (1.029) and 4 (1.008)? Guess: a mesh halfway to the next covers more than either.
