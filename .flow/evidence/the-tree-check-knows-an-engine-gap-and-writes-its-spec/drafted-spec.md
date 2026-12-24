---
id: a-flower-stalk-forks-into-smaller-stalks
title: "A flower stalk forks into smaller stalks"
---

## Goal

A flower cluster's axis bears flowers only. In many trees its side stalks are axes themselves: they fork once or more before they bear a flower, as in rowan, elder and mango.

Found by the tree check on 23 Dec 2026. Parameters cannot reach it; the tries are below.

## Acceptance Criteria

- **R1:** On a tree with 60 flowers a cluster, a test counts the points at which its stalks fork. It is 0 today at every value, and rises by degree with the new parameter.
- **R2:** `/bloom/stalkBranching` (share, 0 to 1) acts by degree on every tree. How readily a side stalk of a flower cluster forks into smaller stalks before it flowers. At 0 every shipped preset's tree is as before.
- **R3:** The tree of the evidence is drawn again beside a photograph, and the fault is gone.

## Boundaries

- No species or template branch, in the grower or the renderer.

## Decision Context

- Cause, not shape: it is the propensity of a cluster's side bud to grow on as an axis before it flowers, not the outline of the cluster
- An organ that exists: the cluster has one axis and unbranched stalks today; no row lets a stalk bear stalks, so nothing that exists only waits to be let loose
- Different seeds: each side bud draws for itself, so clusters differ within a tree and between seeds
- 23 Dec 2026, Rowan (121), flower cluster set on the cherry preset, 15 years, seed 1: F:major:each cluster is a brush of bare stalks from one point; a rowan's is a head of small groups on forking stalks. Named by the session that built the check, not by a judge. Evidence: `.flow/evidence/the-tree-check-knows-an-engine-gap-and-writes-its-spec/`, tune session check-corymb.

| Row | Tried | Moved | Why it does not reach the tree |
|---|---|---|---|
| `/bloom/florets` | 1, 16.75, 48.25, 64 | the shape, no metric | 64 is the most; a rowan's cluster holds about 250 (Wikipedia, Sorbus aucuparia), and all of them stand on stalks from one axis |
| `/bloom/rachis` | 0, 0.25, 0.75, 1 | the shape, no metric | at 0 every stalk leaves one point like a shaving brush; at 1 m the flowers are strung along a line; no value gives side stalks of their own |
| `/bloom/pedicel` | 0, 0.125, 0.375, 0.5 | the shape, no metric | moves the flowers nearer or further, all from the same axis |
| `/bloom/pedicelVariation` | 0, 0.225, 0.675, 0.9 | the shape, no metric | shortens stalks at random, so the cluster gets ragged, not grouped |
| `/bloom/spread` | 0, 45, 135, 180 | the shape, no metric | one angle for all stalks: a brush, a disc or a ball |
| `/bloom/spreadVariation` | 0, 0.25, 0.75, 1 | the shape, no metric | fills the cone inside `spread`, still from one point |
| `/bloom/droop` | -1, -0.5, 0.5, 1 | the shape, no metric | turns the whole cluster, not its parts |

The try that comes nearest: `.flow/evidence/the-tree-check-knows-an-engine-gap-and-writes-its-spec/gap.jpg`.

## Open Questions

None.
