---
id: our-renderer-draws-unique-trees-inside-a-three-js-game
title: Our renderer draws unique trees inside a three.js game
after: [prototype-our-renderer-draws-the-trees-inside-a-three-js]
---

## Goal

A three.js game on `WebGPURenderer` adds one object to its scene and gets a forest in which every tree is grown from its own seed, on demand, drawn by our renderer with its detail, light and wind, and standing correctly among the game's own things. It is the main way to draw a forest in three.js in 1.0. Owner, 25 Dec 2026: "yes and just go right into developing fully fledged 1.0 once prototypes confirms feasibility".

The prototype's result decides the design. The host rewrites the criteria below from it before the first builder starts, and splits the work into child specs where one pull request would be too large.

## Acceptance Criteria

- **R1** A small public entry in the npm package: create it for a renderer, plant a tree by place, species, age and seed, move and fell it, update once a picture, dispose. A bad input or a missing WebGPU fails with a named error that points to `telperion/forest`.
- **R2** Trees and the game's things hide each other correctly, with smooth edges, and the game's see-through things in front of trees work or are named as a limit.
- **R3** Shadows in both directions, and the same sun, sky light and colour as the game's own things.
- **R4** Unique trees grow in the background, nearest first, and leave and return the same, without a visible stutter.
- **R5** Wind and seasons.
- **R6** The speed bar set from the prototype's figures, for 1,000 and 4,000 trees, from a high camera and from the ground.
- **R7** Line of sight, `telperion/sight`, answers for these trees too.
- **R8** Our Studio, landscape page and Unreal plugin draw as before.
- **R9** The README's first forest example uses it, it is tried in an empty project, and the package's size ceilings are set from the measured size.

## Boundaries

- No stand-ins, copies or pictures of trees; no artificial limits.
- `telperion/forest` stays for WebGL.
- Not part of 0.6.0.

## Decision Context

- The renderer's Wasm is about 4 MB before compression (a local build of 20 Dec 2026) and is loaded only by games that use this entry.

## Open Questions

None until the prototype's verdict.
