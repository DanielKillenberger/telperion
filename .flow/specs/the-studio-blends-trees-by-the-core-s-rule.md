---
id: the-studio-blends-trees-by-the-core-s-rule
title: "The Studio blends trees by the core's rule"
---

## Goal

A walk between species in the Studio changes the tree by degree from the first step, as the core's own blend does.

Owner, 26 Dec 2026: "let's make sure that we're the first to make a continuous tree space and really build on this".

Measured on 26 Dec 2026 at 986d916be: one millionth of the way from birch to oak, the Studio's birch falls from 15.6 m to 8.5 m. The core's birch stays where it is. The row `apicalRelaxHeightM` uses 0 to mean "the tree's own height"; the Studio (`interpolate` in `apps/studio/tree-space.ts`) blends that 0 as a height of nothing. It happens at 18 of the 72 ends of the 36 species pairs: at birch, willow, spruce, pine and palm. The core treats the row in `crates/telperion-core/src/blend.rs`.

## Acceptance Criteria

- **R1** The Studio has no blending rule of its own: map, triangle and hand-picked mixes all go through the core's blend, for two and for three species. Every row the core treats specially is thereby treated the same.
- **R2** A test walks one millionth of the way out of every shipped species towards every other: height and leaf count stay within 1 % of the species itself, except where the core's own blend also moves, which the result lists. The test is red on master at the 18 named ends.
- **R3** A species standing on its own dot is byte for byte the species. A link to a tree saved earlier still opens that tree: a saved tree carries its own parameters, and if some links carry weights instead, the result says what happens to them.
- **R4** Dragging on the map stays as fluid as today: time per step measured before and after.
- **R5** Birch to oak and birch to spruce are walked live in the Studio, at desktop and phone size, with pictures at the first step, a quarter and half.

## Boundaries

- The core's rule is not changed. Where it jumps itself (the switch between palm and branching trees flips halfway) that stays as it is.
- No new screen.

## Decision Context

- Deleting the second rule is preferred to teaching it the same exception: two rules drift apart, which is how this fault came about.
- The core's blend was not reachable from the browser. It is now exported from `telperion-render.wasm`, which the Studio loads anyway, not from the npm package's file: 22 KB more there, none in the package.
- Families cross as numbers in the catalogue's order, so a species comes back bit for bit.
- `/blend` links carry weights. They open at the same species and weights on the new rule's tree; keeping the old rule for old links would have kept the fault.

Result: `.flow/evidence/the-studio-blends-trees-by-the-core-s-rule/RESULT.md`
