---
id: the-size-row-acts-on-every-grown-tree-or-goes-away
title: The size row acts on every grown tree or goes away
---

## Goal

`a-grown-tree-s-leaves-sit-the-way-its-species-says` (R3) asked that no leaf row stays accepted and silent. It settled `divergence` and `leafSplay` and left `size` for a pull request of its own: today the row is marked dormant without fronds. Finish it.

## Acceptance Criteria

- **R1:** Before any code the builder reports to the host, from a run, what `size` does today on a grown tree with leaves, on a palm and on a leafless tree, in the ordinary row and in the supernatural one, and which law already says the same. The host decides: read it, or remove it with a migration.
- **R2:** After the change no path accepts `size` without effect: the parameter table, the MCP tools, Studio and `docs/parameters.md` agree.
- **R3:** With a migration, a stored palm and a stored leafless tree open unchanged, shown byte for byte on one of each.
- **R4:** `npm run check:pins` and the gate are green.

## Boundaries

- Leaf length stays the law #350 set.
- No species or template branch.

## Decision Context

- The decision that `size` gets its own pull request, the supernatural row included, is the host's and stands in the closed spec's Decision Context.
- Filed on 25 Dec 2026, because the closed spec promised it and no spec held it. Meant for 1.0, after 0.6.0.
