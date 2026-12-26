---
id: line-of-sight-is-right-through-a-low-crown
title: Line of sight is right through a low crown
---

# Line of sight is right through a low crown

## Goal

A line at eye height through the crown of a small tree or a shrub is answered about as rightly as one through a tall tree. Today `telperion/sight` is weakest exactly there.

## What is known

Measured by the builder of `line-of-sight-works-for-trees-scaled-unevenly` (#390, `RESULT.md` in its evidence folder, `docs/sight.md`), against 192 true rays a line:

- A birch halved evenly agrees with the true rays on 82 % of lines, against 94 % at full size.
- A birch or oak squashed to half its height answers about one line in eight wrongly for a ball of 0.6 to 1 m. Most of that is there on the unscaled tree on the same lines.
- The likely cause, not proven: such lines pass through the crown near its base, where the leaf grid's cells are coarse against what the line meets.

## Acceptance Criteria

- **R1:** The cause is found from a run before anything is built: for the worst lines, what the grid says per cell against the leaf and wood really there.
- **R2:** On 600 lines at eye height each through an evenly halved birch, oak and spruce, a hawthorn and a rosemary, agreement and mean error are inside the ranges `docs/sight.md` states for full trees (93 to 99 %, 0.01 to 0.08), or the page states what is reached and why no more.
- **R3:** Lines that are right today stay right: the existing table does not get worse by more than one point or 0.005 in any cell.
- **R4:** A query costs at most 10 % more, on one tree and among 3,788 trees (`npm run bench:sight` on a quiet desk); the memory of a tree's sight data grows by at most a quarter; `dist/sight.js` stays under 24,000 bytes.
- **R5:** True rays are found through a search tree over the triangles, or read from a kept file, so the table takes minutes, not an hour.

## Boundaries

- Wind, felled trees and the calls themselves are unchanged.

## Decision Context

- Written by the host on 26 Dec 2026 from #390's open fault, so it is not lost. It follows the owner's word on line of sight: "let's make sure it's accurate and fast af".

## Open Questions

- Whether finer cells low in the crown or a better reading of the same cells is the cheaper cure. R1 decides.
