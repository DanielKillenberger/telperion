---
id: a-twig-s-leaves-stand-at-its-joints-and-the-joints-show
title: A twig's leaves stand at its joints, and the joints show
after: [twigs-differ-in-strength-and-show-their-joints]
---

## Goal

A twig seen close shows where its leaves sit: a narrow ring at each joint, and the leaf at the joint. Today a broad leaf stands at a random place between two joints, and the drawn swellings are more than a centimetre long at a spacing that has nothing to do with the leaves, so a twig still reads as a wire (host, 29 Dec 2026, on the first trial: "as a long spindle between joints ... like bamboo or bone").

## Acceptance Criteria

- **R1:** A leaf, a pair of leaves and an axillary flower stand at a joint of their shoot, never between two.
- **R2:** Joints lie as far apart as the tree says: its leaves for a metre of shoot over the leaves its arrangement puts at one joint, one for alternate and two for opposite ones, or an internode length the engine has that says the same. One number for a tree and no new row. A tree that needs more than one goes back to the host first.
- **R3:** The joints are no comb: their spacing varies a little along the shoot.
- **R4:** Each joint is drawn as a ring a few millimetres long whose height follows the shoot's own thickness, in the drawn surface alone; the wood's own radius does not change.
- **R5:** The packer that places leaves and the shader that draws rings agree on every joint; a test puts both side by side.
- **R6:** No memory is added for the joints, and the other bounds are those of the spec before: 5 % on wood and time, the same leaf area, no change at the far steps.
- **R7:** Close pictures of an oak, a beech and a birch, in leaf and bare, stand beside photographs, and the twigs no longer read as wires.
- **R8:** A shoot of one internode bends at its joint with its bearer. Since shoots differ in strength more of a spruce's long shoots are ruler-straight single internodes: on the control spruce 0.41 from 0.22, on the shipped one 0.59 from 0.54 (host, 29 Dec 2026).

## Boundaries

- No buds here; they are a question of their own.
- Colour and light stay as they are.
- `twigs_taper_from_their_bearer_to_a_living_tip` stays word for word.

## Decision Context

- "It is also the botanical truth: a leaf stands at a node, never at a random place between two. Leaves may shift for it." (host, 29 Dec 2026)
- A list of the leaves' places for each run would add 21 % to a birch's wood, 4 % to an oak's and 3 % to a beech's (measured, 29 Dec 2026). Rejected for that.
- The drawn rhythm to replace is `shoot_shape` in `crates/telperion-render/src/shaders/shoot.wgsl` and its twin `shape` in `crates/telperion-core/src/pipeline/surface/curve/tessellate/shoot.rs`.
- The near mesh has too few rings for a ring a few millimetres long, but can be given more at chosen places, as it is at branch sockets (read in the code, not tried).
