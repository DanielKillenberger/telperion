---
id: leaves-keep-their-outline-in-three-js-and-in-exported-models
title: Leaves keep their outline in three.js and in exported models
---

## Goal

A leaf drawn through `telperion/three` or from an exported GLB has the outline of its species, as it has in the Studio and in Unreal. Since d29c3c36a (#232, 14 Dec 2026) the outline is cut in our own renderers' material only. In the npm package and in GLB files the oak's leaf is a smooth oval, which had lobes in 0.5.0, and the Japanese maple's leaf is a five-sided board. Picture: `leaf-lobes.jpg` in the evidence of `release-0-6-0-for-npm-and-a-linux-unreal-plugin-zip` (branch of that name, ba0fef613).

## Acceptance Criteria

- **R1:** `telperion/three` draws every preset's leaf with its own outline, in the picture and in its shadow, with no added triangles.
- **R2:** An exported GLB carries the same outline, as an ordinary alpha-cutout texture that standard viewers read. Checked by the glTF validator and in one viewer that is not ours.
- **R3:** The outline comes from the one description of the leaf the family already has (`telperion-materials/src/cpu/leaf.rs` computes it on the CPU). No second outline and no picture files kept by hand. A test compares the mask with the Studio's outline for the oak, the maple and one plain leaf.
- **R4:** Edges hold up: looked at from 20 cm, 2 m and the whole tree, leaves neither vanish nor shimmer with distance more than the Studio's do, and a leaf without lobes looks as it does now.
- **R5:** Cost is stated: Wasm bytes against the 1,400,000 ceiling, npm and GLB size, time to make the masks, frame time of the default oak in three.js before and after.
- **R6:** Needles, fronds and petals are looked at too; what needs a mask gets it by degree from the same rule, with no species branch.
- **R7:** Whoever uses the raw arrays of the package finds one documented way to get the mask, and `packages/three/README.md` shows it.

## Boundaries

- The mesh is not cut again: the oak would go from 1.6 to 4.5 million leaf triangles.
- No veins, colour or surface textures; only the outline.
- The Studio, `ForestRenderer` and Unreal do not change.

## Decision Context

- Found by the 0.6.0 release build on 23 Dec 2026. #232 left three.js and GLB out on purpose as a known follow-up.
- Checked by the host: the picture. Not checked: the added Wasm size and which presets besides oak and maple lose shape.
- Issue #320 (needle triangles in `telperion/three`) is a separate build and may touch the same adapter.

- **Built (23 Dec 2026).** The outline moved out of `cpu/leaf.rs` into `telperion-materials/src/outline.rs`, which the CPU maps and the new `leaf_mask` both use. The maps' bytes did not change.
- **The mask is 512 texels a side, tested at half.** The alpha outside a leaf that fills under half the square (the maple) is a little above zero, so its coarser levels do not average below the half and make it vanish.
- **The package hands out white RGBA, not one byte a texel.** It works as an ordinary `map` in both of Three.js's renderers and in any engine. An `alphaMap` is read from green in one and red in the other.
- **`mask: false` leaves the mask out of a build.** The Studio's portrait and library workers and the library script build foliage and never read the mask, so they ask for that and cost what they did. Drawing it on first read was tried and dropped: it kept the engine's memory alive and ran outside its error handling.
- **Teeth are part of the outline.** Beech and birch have no lobes but the Studio cuts their teeth, so R1 and R3 give them the mask. "A leaf without lobes" in R4 is read as one whose margin the Studio leaves whole.
- **No `alphaToCoverage`.** It writes partial alpha into the canvas, so an opaque page would show through the leaf's edge. The measured shimmer stays under the Studio's without it.
- **`dist/three.js` stays under its ceiling by 25 bytes.** Master had 30 left. The room came from class fields that are now declared only, and one shared maker of shadow materials.
- Which presets lose shape without the mask: oak, Japanese maple, European beech, silver birch and weeping willow.
- Evidence: `.flow/evidence/leaves-keep-their-outline-in-three-js-and-in-exported-models/RESULT.md`.

## Open Questions

None.
