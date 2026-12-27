---
id: a-tree-grows-the-root-plate-its-wood-can-pay-for
title: A tree grows the root plate its wood can pay for
---

## Goal

No tree is refused because its root plate asks for more wood than the tree has. The plate becomes what a tree can afford: it grows toward the size its species strives for and stops where the wood ends.

Today `roots.rs` refuses the whole tree with `root plate section modulus exceeds coarseRootRatio biomass budget`. In a count on 27 Dec 2026 (commit 7bec85e9a) this was the most common refusal: 1,562 of 24,000 points drawn around nine known species, and 3,810 of 6,000 at the first try when every parameter was drawn by itself. The owner's rule is that the tree space is limited only by crashes and by not being a tree.

## Acceptance Criteria

- **R1:** A test on the base takes at least ten of the refused points and shows them refused; with the change each one grows, and its roots stay inside `coarseRootRatio` times the shoot's wood.
- **R2:** Every tree that grows today is the same to the byte.
- **R3:** The change is by degree. Along a line of parameters that crosses today's refusal, the plate, the collar and the roots' volume have no jump, tested at steps small enough to show one.
- **R4:** The plate that a tree got is what the collar, the roots and everything that reads them use; no second place still holds the size that was asked for. A report says when a tree got less than its species strives for, and by how much.
- **R5:** The refusal and its error text are gone. A tree with no wood for any root (`coarseRootRatio` of 0) has a defined result, stated in the parameter's text and tested.
- **R6:** The share of refused points is counted again on the same 24,000 and 6,000 points, before and after, with every other reason for refusal listed beside it. A tree that now passes this rule may still fail another one; that is reported, not hidden.
- **R7:** Pictures of at least twelve of the newly growing trees, from close at the foot and whole, looked at by the builder. The foot must read as a tree's foot.

## Boundaries

- No new parameter and no cap. `plate` stays what the species strives for.
- The other refusals of the count (leaf brightness range, collapsed triangles, a bud without bark contact) are not part of this.

## Decision Context

- The code already shortens the roots' reach first and then the anchor length, each by degree, before it refuses. The last step in that row is missing: the plate itself. A comment there says the incompatibility is surfaced instead of changing `plate` silently; R4's report keeps that openness without refusing the tree.
- A real tree builds its root plate from the wood it has, year by year. A plate as large as asked for, whatever the tree can pay, was a sculpted outcome.

## Open Questions

None.
