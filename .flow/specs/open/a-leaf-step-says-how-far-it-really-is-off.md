---
id: a-leaf-step-says-how-far-it-really-is-off
title: A leaf step says how far it really is off
---

## Goal

A leaf is drawn in the cheapest step that looks the same from where it is seen. Today a step can claim to be further off than it is, so a finer one is drawn for longer than needed. Found while building the ground ferns, 28 Dec 2026.

`build` in `crates/telperion-core/src/pipeline/foliage/levels.rs` halves a tolerance and takes the first set of sections within it. It then stores the tolerance (`deviation: tolerance`), although the set's own error is at hand (`errors[step]`). The renderer draws a step once its stored error is under half a pixel.

Measured on each shipped tree's leaf, at commit `3d6c0bf52` plus one printing line. The coarsest step is always right, because the first tolerance is its own error. "Takes over at" is computed: error times 2,967 m, for a leaf at the size its settings give, 1080 lines and a 40 degree view.

| Leaf | Step, triangles | Recorded | Real | Takes over at, today | With the real error |
|---|---|---|---|---|---|
| Japanese maple | 8 of 60 | 15.3 mm | 1.9 mm | 45 m | 6 m |
| Japanese maple | 16 of 60 | 0.96 mm | 0.24 mm | 2.8 m | 0.7 m |
| Ordinary | 12 of 32 | 2.8 mm | 0.57 mm | 8 m | 1.7 m |
| Yoshino cherry | 20 of 40 | 1.2 mm | 0.26 mm | 3.6 m | 0.8 m |
| Date palm | 12 of 64 | 7.1 mm | 3.7 mm | 21 m | 11 m |
| Telperion | 24 of 44 | 2.4 mm | 1.3 mm | 7 m | 3.7 m |
| Oregon white oak | 12 of 60 | 7.1 mm | 4.5 mm | 21 m | 13 m |
| European beech | 12 of 36 | 5.3 mm | 3.1 mm | 16 m | 9 m |
| Silver birch | 8 of 52 | 3.3 mm | 2.9 mm | 10 m | 9 m |

The other steps of these trees, and the spruce, pine, willow and Laurelin, lie between 1.0 and 1.8 times their real error. In a local try on the ferns, one leaflet shape then drew a third to a half fewer leaf triangles, and others almost nothing.

### Not known

- What a whole tree or forest gains. The table is of single leaves; no frame was timed.
- Whether a step that takes over nearer can be seen to change in motion. The real error is of the mesh's surface. It says nothing of how a leaf's light changes with fewer sections.
- What else reads the number. `foliage/pinna.rs` holds each step to twice the finer one's error, `foliage/bloom.rs` raises it for petals, and `foliage/steps.rs` drops steps too near each other. Each may keep other steps than today.
- Whether the levels must be chosen anew. A set of sections is now picked for a halved tolerance; with the real errors the doubling of triangles may be reached by better sets.

## Acceptance Criteria

- **R1** A step's recorded error is the one measured on its mesh, and a test compares the two on every shipped leaf.
- **R2** The triangles and the frame time of a forest are given before and after, at eye height, and the pictures beside each other show no loss.
- **R3** No step pops in motion on the live page.

## Boundaries

- No species branch. Built after the growth and leaf-area changes of 28 Dec 2026, which move the same numbers.

## Decision Context

- The measurements are the fern builder's, the criteria the host's, 28 Dec 2026.
