---
id: three-js-trees-look-as-good-as-the-studio-s
title: "Three.js trees look as good as the Studio's"
---

## Goal

A tree from the npm package looks close to the same tree in the Studio: bark with depth, leaves that let light through, crowns that are darker inside. Today the adapter draws plain coloured surfaces.

Owner, 23 Dec 2026: "make sure it's stunning 1.0 release". The host derived this spec from that sentence; the owner has been told.

## Acceptance Criteria

- **R1 What matters first.** The same trees (oak, birch, Scots pine, cherry in bloom), seed, light and camera in the Studio and in three.js, close and whole. The host names from these pairs which differences a person sees, in order. Only those are built.
- **R2 Bark** has its species' pattern, colour and relief at close range and stays calm at a distance, in WebGL and WebGPU.
- **R3 Leaves** carry their front and back colour, veins where they are visible, sheen and light shining through; crowns darken towards the inside.
- **R4 One source.** The numbers come from the family's material rows and the patterns from the maths in the core's material crate, baked or shared, never written a second time by hand. No species branch.
- **R5 Cost.** The forest scene of `a-three-js-forest-of-whole-trees-runs-at-game-speed` still meets its bar, or each feature's cost is measured and the costly ones are used near the camera only.
- **R6 Standard use.** The trees stand in a game's own scene, with its lights, shadows, fog and tone mapping, without asking the game to change its renderer. A game can still pass its own materials.
- **R7** Pairs before and after are looked at by the host and then by the owner. The README's list of what is not mapped is brought up to date.

## Boundaries

- No match pixel for pixel, no path tracing, no post effects shipped with the trees.
- Size ceilings hold, or the owner is asked with the number.

## Decision Context

- `packages/three/README.md` states today that bark relief and plates, lichen, veins, transmission, withered leaves and crown shade are not mapped. Bark is one flat colour with a roughness (`packages/three/three.ts`).
- It waits for the own-leaves spec because both change how foliage gets its material.

Settled with the host on 23 Dec 2026, during the build:

- Three pull requests: light and colour (#338), bark and leaves up close (#343), bark marks and flower stalks (#348).
- The maps are baked in a worker at 512 texels unless said; the tree stands in plain colours until they are ready. What only some trees need is a file of its own, fetched when a tree needs it.
- The wait for the own-leaves spec was lifted.
- Not built, and named in the package's README: burls, a trunk's relief against the sky, a leaf's own bend, withered leaves, the shadow a stalk casts, stalks on a tree merged into one mesh, and the glow of Telperion and Laurelin.

Pictures, costs and checks: `.flow/evidence/three-js-trees-look-as-good-as-the-studio-s/RESULT.md`.

## Open Questions

None.
