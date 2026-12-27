---
id: a-birch-can-draw-twice-as-fast-in-three-js
title: A birch can draw twice as fast in three.js
---

## Goal

A game that asks for it gets a silver birch from `buildThreeTree` that draws as fast as it did before #356 gave each broad leaf a place of its own. The birch takes 6.0 ms a frame at 40 m today, where it took 3.4, and 5.8 ms close up, where it took 3.9.

Owner, 27 Dec 2026: "Yes, after the bigger things". Parked until those have landed.

## Acceptance Criteria

- **R1:** With the option on, the birch takes at most 3.4 ms at 40 m and 3.9 ms close up on the owner's card, and no tree in the table below gets slower than without it.
- **R2:** With the option off, the output is the same to the byte.
- **R3:** WebGL and WebGPU draw the same picture with the option on and off, on birch, willow and beech, with shadows.
- **R4:** A leaf follows its limb with the option on.
- **R5:** A tree out of view is skipped, and none in view is lost.
- **R6:** The README names what does not work with the option on, and what to do instead.
- **R7:** The memory it adds is measured and stated.

## Boundaries

- No leaf's place, shape or colour changes. Needles and flowers keep their instances. #354's steps are not touched.

## Decision Context

Measured on 24 Dec 2026: WebGL, 61 frames, medians of three alternating rounds, desk under load 17 to 20, in ms.

| Tree, distance | Before #356 | One leaf an instance | Trial, five leaves an instance |
|---|--:|--:|--:|
| silver birch, 40 m | 3.4 | 6.0 | 3.0 |
| silver birch, close | 3.9 | 5.8 | 3.8 |
| weeping willow, 40 m | 5.2 | 4.7 | 4.3 |
| weeping willow, close | 6.2 | 6.0 | 6.1 |
| European beech, 40 m | 6.6 | 6.4 | 6.3 |
| European beech, close | 5.3 | 5.2 | 5.2 |

- The trial moved the leaves' places, colours and shade into one texture that the vertex shader reads. Its pictures were the same to the pixel. WebGPU, moving trees and memory were not measured.
- It is an option, off unless asked for (host): the package documents the mesh as one leaf an instance. With the option on, `setMatrixAt`, `setColorAt`, `Raycaster` on leaves, `count`, a game's own material on the leaf mesh and the README's merge recipe stop working, and we have to set the mesh's bounds.

## Open Questions

None.
