---
id: a-cut-tree-in-three-js-is-drawn-in-few-calls
title: "A cut tree in three.js is drawn in few calls"
after: [a-cut-in-three-js-lets-each-stem-fall-on-its-own]
---

# A cut tree in three.js is drawn in few calls

Asked by the host, 29 Dec 2026: it must be in before any release.

## Goal

An oak cut into many stems costs a game little: at most twice the draw calls the whole tree has, and no frame that hangs.

## What was measured on 29 Dec 2026

Oregon white oak, 60 years, seed 37, sawn at 6.7 m: 13 pieces and 81 twigs. RTX 3080, WebGL, 1600 x 900, no window, a load of 25 from other work. The whole tree is drawn in 72 calls, shadows included; after the cut 1,292.

Where the 863 ms of one cut went (three earlier runs took 898 to 1,140 ms):

| Part | Time | Of it work on the page |
|---|---|---|
| Worker: the core's cut 53 ms, its answer read out 39 ms, the way to the page | 109 ms | none |
| Wood parted by index lists, 9.9 MB in 6 frames | 81 ms | 21 ms, longest step 11 ms |
| Leaves, in 38 frames | 633 ms | 65 ms, longest step 5 ms |
| The rest: the first faces, the stems' groups | about 40 ms | not measured apart |
| Afterwards, finer faces, in 92 frames | 1,518 ms | 28 ms, longest step 18 ms |

- The leaves wait and hardly work: patching the gaps they leave is charged as 79 MB of upload, 31 of 38 frames ended on that. All 53,526 placements of this tree hold 4.3 MB.
- Every finer face is charged a whole frame's 2 MB, whatever its size.

Where the calls come from, in meshes (each is drawn twice, once for the shadow):

| | Wood by index | Divided wood | Faces | Leaves |
|---|---|---|---|---|
| Stump | 13 | 1 | 1 | 6 |
| 13 pieces | 156 | 13 | 13 | 54 |
| 81 twigs | 143 | 81 | 81 | 84 |

Every stem has wood in nearly all of the tree's 12 lots of vertices. The heaviest uses 305,000 of the 762,000 vertices, the other twelve together 263,000, the twigs 22,000.

`BatchedMesh` was tried on the twigs' wood and faces, in three 0.187; its 0.188 differs in how it keeps its draw order. In both renderers its matrix comes after `position`, so a face still finds its place in the tree.
- WebGL: 1,292 calls become 686, and 5 of 1.4 million pixels differ by more than 2 of 255.
- `WebGPURenderer` draws each part of a batch by a call of its own: a birch's cut went from 592 to 606. 142 pixels differ, by up to 34, probably because a face's light does not turn with its part.
- It has no data per leaf besides a matrix and a colour, so the leaves' shade, seat and limb have no place in it.

## What was built, approved by the host on 29 Dec 2026

The host's conditions: the targets below are the acceptance, on a quiet card in both renderers; the picture stays as it was; a real upload of 79 MB still never lands in one frame; the changelog shows only the final form of `twigs`; the shadows of falling twigs move with them; the memory comes back with `dispose()`.

1. **The twigs are three meshes**: all their wood, all their faces, all their leaves. Each vertex and each leaf names its stem, and a small texture holds where each stem is. The vertex code moves it after `position` is read, for wood, faces and leaves alike, where the wind's bend is written in for WebGL and in `positionNode` for `WebGPURenderer`, as `packages/three/stalk.ts` does. `twigs` becomes their number, since none has an object of its own.
2. **All leaves are parted in one go.** Where that is less than patching the gaps, each stem's are written into one new mesh, 4.3 MB for this oak.
3. **A piece that uses few of the tree's vertices gets its own copy of them**, in the frames before it is handed over: the twelve lighter pieces 263,000 vertices, about 15 MB of memory. The heaviest goes on drawing from the tree's.
4. **Finer faces are made ready in the worker**, and each is charged what it weighs.
5. **The wood's shader is a file of its own in each language**, and a page fetches the one its tree is drawn in: 37.1 KB with WebGL and 36.7 KB with WebGPU, where the one file had a ceiling of 40,000 bytes. The owner on 29 Dec 2026: "Yes, allow the extra file for WebGPU", so `three-cut-wgsl.js` has a ceiling of its own, 16,000, and is fetched only with `WebGPURenderer`. The 40,000 stay for what a WebGL page fetches: 26,000 for `three-cut.js` and 14,000 for `three-cut-glsl.js`. A tree on `WebGPURenderer` that no frame drew before the worker had grown it fetches both, 48.8 KB, since that renderer may fall back to WebGL. Where a second kind of renderer draws the tree, it fetches its own language then, and the faces have the bark's plain colour until it is there.
6. **The programs a cut needs are built at `prepareCut()`**, by meshes without extent that are drawn once.
7. **A mesh is freed before the vertices it shares.** `WebGPURenderer` otherwise frees them for every mesh that draws from them, and the oak's wood went to the card again in one frame, at the cut and with each piece disposed of. Found while measuring; it was so before.
8. **A cut face asks for its own side.** `WebGPURenderer` draws all of them by the nodes of the first, which had its side built in. The warm-up is a stump's face, so every piece's would have been lit as one. Before, a piece's face came first and the stump's was lit as one: its rim black where WebGL shows white bark, its grain lit from below ([before and now](../evidence/a-cut-tree-in-three-js-is-drawn-in-few-calls/stump-webgpu-before-now.jpg)).
9. **A frame gets up to 6.5 ms of work and 3 MB to upload.** It ends early where another step as long as the last would not fit, and none is waited out between the wood and the leaves.

10. **A tree built without `three/tsl` lets its twigs fall in `WebGPURenderer` too.** Such a tree is drawn there as Three.js draws plain materials, which no shader code of ours moves. The first frame that draws its twigs fetches `three/tsl`, and they hang until it is there.

A flower that becomes fruit has no attribute left for its stem's name in WebGPU, so `aOrigin` carries it as a fourth number.

## Measured on 29 Dec 2026, after

The same oak, RTX 3080, 1600 x 900, no window; three cuts each. "Work" is the longest stretch of ours in one frame.

| | Pieces there | Work | Longest frame | Calls |
|---|---|---|---|---|
| `WebGPURenderer`, load 35 falling to 20 | 276, 271, 253 ms | 6.7 ms | 33 ms once, else 17 | 142 |
| WebGL before point 9, load 17 | 335, 318, 319 ms | 6.5 ms | 17 ms | 141 |
| WebGL now, load 27 | 472, 490, 573 ms | 10.0 ms | 17 ms | 141 |

The last row had to share the machine: the worker took two to three times as long as in the others. A quiet run of WebGL is outstanding. In WebGPU a birch of 20 years took 70 ms (before 240) and a pine of 40 years 9 ms (before 30); in WebGL at that load 112 (206) and 26 (41).

Pictures, checked on 29 Dec 2026: against the code before, 1 to 278 of 1.44 million pixels differ by more than 2 of 255 (oak, birch, a birch in wind, cherry, a birch in flower; at rest and falling), single pixels scattered in the crown. The code before drawn twice gives the same picture; with only its draw order changed, 97 to 432 pixels differ, in WebGL and WebGPU alike, so equal depths decided by order explain it.

## Acceptance Criteria

- **R1** The oak above is drawn in at most 144 calls at rest, in both renderers. By count of meshes 140: stump 16, heaviest piece 15, twelve pieces of 3, twigs 3, twice each.
- **R2** The work of a cut on the page takes at most 8 ms in any frame, measured without the game's own drawing, and no frame of the cut is longer than those before it on a quiet machine.
- **R3** The oak's pieces are there within 300 ms. Pine and birch take no longer than now.
- **R4** The pictures of birch, pine and oak are as before, on both renderers.
- **R5** The package's ceilings hold and are not raised, but for the WGSL file the owner allowed (point 5).

## Friction

The host read the four entries on 29 Dec 2026: none needs a change in this repository.

- Looks at the card waited up to 20 minutes for its lock: shader builds and uploads were counted on the software renderer instead. Nothing to change here.
- Times swung twofold with the machine's load. The figures that decide are taken in a slot the host keeps quiet, by one command.
- A quiet slot's flag was gone for less than a second, and a bench of 7 seconds started in between. The watcher waits until it has stayed away.
- A message that arrives stops a background command: runs were kept short and started again. That is the tool's, not this repository's.

## Review

Round 1, at f3e67ea91, found six things; five were faults here and are fixed, each with a test that failed before (`packages/three/cutpiece.test.ts`, `cut.test.ts`): the last step of a twig's path was read beyond its end where rounding said so; twigs hung in `WebGPURenderer` without `three/tsl`; a second kind of renderer had no language for the faces; a face's pattern turned wrongly while its twig sprang back from the wind; a tree let go of while the shader was fetched counted as held. The sixth is the outstanding quiet run. Found beside them: a tree built with `three/tsl` and drawn by `WebGLRenderer` left its twigs' shadows hanging.

Round 2, at da95e4a7b, found two more, both fixed with tests that failed before. A clone of what was left standing never asked for its renderer's language. A file that could not be fetched was passed over in silence: now the page gets one named error (`reportError`), once for `three/tsl` and once per tree and language, and it is not asked for again. It is no throw in a later frame, since that would stop a game's drawing loop for good over a lost connection.

Looked at on the card, a birch: without `three/tsl` in `WebGPURenderer` its twigs fall as in the code before (88 of 1.44 million pixels differ), and in wind, a tenth of a second into the spring-back, 176 (WebGPU) and 204 (WebGL) do. A tree cut under one renderer and then drawn by another of the three kinds shows its grain there within a second.

## Boundaries

- The core's stem rule, the look of the faces and what a piece offers a game stay, but for `twigs`.
