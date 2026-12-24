---
id: a-three-js-game-dresses-our-trees-in-its-own-leaves
title: A three.js game dresses our trees in its own leaves
---

## Goal

**Dropped by the owner on 24 Dec 2026. Do not build this.** The idea was that a game keeps our tree and brings its own leaf or needle spray and material.

Owner, 24 Dec 2026: "i don't think we need games to bring their own foliage. We should provide enough freedom in our engine that they can do whatever they want to achieve with parameters. That seems to be the telperion way".

## Acceptance Criteria

None. When a game needs a look of foliage we cannot make, the missing parameter or organ gets its own spec, by degree and for every species.

## Boundaries

- No option on any package entry takes a foreign leaf, spray, mesh or material for our foliage. This covers the three.js entries and the line-of-sight function (`a-game-can-ask-how-much-of-a-target-a-tree-hides`), which reads only our own trees.
- A game may still do what it likes with the meshes it receives; we neither build for it nor promise that it keeps detail steps, seasons, wind or line of sight.

## Decision Context

- 23 Dec 2026: parked. 24 Dec 2026: dropped.
- The first game that made its own sprays did so because detail steps were missing at a distance. Those come with `a-three-js-forest-of-whole-trees-runs-at-game-speed`.
- The full earlier text, with the measured sizes of that game's sprays, is in this file's git history (commit 08cd9f7c7 and before).

## Open Questions

None.
