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
- R1's run turned the likely cause down. Cells half as wide left the halved birch where it was (81 % for a ball of 0.6 m); the same cells read along 64 rays over the whole ball gave 93 %. So the crown is read better and the grid stays as fine as it was.
- A target is read as a wide one from six cells across, where its cone leaves the crown, not where the ball stands. Judged at the ball, every distant line paid for the wide reading.
- Five rays in cells twice as large, each in every third layer. Six rays were no more accurate (mean error 0.053 against 0.054 over 117 figures) and put an oak query over R4's limit.
- The growth steps of a limb that lie on one straight taper are one segment. This pays for the rays: the limbs were most of a query's time.
- R2 is reached on the page's second way for the halved birch, with 90 to 93 % for a ball: `docs/sight.md` says so and why.
- A target of 0 m is one line and is read as before; only the joined limbs move it, by at most 0.4 points.

Result: `.flow/evidence/line-of-sight-is-right-through-a-low-crown/RESULT.md`.

## Friction

Three entries, 27 Dec 2026:

- **`dist/sight.js` has 128 bytes left under its 24,000, after about 40 minutes of rewriting it shorter.** Left as it is: nothing planned needs the room. The next feature of `telperion/sight` asks the owner for a new ceiling before it is built, since crossing one is an owner decision (`docs/principles.md`).
- **The build timed first in a run comes out 3 to 5 % faster.** No change: `RESULT.md` times each build alone in a process of its own, the builds in turn, which does not have the fault. `bench:sight` times each build once, so it cannot settle a difference under 5 %.
- **The package job also fails a file that grew past the growth share unless the pull request's Decisions name it, and no local command says so.** The entry said 10 %; the share is 5 % (`scripts/artifact-budgets.json`). `docs/pr-format.md` now says it where the Decisions are written.
