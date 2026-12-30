---
id: a-step-keeps-its-tree-s-top-and-outline-on-ten-seeds
title: A step keeps its tree's top and outline, on ten seeds
after: [release-0-8-0-is-rehearsed]
---

## Goal

A tree far away has the outline it has near by. The birch's got rougher in 0.8.0 and is as true again as in 0.7.0. The release check sees such a change, because it judges ten trees of a kind and not the chance pixels of one.

## What is known

Measured 30 Dec 2026 with `tests/browser/three-steps.page.mjs`, in pixels at the distance where a group is six pixels wide. Today's bars are 2 pixels, or 1.5 % of the height at the top and 2.5 % for the outline. Light and cover are judged on ten trees, top and outline on the shipped one alone.

**Trees of 40 years on an RTX 3080, WebGLRenderer where no other is named, seeds 0 to 9. Seed 0 is the shipped tree.**

| Tree and step | What | 0.7.0 | 0.8.0 | Mean |
|---|---|---|---|---|
| Birch, 1.13 m | outline | 1.5 1.5 1.5 1.7 1.6 1.7 1.6 1.4 1.6 1.4 | **2.2** 1.9 1.8 1.8 1.8 2.0 2.0 1.8 2.0 1.6 | 1.55, now 1.89 |
| Oak, 0.80 m | top | 2 1 2 1 1 1 1 2 1 1 | **3** 1 1 0 1 1 0 1 1 1 | 1.3, now 1.0 |
| Cherry, 0.28 m | top | 1 1 2 1 2 1 1 1 2 1 | **3** 1 2 1 1 1 1 1 2 1 | 1.3, now 1.4 |
| Cherry, 0.28 m, WebGPURenderer | top | 1 0 2 1 2 1 1 2 1 1 | **4** 1 1 1 1 1 1 1 1 1 | 1.2, now 1.3 |

- **The birch's step is a fault of 0.8.0:** its outline is rougher on every one of the ten seeds. In the step the haze of single leaves around the crown is thinner than on the tree. On #541 alone (`5715d7ad7`) the ten read 2.0 1.8 1.9 1.7 1.8 1.8 2.0 1.8 2.0 1.8, 1.86 on average, so nearly all of it came with that change's trees.
- The oak and the cherry have not changed as species. The shipped tree is the one outlier of ten.
- On 0.7.0 the birch of seed 8 missed at the top by 3, and the check could not see it.

**A bare Oregon oak of 12 years, seeds 0 to 19, drawn in software.** The bar was 3 pixels, 4 in the 0.57 m step.

| Engine | Seeds whose top misses | By, at worst | Outline at 0.2 m, mean | Seeds whose outline misses |
|---|---|---|---|---|
| 0.7.0 | 6 of 20 | 4, 4, 4, 4, 6, 8 | 1.62 | 3 |
| #541 (`5715d7ad7`) | 10 of 20 | 4, 4, 4, 5, 5, 5, 6, 6, 7, 10 | 2.24 | 7 |
| 0.8.0 | the same 10 | the same | 2.24 | 7 |

- 18 of the 20 read the same in every step on #541 and on 0.8.0. The strong, long shoots of #541 are the cause: more oaks end in one lone twig, thinner than a pixel.
- Four of the trees that miss, seeds 3, 4, 18 and 19, were held against the height of their highest vertex. Neither picture ever reaches past it, and either ends up to 11 pixels under it. At 0.2 m the step was the nearer of the two on three of the four; on seed 4 the tree was, and the step ends 10 pixels under the tip.

## Acceptance Criteria

- **R1:** Why the steps of #541's birch are rougher is shown by a run, and the step is mended: the mean over the ten seeds at 1.13 m is 1.55 or less.
- **R2:** The release check judges the top and the outline of every tree it reads on ten seeds together. What sound trees read is measured first, and the bars are set from that.
- **R3:** A bare tree's top is compared with where its highest wood falls in the picture, not with the top row of another picture.
- **R4:** A step whose topmost twigs are left out on purpose makes the check red, and so does one with the birch's outline of 0.8.0.
- **R5:** The owner's allowances of 30 Dec 2026 for single trees at the top and the outline are gone, and none takes their place.

## Boundaries

- The trees themselves grow as they do. #541's shoots stay.
- The whole of `webgl` and `webgpu` takes no longer than today: ten trees of each kind are grown and drawn already, the last nine for cover and light in the steps down to 0.4 m.

## Decision Context

- 30 Dec 2026, owner, on the bare oak: "Yes, 5 pixels for this tree only; improve the check after 0.8.0 (recommended)".
- 30 Dec 2026, owner, on 3 pixels at the top of the oak's 0.80 m step and of the cherry's 0.28 m step, and 2.3 for the outline of the birch's 1.13 m step, all at 40 years: "Yes, these three entries only (recommended)".
- 30 Dec 2026, owner, on 4 pixels at the top of the shipped cherry's 0.28 m step at 40 years with WebGPURenderer: "Yes, 4 pixels for this one cherry step in WebGPU (recommended)".
- The four allowances and this fifth hold for the shipped seed alone, as `shipped seed` in the list of `tests/browser/three-steps.mjs`.
- 30 Dec 2026, host: the birch's rise is a fault to cure, not only a matter of the check.

## Open Questions

- What R2 costs in the steps finer than 0.4 m, which only the first tree has read today.
- Whether the bare oak's outline, which rose as well, is mended by the birch's cure.
