---
id: the-wood-round-a-tree-has-a-height
title: The wood round a tree has a height
after: [a-clear-trunk-comes-from-the-tree-s-neighbours]
---

## Goal

A tree grown among neighbours has the light of a wood that is always half as tall as it is. A forest beech's limbs rise over such a wood within a few years and then grow in open light for life, so they never come short and never die (`STAND.md` in `.flow/evidence/a-beech-s-limbs-are-measured-against-scanned-beeches/`). Real neighbours are often taller. That one number becomes a parameter, so each tree can say how far it got ahead of its wood. No shipped tree changes. The host ordered it on 29 Dec 2026.

## Acceptance Criteria

- **R1:** `/traits/form/neighbourHeight` is the wood's height as a share of the tree's own, 0 to 1, default 0.5, wire 534. It replaces the constant in `grow/wood.rs`, and nothing else in the wood changes.
- **R2:** Every shipped tree is byte-equal to master's at the default: wood, leaves and flowers.
- **R3:** With `neighbourCloseness` 0 the row does nothing: a tree alone has no neighbours. At 0 it leaves no wood.
- **R4:** A taller wood lifts the crown and draws it in, in a species that bears shade and in ones that do not.
- **R5:** The row's text says that it describes the place, not the species, and that a tree alone has none.
- **R6:** A tree saved before it opens with 0.5. `[inferred]`
- **R7:** Studio has a slider for it beside "Grown among neighbours". `[inferred]`
- **R8:** The row is tried on one other shade-bearing and one light-demanding species of the maker's starts, and what it does there is recorded in `OTHERS.md` beside this spec's evidence.

## Boundaries

- No preset and no start takes another value here. The owner sees the beech with it first.
- The gap, the wood's leaves and how dense they are stay as they are.
- The default stays 0.5: at 0.7 cherry, Laurelin and Telperion kept one tuft alone at the foot more often (`a-clear-trunk-comes-from-the-tree-s-neighbours`).
- Beech rows and why one or two early limbs hang on are other work.

## Decision Context

- **One share for the whole life.** The wood grows with the tree, as before. A youth in shade and an old age in the open needs a second value and stays unbuilt.
- **It ends at 1.** The wood is a wall that never gives way, where real neighbours share the light. From .85 up the beech starves (31 to 21 m tall), so a wood taller than the tree has nothing to show yet.
- **A seed does not move it.** A seed already shifts the closeness by up to 40 %. Shifting this too would change every shipped tree.
- **No source for the .5 or for a species' own value.** How tall real neighbours are, as a share, was not found. It is set by eye against scans or photographs.
