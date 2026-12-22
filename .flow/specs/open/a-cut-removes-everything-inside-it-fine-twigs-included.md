---
id: a-cut-removes-everything-inside-it-fine-twigs-included
title: A cut removes everything inside it, fine twigs included
---

## Goal

`GrowthSession::cut` promises to "remove every part of the tree inside `region`, as the committed year draws it in summer" (`crates/telperion-core/src/mesh.rs`). It severs the limbs, but the fine twigs drawn from a limb outside the region keep their full length and stand inside it. Somebody who cuts a tree in the Studio sees up to 1.9 m of twigs above the plane. The launch film's cut shot needs it right.

Reported by the film build on master 21a167083, Sargent cherry, age 26, everything above a plane removed: at 2.4 m the tallest drawn wood is 3.73 m, at 3.0 m it is 4.54 m, at 3.6 m 5.55 m, at 4.3 m 6.01 m. The overshoot follows `/traits/form/twigReachM` (reach 1.26 leaves 4.54 m at the 3.0 m plane, 0.8 leaves 3.99 m, 0.3 leaves 3.46 m).

## Acceptance Criteria

- **R1:** The report is reproduced by an ordinary test on the drawn tree, red on the base, before anything changes.
- **R2:** After a cut, no drawn wood, leaf, flower or fruit has its foot inside the region, and no drawn wood reaches farther into it than its own radius, at the committed age in the summer pose. Tested for a plane at four heights, a sphere and a box, on the cherry, the oak and a conifer.
- **R3:** A twig that crosses the boundary ends there with a cut face, like a severed limb. A twig that starts inside is gone. Twigs outside the region are unchanged to the byte.
- **R4:** The years after the cut grow on from it: wood that was removed does not come back at full length the next year, and new shoots are ordinary growth.
- **R5:** Every consumer sees the same cut tree: the Studio, `ForestRenderer`, the Unreal plugin through the C interface, export, picking and wind. This follows from the one pipeline; the pull request shows it for the Studio and one other.
- **R6:** An uncut tree is byte-identical and no slower.

## Boundaries

- No new parameter and no species branch.
- No filter in a renderer that hides twigs: the tree itself is cut.
- Leaves may hang into the region by their own length when their twig stands outside it.
- Healing, callus and disease of the wound are out of scope.

## Decision Context

- Checked by the host: the promise in `mesh.rs` and the severing loop in `pipeline/grow/engine.rs`, which tests the grown wood only. Not checked by the host: the figures above, and where drawn twigs are resolved from their limb.
- The builder proposes how the cut is remembered (the limb's twigs carry where they end, or the region is kept with the session) and brings it to the host before building it, with the memory it costs. A design that needs more than a small record per affected limb goes back to the host.

## Open Questions

None.
