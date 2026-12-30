---
id: a-sawn-bough-is-parted-where-it-was-cut
title: A sawn bough is parted where it was cut
after: [a-cut-holds-on-every-seed]
---

## Goal

After a cut, each half of a tree has the colliders of its own wood and no others.

On a 60-year oak sawn level at 4.5 or 4.9 m, a collider of the fallen bough stayed with the stump, 3 m from the trunk where no wood is left. A game's solver then finds two bodies 12 cm deep in each other and throws the bough off.

## Cause

The core tells what falls by the way along each limb. The colliders were told apart by their place: each one of a sawn limb was asked whether it lay beyond the plane through the cut. This bough bends back further out and crosses that plane a second time, so one collider out there was cut in two as well.

## Acceptance Criteria

- **R1** A collider of a sawn limb stays or falls by the way along the limb, as its wood and leaves do. Only one that the cut's own place lies on is divided (host).
- **R2** It holds for limbs that fork beyond the cut, and for a limb sawn twice in two cuts (host).
- **R3** The test of stems and stump keeps its heights and its plain 5 mm. A new test saws the oak at 23 heights, from 4.5 to 8.9 m: no two bodies reach into each other by more than 5 mm beyond what the colliders of the same two limbs do in the whole tree. That is measured on the uncut tree, with colliders down to its twigs as the pieces have them, and the test names the pairs of limbs that need it, so a new pair fails (host).
- **R4** Wood, leaves and faces of a cut are unchanged.

## Known limit

A thin limb of this oak grows straight through a stouter one about 9 m up. Limb 46 has 33 mm of wood radius there and limb 1243 has 10 mm. Their middle lines pass within about 1 cm, their wood overlaps by 35 mm, and 48 of the thin limb's 1,056 bark corners lie inside the other. Measured on 30 Dec 2026, after this was merged; the 3 mm between them that stood here came from measuring ring to ring, with rings about 10 cm apart, and was wrong. Their colliders have 49 and 23 mm, because a straight capsule must cover the bend of its limb, and reach 65 mm into each other before any cut. A game does not meet that in the standing tree, whose colliders leave out limbs as thin as 1243; its pieces have them. A saw at 8.3, 8.5, 8.7 or 8.9 m makes two bodies of the two, and a game's solver pushes these apart by up to 65 mm.

Thinner colliders are no cure: to keep these two apart they would lie up to 29 mm inside the wood. The cure is in the growth, in `a-shoot-does-not-grow-through-its-tree-s-older-wood`. For limbs that do pass each other, `shorter-colliders-where-two-boughs-pass-close-by` cures it.

## Decision Context

- Host, 30 Dec 2026: the 23 heights are new, so they may promise that a cut adds nothing to what already stood. The bar of the older heights does not move.
- Host, 30 Dec 2026: the two limbs stay a known limit here, told in the Unreal guide.

- Host, 30 Dec 2026: a pull request of its own that waits for `a-cut-holds-on-every-seed`, which changes the same files.

## Open Questions

None.
