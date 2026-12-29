---
id: an-old-london-plane-draws-fast-near-by-in-unreal
title: "An old London plane draws fast near by in Unreal"
after: [unreal-draws-the-layered-bark]
---

# An old London plane draws fast near by in Unreal

## Goal

A player who stands beside an old London plane in Unreal gets a frame time near that of the other trees. Today the bare tree alone takes 36 to 42 ms.

## What was measured

Unreal 5.9, RTX 3080, one bare tree at 2560 × 1440, median of 150 frames, in ms, 28 and 29 Dec 2026:

| | 0.9 m | 2.5 m | 8 m |
|---|---|---|---|
| London plane of 80 years, old bark material | 36.4 | 40.1 | 32.4 |
| London plane of 80 years, the Studio's bark | 38.4 | 41.6 | 33.1 |
| Oak of 50 years, the Studio's bark | 12.7 | 10.8 | 10.0 |

- The bark is not the cause: it adds 1 to 2 ms.
- The plane's wood has 9.1 million triangles in its finest level.
- From the code: the wood of a tree is one mesh, and Unreal picks one level for the whole of it, by the size of the tree on the screen. Beside the trunk that is large, so twigs 20 m overhead would be drawn as finely as the bark in front of the eye.

## Acceptance Criteria

- **R1** First the 36 ms are taken apart: the triangles in the colour pass, the shadows, ray tracing if it is on, and the bark. One part is left out at a time, and the level drawn at each distance is read off.
- **R2** The cause that R1 names is removed for every tree, not for the plane alone.
- **R3** The bare plane is measured at 0.9, 2.5 and 8 m before and after, beside the oak, the pine and the birch, none of which gets slower. The host sets the target after R1.
- **R4** The trunk near by, the crown overhead and the shadow on the ground look the same, still and in motion, and no level pops where it did not before.
- **R5** A leaf still hangs on drawn wood at every distance.

## Boundaries

- No limit on how large or fine a tree may grow, and no species case.
- The memory of the added meshes, if any, is measured and stated.

## Open

- Not proved: that the triangles and their shadows are the cause. They fit the number and nothing was left out to test it.
- Not proved: that parting the wood by height or by limb, each part with its own level, helps enough. It costs more draw calls.
- Not measured: the plane in leaf, and other trees of its size.
