---
id: a-petal-s-edge-can-be-crinkled
title: "A petal's edge can be crinkled"
---

## Goal

In some flowers the edge of a petal keeps growing after its middle has stopped. The surplus edge has no room in a flat sheet and buckles into ruffles, as in crape myrtle, some cherries, hibiscus and carnation. Today a petal is one smooth sheet with one bend and one cup.

Found by the tree check on 24 Dec 2026. Parameters cannot reach it; the tries are below.

## Acceptance Criteria

- **R1:** On the crape myrtle at 23 years, seeds 3, 103 and 203, petals show a ruffled edge close up beside the owner's page photograph 137, and at 0 every flower is as today.
- **R2:** `/bloom/petalRuffle` (share of the edge's length, 0 to 2) acts by degree on every tree. How much longer the edge of a petal grows than its middle. The surplus buckles the edge out of the petal's plane, in finer waves the narrower the edge is. At 0 every shipped preset's tree is as before.
- **R3:** The tree of the evidence is drawn again beside a photograph, and the fault is gone.

## Boundaries

- No species or template branch, in the grower or the renderer.

## Decision Context

- Cause, not shape: Unequal growth of edge and middle, which is how a real petal ruffles; the waves follow from the surplus and are not counted by a parameter.
- An organ that exists: The petal exists and is drawn as a bent strip with a cup. Its rows bend the whole sheet and cannot lengthen the edge alone.
- Different seeds: Yes: the waves start at another place on each petal.
- 24 Dec 2026, Crape myrtle (86), 23 years, seeds 3, 103 and 203: F:major:smooth flat petals in solid clumps; should be crinkled, frilly, loose panicles The try that comes nearest: `.flow/evidence/a-petal-s-edge-can-be-crinkled/try-six-myrtle-2.jpg`, tune session six-myrtle.

| Row | Tried | Moved | Why it does not reach the tree |
|---|---|---|---|
| `/bloom/petalCurl` | -2, -1, 1, 2 | the shape, no metric | bends the whole petal once along its length; negative values open the cluster, and each petal stays smooth |
| `/bloom/petalCup` | -2, -1, 1, 2 | the shape, no metric | lifts both margins evenly; the edge stays a clean line |
| `/bloom/petalNotch` | 0, 0.125, 0.375, 0.5 | the shape, no metric | one cleft at the tip |
| `/bloom/petalWidest` | 0.05, 0.275, 0.725, 0.95 | the shape, no metric | moves the widest place along a smooth outline |
| `/bloom/petalWidth` | 0.0001, 0.001, 0.1, 1 | the shape, no metric | wider petals close the ball further, narrow ones show the stalks |
| `/bloom/scatter` | 0, 0.25, 0.75, 1 | the shape, no metric | varies the size of a floret, not the form of a petal |

## Open Questions

None.
