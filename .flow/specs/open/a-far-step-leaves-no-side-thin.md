---
id: a-far-step-leaves-no-side-thin
title: A far step leaves no side thin
after: [a-tree-far-away-costs-a-few-hundred-triangles, a-lobed-leaf-s-steps-cover-what-the-tree-covers]
---

## Goal

A young tree seen whole, a dozen leaves in all, is as dense from its thinnest side as so few leaves allow.

## What is known

CI drew two birches of 8 years at 1.60 m whose thinnest sides covered 81.4 and 75.5 % (27 Dec 2026). They were unlucky seeds, but three things in the code made such trees likelier:

- The leaves are turned to share out nine sides. Four of those were level, but opposite sides show the same, so they were two.
- Each leaf chose its face once, after those before it alone. Of a dozen the last cannot make up for the first.
- The view from above was solved with a quarter of the samples it is judged by.

## Measured, 27 Dec 2026

Base is `c8cefa956`. No bar was moved.

Pictures in three.js, software drawing, birch of 8 years, seeds 0 to 23, base to fix:

| Step | Trees | Mean cover | Thinnest side, mean | Thinnest side, worst | From above, mean |
|---|---|---|---|---|---|
| 1.60 m | 9 | 1.021 to 1.023 | 0.877 to 0.920 | 0.755 to 0.863 | 0.864 to 0.870 |
| 1.13 m | 24 | 1.015 to 1.012 | 0.925 to 0.941 | 0.809 to 0.841 | 0.970 to 0.976 |
| 0.80 m | 24 | 1.010 to 1.013 | 0.941 to 0.957 | 0.899 to 0.910 | 1.012 to 1.019 |
| 0.57 m | 24 | 1.011 to 1.011 | 0.967 to 0.971 | 0.928 to 0.937 | 1.015 to 1.018 |

Norway spruce of 60 years in the core, 48 trees, the furthest reading as a share of its bar: mean 0.998 to 0.995, over the bar 18 to 19, worst 2.21 to 1.77.

## Acceptance Criteria

- **R1:** Over the 24 birches the thinnest side covers more at every far step, and the mean cover and the view from above stay within their bars. Met.
- **R2:** `a_far_step_leaves_no_side_thin` holds the thinnest side of 96 birches at 1.13 m to 0.94 on average; the base has 0.928. Met.
- **R3:** The core's step tests are green with no bar loosened. Open: the test of trees a few pixels tall let 3 of 6 spruces of 60 years miss then (since 28 Dec 2026 it is `a_spruce_a_few_pixels_tall_is_a_few_hundred_triangles`, 5 of 12 of 30 years). The base has 3, this has 4 (seed 1 at 1.11 of its bar). Over 48 trees the two are alike.

## Boundaries

- One rule for every species; the finer steps and the full tree stay as they are.
- Not measured: what the closer look from above adds to the time a tree's steps take.
