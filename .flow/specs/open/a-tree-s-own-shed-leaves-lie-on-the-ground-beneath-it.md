---
id: a-tree-s-own-shed-leaves-lie-on-the-ground-beneath-it
title: "A tree's own shed leaves lie on the ground beneath it"
after: [lighting-the-forest-s-leaves-takes-half-the-card-s-time]
---

# A tree's own shed leaves lie on the ground beneath it

## Goal

Under a tree that sheds, the ground carries the leaves that tree dropped: its own shapes and sizes, thick near the trunk, thin at the crown's edge, building up in autumn and fading as they rot.

Owner, 26 Dec 2026, on a scratch picture of 25,244 leaves of our 40-year oak dropped from where they grew: "the dropped leave test with our leaves looked pretty good already".

## What is known

- Today the ground only has small painted flecks round a trunk (`floor_litter` in `scene.wgsl`, litter colours in `forest_terrain.wgsl`). Nothing lies on it.
- A tree already holds each leaf's place, size, outline and the clock at which it falls (`leaf_senescence`, readable through `telperion_mesh_leaf_fall_clocks`).
- In the scratch test each leaf fell from where it grew, drifted, rested on what was below, sagged and rotted over three years. The bed thinned at the crown's edge by itself, and last year's leaves were darker and holed. No count of ground leaves was set. Drift, curl and rate of rot were set by eye.
- The test was slow Python, drawn from straight above. Its curl was too weak and its colours need work.
- Unknown: how it looks from eye height and from close to the ground, how it looks in motion, and what it costs in our renderer in time and memory.

## Acceptance Criteria

- **R1:** Prototype first, one oak in the Studio on flat ground: its own leaves drawn a second time where they land. Stills from above, from eye height and from 20 cm above the ground, beside photographs. The host judges them before anything else is built.
- **R2:** Leaves rest on the ground and on each other without floating or sinking visibly from 20 cm, on flat ground and on the valley's terrain, and round the trunk's foot and roots.
- **R3:** Where a leaf lies follows from where it grew, when it fell and the wind. Two trees of one species have different beds. The same seed gives the same bed.
- **R4:** New parameters are causes: how fast a species' leaves rot and how much they curl as they dry. Nothing sets a number of leaves on the ground. A species that sheds little has little beneath it, without a species branch.
- **R5:** The bed follows the season with the crown: a leaf is on the branch or on the ground, never both and never neither.
- **R6:** Far away the ground takes the colour of the same bed. The change from leaves to colour is not visible as the camera moves.
- **R7:** Cost measured before and after in the 1,000-tree forest at 1440p, from above and from the ground, in time and card memory. The owner sees the pictures and the cost before it merges.

## Boundaries

- No picture or map made per tree, and no scanned or imported leaves.
- No walking through leaves, no leaves blown about after they land.
- Moss, twigs, ferns and mushrooms are not part of this.

## Decision Context

- 26 Dec 2026, host: starts after the lit pass of the forest's leaves has landed, since both touch how leaves are drawn and this one adds leaves near the camera, where the ground view is still over its time.
- The owner sees the prototype's stills early (R1), before the forest work.

## Open Questions

- Whether the bed is on by default in 1.0 or a quality setting. Decided by the owner from R7's numbers.
