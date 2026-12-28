---
id: the-studio-saws-a-tree-as-cleanly-as-the-plugins-do
title: The Studio saws a tree as cleanly as the plugins do
after: [a-cut-face-shows-the-rings-of-the-years-the-tree-grew]
---

## Goal

"Cut above a plane" in Tree Studio leaves the same flat face of rings that three.js and Unreal show, on a stump whose ground and height stay as they were.

## What is known

Read from the code and from pictures of the live page, 28 Dec 2026, on master at e51fcfdfd. A silver birch, a date palm and Laurelin were cut:

- The Studio draws no face at all. Its page gets the tree as a packet, and the packet's reader leaves the lists of faces and saws empty. The bare end is the last ring of the bark, drawn to a point: the raised pith.
- Nothing is held under the plane either, since that needs the saws. Laurelin's root ridges stand above it.
- A twig on the stub of a sawn limb is handed down to the trunk by the conversion, close under the trunk's own face, and its leaves grow out of the wood.
- The mound of soil at the foot is sized by the crown that stands. With the crown gone it sinks, and a birch's roots stand out.
- The height in the title comes from a box round the last ring that is far too large: 1.4 m for Laurelin cut at 1.0.
- A click sets the height where the look crosses the middle of the trunk, not where it meets the bark.

## Acceptance Criteria

- **R1:** A birch, a date palm and Laurelin cut above a plane show the flat face with their own rings, no point in the middle, no leaves out of the wood and no ridges above the plane. A palm shows its own kind of face.
- **R2:** The ground and the roots at the foot look as they did before the cut.
- **R3:** The title gives the height the stump was cut at, within 5 cm.
- **R4:** A click on the trunk puts the plane where it meets the bark, from any height of the eye.
- **R5:** A cut tree grows on as before. What is new leaves the limb below the face.
- **R6:** A tree that was never cut has the same wood, leaves and picture as before.

## Boundaries

- The look of the accepted cut wood stays as it is.
- When a stump sprouts and when it dies stays as the grower does it: a stem with no living shoot below the cut stays bare.
- No choice of tool in the Studio.

## Decision Context

- 28 Dec 2026, host: a change of its own after `a-cut-face-shows-the-rings-of-the-years-the-tree-grew`, small, and merged as soon as it is ready.
- 28 Dec 2026, host: the title's height is the highest point of the drawn stump, from its vertices where the box is loose.
- 28 Dec 2026, builder: the packet carries the crown that stood over a stump, 16 bytes more on every tree, and its version goes up. Page and module come from one build.
- 28 Dec 2026, builder: a twig whose bearer is sawn as close as the twig itself is left out. Handing it further down made a new sprout on the bark.

## Open Questions

- None.
