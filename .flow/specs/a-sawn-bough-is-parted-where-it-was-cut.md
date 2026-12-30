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
- **R3** The test of stems and stump asks the oak at 23 heights, from 4.5 to 8.9 m, at the 5 mm it had (host).
- **R4** Wood, leaves and faces of a cut are unchanged.

## Decision Context

- Host, 30 Dec 2026: a pull request of its own that waits for `a-cut-holds-on-every-seed`, which changes the same files.

## Open Questions

None.
