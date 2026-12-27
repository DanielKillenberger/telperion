---
id: a-leaf-s-area-comes-from-its-outline-not-from-its-mesh
title: "A leaf's area comes from its outline, not from its mesh"
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

## Goal
How finely a leaf is drawn never changes how many leaves a tree carries.

## What was measured (27 Dec 2026)
A tree divides the leaf area it grew by the area of one leaf, and that area is read off the leaf's mesh. A mesh with fewer sections cuts the outline smaller, so the same tree carries more leaves. On the Norway spruce `/element/axialSegments` going from 5 to 6 changes the needle count by 4.1 % (157,997 to about 151,470). Every other row moved it by at most 0.03 %. In a blend the row jumps by a whole number, so the tree jumps with it one millionth of the way towards any other species. Beech, cherry and others have entries in `apps/studio/tree-space-walk.test.ts` for the same reason.

## Acceptance Criteria
- R1: One leaf's area is computed from its outline and its rows, to a stated accuracy, and does not depend on how many sections or sides its mesh has. A test varies the mesh rows over their range and finds the same leaf count.
- R2: The mesh keeps the outline's area: a coarse leaf covers as much as a fine one, or the difference is measured and stated.
- R3: The entries in the walk test that exist for this reason are removed, and the test passes at its general limit.
- R4: For every shipped tree the change in leaf count, height and width is tabled. Trees that change visibly are shown to the owner before the merge.
- R5: The time to grow a tree is not longer.

## Boundaries
- No new parameter, no species named in the rule.
- Whether the mesh rows belong among a tree's properties at all is decided in `the-engine-s-settings-leave-the-tree-s-properties`.

## Decision Context
- Found by the builder of the fuller spruce; the host split it off on 27 Dec 2026 because it touches every tree.

## Open Questions
- None.
