---
id: the-engine-s-settings-leave-the-tree-s-properties
title: "The engine's settings leave the tree's properties"
---

## Goal

The tree's part of the public parameters holds only properties of trees. The 26 rows that belong to the engine (mesh sides, instance limits, the light model with `interiorDarkening`, `canopyNormal` and `lightWrap`, the date shown, the seed and age) move to a drawing section of their own.

Owner, 27 Dec 2026: "Yes, move them". The same owner approved renaming and removing public parameters once, before 1.0.

## Acceptance Criteria

- **R1:** The 26 rows are listed by name in this spec before code changes, each checked against the code that reads it. The count comes from the parameter audit of 26 Dec 2026 and was not checked again when this was written.
- **R2:** Each of them sits in the drawing section of the parameter table, the Studio, `docs/parameters.md` and the generated types. None is left among the tree's properties.
- **R3:** Every saved tree that opens today still opens, and draws the same tree. The move is one step in the conversion table for saved trees.
- **R4:** An old name passed by a caller fails with an error that says the new one.
- **R5:** No picture changes.

## Boundaries

- It ships together with the one-time renaming, so that users of the package change their code once.
- No row changes its meaning or its default here.
- The saved-tree conversion table lands first.

## Decision Context

- `radii/trunkRadius` and `twig/diameter` promise wood and only size a box; the audit lists them with these. Whether they move, or go, is decided in R1's list.

## Open Questions

None.
