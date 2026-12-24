# Draft spec: three.js draws several leaves to an instance

Status: draft, not started. It changes something `@telperion/three` documents, so the choice is Daniel's (host, 24 Dec 2026).

## Goal

A birch in three.js draws as fast as before its leaves got places of their own. It now takes 6.0 ms at 40 m where it took 3.4, and 5.8 ms close up where it took 3.9.

## Why it is slow

Each leaf is an instance of its own, and a birch leaf is 45 vertices. The graphics card is slow at very many very small instances. The triangles are the same as before.

## The change

One instance draws several leaves, five in the trial. The leaves' matrices, colours and crown shade move from per-instance attributes into one texture, and the vertex shader reads the leaf it is drawing from there.

## Numbers

WebGL, 61 frames, medians of three alternating rounds, load 17 to 20, in ms. The pictures were the same to the pixel.

| Tree, distance | Before this branch | One leaf an instance (now) | Five leaves an instance |
|---|--:|--:|--:|
| silver birch, 40 m | 3.4 | 6.0 | 3.0 |
| silver birch, close | 3.9 | 5.8 | 3.8 |
| weeping willow, 40 m | 5.2 | 4.7 | 4.3 |
| weeping willow, close | 6.2 | 6.0 | 6.1 |
| European beech, 40 m | 6.6 | 6.4 | 6.3 |
| European beech, close | 5.3 | 5.2 | 5.2 |

Two leaves to an instance gave the birch 3.6 and 3.9 ms.

## What changes for someone who uses the leaves' mesh

- **Reading:** `instanceMatrix`, `instanceColor` and `aShade` on the leaf mesh no longer hold one entry a leaf. The matrices are still in the tree's own output: `leafTransform` over `foliage.leaves`.
- **Editing:** moving, hiding or recolouring one leaf with `setMatrixAt` or `setColorAt` stops working. It would need a method of ours that writes the texture.
- **Counting:** `count` is no longer the number of leaves.
- **Merging:** the README's recipe for merging the meshes multiplies each placement's `instanceColor` into its colour. It would have to read the texture, or the leaf mesh stay as it is with `merged: true`.
- **Own materials:** a material put on the leaf mesh in place of ours draws the leaves in the wrong place, because it does not read the texture. This includes depth materials for shadows.

## What stops working

- **Picking.** three.js's `Raycaster` reads `instanceMatrix`, so a ray no longer hits a leaf where it is drawn. Wood is not affected.
- three.js's own bounds of the leaf mesh, which it needs to skip a tree that is out of view. The trial switched that check off. The real thing has to set the bounds itself.

## Still to be shown

- **WebGPU:** nothing was measured there. The trial patches the WebGL shader only. WebGPU needs the same read written in three.js's node language, its own times on the three trees, and the same pictures.
- Moving trees: each leaf also carries the limb it rides on, which would have to move into the texture too.
- Memory: a leaf takes 20 floats in the trial's texture, 80 bytes, on top of the output.
- Whether the branch `a-three-js-forest-of-whole-trees-runs-at-game-speed` already answers this for forests. It should land first.

## Choices

- **A. Build it for every tree.** Fastest, and breaks picking and editing for everyone.
- **B. Build it as an option** of `buildThreeTree`, off unless asked for. Nothing breaks, and the birch stays slow by default.
- **C. Leave it.** The birch stays at 6 ms.

The builder's recommendation is B.
