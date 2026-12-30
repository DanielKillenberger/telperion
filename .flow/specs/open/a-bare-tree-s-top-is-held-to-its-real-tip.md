---
id: a-bare-tree-s-top-is-held-to-its-real-tip
title: A bare tree's top is held to its real tip, over ten trees
after: [release-0-8-0-is-rehearsed]
---

## Goal

The release check of a bare tree is red when a step loses the tree's top, and only then. Today it compares two pictures of one oak, and one faint pixel decides.

## What is known

A bare Oregon oak of 12 years, seeds 0 to 19, drawn in software and judged by the bars of `three-steps.mjs` as they were (3 pixels, 4 in the 0.57 m step, or 1.5 % of the height), 30 Dec 2026:

| Engine | Seeds whose top misses | By, at worst, in pixels | Outline off at 0.2 m, mean |
|---|---|---|---|
| 0.7.0 | 6 of 20 | 4, 4, 4, 4, 6, 8 | 1.62 |
| #541 (`5715d7ad7`) | 10 of 20 | 4, 4, 4, 5, 5, 5, 6, 6, 7, 10 | 2.24 |
| 0.8.0 | the same 10 | the same | 2.24 |

- 18 of the 20 trees read the same in every step on #541 and on 0.8.0. The strong, long shoots of #541 are the cause: more oaks end in one lone twig thinner than a pixel.
- Four of the trees that miss, seeds 3, 4, 18 and 19, were held against the height of their highest vertex. Neither picture ever reaches past it, and either ends up to 11 pixels under it. The misses go both ways: at 0.2 m the step was the nearer of the two on three of the four, and the tree on seed 4, whose step ends 10 pixels under the tip.
- On the shipped seed the step shows one faint pixel that the tree does not, from one side of eight. On the worst, seed 19, the step draws a dotted twig that the tree's picture breaks off halfway.

## Acceptance Criteria

- **R1:** The top of a bare tree's step is compared with where the tree's highest wood falls in the picture, not with the top row of another picture.
- **R2:** Ten seeds are read, and the bar is on all of them together. What ten sound trees read is measured first, and the bar is set from that.
- **R3:** A step whose topmost twigs are left out on purpose makes the check red.
- **R4:** The allowance of 5 pixels for `oregon-white-oak at 12, bare` is gone, and no other takes its place.

## Boundaries

- No change to how a tree grows or how a step is built. If R2 shows that steps do lose tops, that is a finding for a spec of its own.
- The check stays a part of `release:check` and takes minutes, not a quarter of an hour.

## Decision Context

- 30 Dec 2026, owner, on the allowance and on this spec: "Yes, 5 pixels for this tree only; improve the check after 0.8.0 (recommended)".

## Open Questions

- Whether the outline, which strays further since #541 too, needs the same. It holds its bar on the shipped seed, but is past it on 7 of the 20 seeds, and was on 3 with 0.7.0.
