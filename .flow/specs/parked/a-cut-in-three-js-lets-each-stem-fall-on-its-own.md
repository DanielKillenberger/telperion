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

## Open Questions

- Whether games are given a list, or one piece that parts itself on request, which would break no caller.
