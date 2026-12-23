---
id: a-three-js-forest-of-whole-trees-runs-at-game-speed
title: A three.js forest of whole trees runs at game speed
---

## Goal

A three.js game draws thousands of whole Telperion trees, leaves included, at game speed, and a tree still holds up when the camera stands beside it. Today `telperion/three` draws every tree at full close-up detail at every distance, so games strip our foliage and make their own.

Owner, 23 Dec 2026: "we should ship that in the new version let's just make that version 1.0 and make sure it's stunning 1.0 release" and "we'll do lod and looks in parallel".

Measured by the host on 23 Dec 2026 (a package build from before the last merges, default age, `{ surface: true, foliage: true }`), triangles in one tree:

| | Placed leaves or shoots | Triangles each | Leaves | Wood |
|---|---|---|---|---|
| Oregon white oak | 26,096 | 60 | 1.6 M | 0.9 M |
| Silver birch | 38,417 | 260 | 10 M | 1.2 M |
| Scots pine | 25,789 | 3,416 | 88 M | 1.4 M |
| Norway spruce | 71,341 | 2,336 | 167 M | 3.1 M |

## Acceptance Criteria

- **R1 Baseline and design first.** Before anything is built, the host gets: frame time and triangles of the present adapter for 1, 10 and as many spruces as it manages, on the desktop's RTX 3080 in WebGL and WebGPU; and a design note of about a page saying how detail is chosen, what is shared between trees, how many draw calls it takes, and what each step of detail costs in memory. The host answers before the build.
- **R2 The core's own steps.** The adapter draws the detail steps the core already makes, through the npm package: the nested steps of a leaf, shoot and flower; coarser wood; and fewer, larger leaves far away with the crown's covered area kept. No second rule for simplifying is written in TypeScript, there is no picture stand-in, and no species branch.
- **R3 A forest object.** One object takes grown trees as models and many placements (position, rotation, uniform scale) and draws them, sharing each model's data. The game calls one update per frame with its camera. Adding, moving and removing a tree does not rebuild the others. A single `buildThreeTree` tree uses the same steps.
- **R4 Speed.** The test scene has 4,000 placed conifers and saplings from at least 6 grown models plus 450 seedlings, seen from a high game camera and from the ground, at 2560 x 1440. On the RTX 3080 it holds 60 pictures a second with shadows on, 99 % of pictures under 16.7 ms, in WebGL and in WebGPU. The CPU time of the update stays under 2 ms. The same scene is measured on the M3 Max. If R1 shows this bar to be wrong, the host moves it with the numbers, not the builder.
- **R5 Look.** Side-by-side stills against full detail at 5, 20, 60 and 200 m for spruce, pine, oak, birch and a cherry in bloom show no thinner, greyer or thicker crown that a person notices at normal size. A slow walk-in clip shows no visible jump. The host looks at every still.
- **R6 Seasons, wind and fruit keep working** at every step of detail, or the README names what does not and why.
- **R7 Cost of loading.** Growing and preparing a model, its memory on the card and its transfer size are reported for the four trees above, and a game can ask for only the coarser steps when it never comes close.
- **R8 Size.** The Wasm and script ceilings in `scripts/artifact-budgets.json` hold. `three.js` has about 25 bytes left under its ceiling, so the forest is its own entry or the owner is asked, with the number.
- **R9 Docs.** README, `packages/three/README.md` and the landing page or Export dialog show a forest in a few lines. A runnable example page of the test scene is in the repository.

Added 23 Dec 2026 by the host, after the first game that uses the package answered. This work is the first priority of 1.0.

- **R10 Our own foliage is the main case.** The game drops its own needle sprays, a workaround, once our steps look as good or better at the distance of a strategy game and run well. `a-three-js-game-dresses-our-trees-in-its-own-leaves` is parked, so the ladder type belongs to this spec alone and may be simplified.
- **R11 The whole crown stays.** At every step the drawn tree keeps its full height and its outline in 8 directions within a bar the builder proposes and the host sets, and the leader is never dropped. A test holds it. The game's own attempt kept the biggest branches and left spruces looking chopped off.
- **R12 Thin needles do not fade with distance.** Covered area is kept at every step, measured in pictures at the distance the step is drawn, not only on meshes. The game's own needles vanished in the mipmaps.
- **R13 The steps are handed out plainly.** A game gets reusable meshes for each step of a grown tree, instances them itself in three.js and decides when to switch; where a whole-tree mesh is cheaper at a distance, the step is one. The forest object of R3 is built on the same steps and is optional.
- **R14 The game's test.** The same seeded Norway spruce close, at gameplay zoom, and with about 4,000 trees on screen. The game handles snow and wind itself; our wind still works for others (R6).

## Boundaries

- The pieces and materials a tree is dressed with belong to `a-three-js-game-dresses-our-trees-in-its-own-leaves` and `three-js-trees-look-as-good-as-the-studio-s`. The seam between the specs is fixed below.
- The missing middle steps for shoots, compound leaves and flowers are built in `every-library-tree-opens-and-turns-smoothly-in-the-browser`; use them, do not build them twice.
- No change to how a tree grows, no cap on it, no change to the Studio's or Unreal's renderer.

## Decision Context

- **Checked in the code by the host, 23 Dec 2026, master at `a5a785dba`:** the core makes nested steps for each element with a deviation in metres (`crates/telperion-core/src/pipeline/foliage/levels.rs`), two more for conifer shoots (`pipeline/grow/spray_lod.rs`), and view-independent coarse wood (`coarse_prefix` in `pipeline/surface/curve/tessellate.rs`). The Wasm build request already reads a `detail` of `minWoodRadius` and `foliagePrefix` (`crates/telperion-wasm/src/generate.rs`). The WebGPU forest merges leaves in groups of 4, 16 and 64 and keeps their area (`crates/telperion-render/src/shaders/forest_foliage_select.wgsl`). The npm output holds none of the element's steps: only the finest mesh, the packed placements and the full wood. `packages/three/three.ts` makes one `InstancedMesh` for all leaves of a tree and has no notion of distance.
- **The seam (host; since 23 Dec 2026 the own-leaves spec is parked and the ladder is this spec's alone, R10).** A piece of foliage is a ladder: meshes from coarse to fine, each with its deviation in metres, plus one material. This spec chooses and draws steps of any ladder. The own-leaves spec supplies a game's ladder, which may have a single step. Neither knows which of the two it was given.
- **The test scene** comes from the first game that uses the package: 3,786 spruces and saplings plus 447 seedlings on its largest map.
- WebGL cannot choose detail on the card the way our WebGPU renderer does, so the choice per tree or per group of leaves probably runs on the CPU. Unproven; the design note settles it.
- 60 pictures a second is the host's choice of bar.

## Open Questions

None for the owner.
