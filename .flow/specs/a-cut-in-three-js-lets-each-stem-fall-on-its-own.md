---
id: a-cut-in-three-js-lets-each-stem-fall-on-its-own
title: A cut in three.js lets each stem fall on its own
---

## Goal

A level cut through a tree also goes through the limbs that stand beside its trunk. In three.js all of that is handed over as one piece, so side limbs fall as one stiff body with a trunk nothing joins them to. Unreal parts them. three.js should do the same.

Who asked: the host, 28 Dec 2026, after the first pictures of a birch sawn at 1.3 m in Unreal, where three stems fell as one body.

## Background, checked in the code on 28 Dec 2026

- `StandingTree::cut` (`crates/telperion-core/src/mesh_cut.rs`) returns one `Severed` with all the wood, leaves and flowers that fall.
- The parting is in the core already: `Curve::stems` (`crates/telperion-core/src/pipeline/surface/curve/stems.rs`) says for each run which stem it falls with, heaviest first, and how much wood each has. Limbs whose wood touches at the cut are one stem. `Stems::heavy` says how many weigh enough for a piece of their own. It takes the `Parting` and how far each run stood before, and `StandingTree` holds both.
- Lighter stems must not hang on a piece they do not touch (host, 28 Dec 2026). `WindSolver::loose` (`crates/telperion-core/src/wind/loose.rs`) lets each fall to the ground by itself, all in one mesh, with no body; three.js can use it as it is.
- Unreal uses it through `telperion_mesh_stems`. There it sorts whole mesh buffers; three.js instead sorts the triangles of chunks, so that part is to be written.
- A level cut of a birch of 20 years at 1.3 m lets go of three stems over 1 kg, one of an oak of 60 at 6.7 m of thirteen.

## Acceptance Criteria

- **R1** One cut hands over a list of pieces, heaviest first, each with its own wood, faces, leaves, flowers, weight and centre. Together they are what fell, no more and no less, by a test.
- **R2** The smallest weight that gets a piece of its own is an option of the cut, 1 kg by default, and is documented as chosen, not sourced.
- **R2a** No part of a piece is unjoined to it, by a test, and no light stem stays in the air.
- **R3** A tree whose cut goes through one stem behaves as it does now, and its frame times do not rise. The longest frame of a cut into a dozen pieces is measured and stated.
- **R4** The changed return value is in the changelog and the migration notes, with a line of code before and after.

## Boundaries

- The rule for what is a stem is the core's and is not written again. The look of the cut faces stays as it is.

## Decisions

- **One cut hands over a list, heaviest first**, as in Unreal (host, 29 Dec 2026; the owner allows changed names and shapes before 1.0). No wood there: an empty list, where it was `null`.
- **The core decides, three.js sorts.** The Wasm answer names each run's stem by `Curve::stems` and `Stems::heavy`; the worker shares out triangles, leaves and faces by it. `Stems::twigs`, which gives `WindSolver::loose` its input, moved from the C crate to the core, so that C and Wasm share it.
- **Light stems are one last piece.** `WindSolver::loose` runs in the worker, at the cut, 30 times a second until all lie or 30 seconds are over. The game gets the ways as a table and plays them with `piece.fall(seconds)`. So the page computes no fall, and a paused game pauses it.
- **Options of the cut**: `smallest`, 1 kg, chosen by eye and not sourced; `ground`, the plane the light stems lie on, level at the trunk's foot by default.
- **A twig straightens as it falls.** A moving tree lets its twigs go in the pose it has, and their fall is solved for twigs at rest. So a twig is shown bent as it was in the first frame, and its bend goes out in the first 0.3 s of the fall; it then lies exactly as solved. The other pieces keep the pose they fell in. `WebGPURenderer` draws every tree at rest, so nothing changes there.
- **A piece can be cloned**, by itself or with its tree. A clone is drawn with the same meshes and materials and falls by itself. The wind's bend is one for a piece and its clones and goes out with the first that falls. A clone taken before a break's finer face is there keeps the coarser one, which goes with the last piece.
- **Each light stem is a `Group` of the last piece** (`piece.twigs`), moved as a rigid body. Unreal has them in one mesh with a bone each; three.js would need a skinned material for that, in WebGL and in WebGPU.

## Limits kept

- One ground plane for a cut, not the terrain under each twig.
- Each stem has meshes of its own. The oak below goes from 72 draw calls to between 1,157 and 1,292, shadows included; the twigs are 389 of its some 630 meshes. Merging the twigs once they lie was looked at (host, 29 Dec 2026: "if that is cheap") and is not cheap: a cut face is drawn from its place in the tree's space, so it cannot be moved into another mesh, and the code for the wood and the leaves does not fit under the 40,000 bytes of `three-cut.js`. The README states the number, and that a piece whose twigs lie can be disposed of.

## Measured on 29 Dec 2026

RTX 3080, WebGL, 2400 x 1350, Chromium without a window, 60 frames a second, a machine at a load of 24 to 38 from other work. Against the published 0.7.0 on the same page and tree.

| Cut | Pieces and twigs | Until the pieces are there: 0.7.0 | now | Longest frame: 0.7.0 | now |
|---|---|---|---|---|---|
| Scots pine, 25 years, 1.2 m | 1 | 19, 20 ms | 19, 18 ms | 16.8 ms | 16.8 ms |
| Silver birch, 20 years, seed 7, 1.3 m | 3 and 1 | 51, 68, 77 ms | 171, 178, 181 ms | 16.8 ms | 16.8, 16.8, 33.3 ms |
| Oregon white oak, 60 years, seed 37, 6.7 m | 13 and 81 | 220 ms | 1,140, 1,117, 898 ms | 16.8 ms | 50, 33.4, 16.8 ms |

The tree is seen whole until its pieces are there. The core needs 54 ms for the oak's cut, 18 ms of it for how the 81 twigs fall. The rest is handing the graphics card some 630 meshes a few in every frame.

## Beside it

- A date palm cut 0.05 mm above the ground panicked when it was meshed again (`leaf_bases.rs`, a stem of one joint). It did on the master before #524 and does no more: `a_palm_cut_at_its_foot_can_be_meshed` fails there and passes here.
