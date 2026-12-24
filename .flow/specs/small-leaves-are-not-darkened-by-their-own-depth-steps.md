---
id: small-leaves-are-not-darkened-by-their-own-depth-steps
title: Small leaves are not darkened by their own depth steps
---

## Goal

A crown is as bright from far away as the same crown at full detail, also where its leaves are only a few pixels wide. Today the darkening between near surfaces (`crates/telperion-render/src/shaders/ssao.wgsl`) makes some far steps 6 to 12 % too dark.

## Background, measured on 24 Dec 2026

- Found by the worker of #356, from runs. On a beech whose leaves carry 24 leaflets, the far steps are 6 to 12 % too dark over three suns; `element_steps` allows 6 %. With the darkening switched off, three of the four steps agree within 0.5 % and the farthest is 5.5 % off.
- Each ruled out by a run: the underside's colour, the leaf's curl, its form, the crown's shade, the bent normals.
- Shipped trees have it too: the European beech's farthest step was 12.5 % too dark in #356's own table, before master was merged.
- Read in the code, not proven by a run: `eval_gtao` guesses the surface's direction from the depth of the neighbouring texels of a half-size depth picture. Where a leaf is narrower than a few of these texels, the neighbours belong to other leaves, so the guessed direction is arbitrary, and a few broad blades look like surfaces close behind one another.
- #356 does not cause it. Leaves that turned every way hid it; leaves that sit alike show it.

## Acceptance Criteria

- **R1** A run proves the cause named above, or names another, before anything is changed.
- **R2** `element_steps` is green on all its plants with #356 merged on top, limits unchanged.
- **R3** The European beech's farthest step, and one far step each of a shipped needle tree and a shipped compound-leaved tree, are within 6 % of full detail over the test's three suns.
- **R4** Near views keep their darkening. Bark, forks, the root foot and the inside of a crown at 3 to 10 m are drawn before and after, and nobody sees a difference outside foliage that is only a few pixels wide.
- **R5** The change is continuous with the size a leaf has on the screen: no visible step while walking towards a tree, shown by a series of distances.
- **R6** Time per picture in the Studio and in the forest is measured before and after, and does not rise by more than 0.1 ms on the owner's card.
- **R7** Studio and forest use the same rule from one place.

## Boundaries

- No species branch, no fitted number per species, no change to a test's limit.
- The crown's own shade model and the bent normals stay as they are.
- Unreal and three.js do not use this shader and are not touched.

## Decision Context

- 24 Dec 2026, host: a pull request of its own before #356, not a repair inside it, because it touches the light of every tree and of the bark.
- First try, proposed by the #356 worker: the leaf shader takes less of this darkening the smaller a leaf is on the screen, by the measure it already has (`subpixel`, from `leaf_filter`). It needs no new number. It leaves the wood seen between small leaves as it is, so R4 and R3 decide whether it is enough.
- If that does not meet R2 and R3 in one try, the worker stops and sends the numbers.
- 24 Dec 2026, worker: the first try meets every criterion, and it is what was built.
- **The cause named under Background is refuted by a run (R1).** With the guessed direction replaced by one that always faces the eye, the errors barely move (12 to 10 % on the farthest step). It is the search itself: it takes the leaves a few texels away for walls, and a far step's few broad blades for more of them than the many small ones they stand for. With a search that finds nothing, they are gone.
- `element_steps` now also draws the European beech as it ships. Its farthest step was 6.3 % too dark on the branch below, and no limit changed.

## Open Questions

- Whether the wood between small leaves is darkened wrongly by the same search. Not measured; the wood is left as it was.
