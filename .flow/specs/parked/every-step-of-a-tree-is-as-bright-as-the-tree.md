---
id: every-step-of-a-tree-is-as-bright-as-the-tree
title: Every step of a tree is as bright as the tree
---

## Goal

In three.js, every step that stands for a tree is within 10 % of the tree's own brightness, with the sun and against it, for every species and at every size of step, without named exceptions.

## What is known, and how

Measured on 25 Dec 2026 for 0.6.0 by the builder of `a-distant-spruce-in-three-js-is-as-bright-as-the-tree-itself`, on a graphics card, as a share of the full tree's light. 0.6.0 names these as limits in `packages/three/README.md`.

- Scots pine, 40 years, with the sun: 87 to 89 % at groups of 0.28 and 0.20 m. Before that work it was 94 to 97 %, so the work made it darker. The builder's guess, unproven when this was written, is the shade a group throws on itself (`tree_within`).
- Norway spruce, 25 and 40 years, with the sun, in the finest steps: 110 to 111 % at 0.14 m, 114 to 117 % at 0.10 m, 121 to 123 % at 0.07 m, seen from 18 to 35 m.
- Norway spruce, 9 years, against the sun: 87 to 89 % at 0.28 m.
- Oregon white oak, 40 years, with the sun: 111 % at 1.13 m.
- Under `WebGPURenderer`: spruce of 25 years, against the sun, 88.8 % at 0.80 m and 89.8 % at 0.57 m.

Their `RESULT.md` holds the full tables.

## Acceptance Criteria

- **R1:** The cause of each of the five is named from a run, not guessed.
- **R2:** `tests/browser/three-steps.mjs` holds every species, age and step to 10 % with no named exception for light, the finest steps of `finest: 0.07` included, in both renderers.
- **R3:** Cover, height and outline stay within today's bars, and the time to make the steps does not rise by more than a tenth.
- **R4:** Large pictures before and after: pine and spruce, with and against the sun, and a walk from 40 m to 10 m.
- **R5:** The README loses the limits that are cured.

## Boundaries

- No species branch and no parameter that only sets a brightness.
- three.js steps only.

## Decision Context

- 25 Dec 2026, host: parked. Trees near the camera and unique trees move to our own renderer for 1.0; start this only if a game on `ThreeForest` shows the fault or 1.0 still ships these steps as the way for WebGL.

## Open Questions

None.
