---
id: every-random-tree-in-the-studio-grows
title: "Every random tree in the Studio grows"
---

## Goal

About one in 110 of the explorer's new trees is refused with "foliage connector length", and the Studio passes it by without a word. The trees refused are ordinary ones whose leaf is cut into leaflets. Every point of the tree space should grow.

Found on 28 Dec 2026 while counting refusals for `a-clear-trunk-comes-from-the-tree-s-neighbours`.

## What is known

Run on master at c61a2bcb0 through `newTree` and `WebStudioWorker.measure`:

- 58 of the numbers 1 to 6,000 have a stalk longer than their leaf. All 58 have more than one leaflet; none is a whole leaf. Numbers 31, 33 and 96 were built and refused: stalks of 109, 89 and 52 mm on leaflets of 103, 75 and 49 mm.
- `apps/studio/explore/dress.ts` draws `/element/length` for one leaflet and `/element/connectorLength` as a share of the whole leaf's length. `build_element` in `crates/telperion-core/src/pipeline/foliage/element.rs` takes a stalk no longer than the blade it carries.

Unknown: whether a leaflet's stalk longer than its blade is ever right in a real plant. If it is, the bound in the core is the fault and goes instead of the draw.

## Acceptance Criteria

- **R1:** The question above is answered from a botanical source before anything is changed.
- **R2:** Of the numbers 1 to 6,000, none is refused for the length of its stalk. A test asks it of the rows, without growing the trees.
- **R3:** A whole leaf's stalk is drawn as before.
- **R4:** The spec lists what else refuses a random tree among 1 to 600, with counts, and whether each is the machine's memory or a rule of ours.

## Boundaries

- No fallback: a point that cannot grow is refused by name, never replaced by another tree.
- A link to one of the trees that grew before may name another tree only if the rows' draw has to change for it, and the explorer's era says so.
