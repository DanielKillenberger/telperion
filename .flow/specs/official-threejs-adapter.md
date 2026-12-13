---
id: official-threejs-adapter
title: Official Thin Three.js Adapter (@telperion/three)
---

## Goal

A Three.js developer drops a grown Telperion tree into a scene in a few lines. The adapter is a private workspace package, `packages/three/` (`@telperion/three`), that turns the published engine's output into Three.js objects. It reads only `telperion`'s public, engine-agnostic API (`TreeEngine`, `TreeOutput`, `SurfaceChunk`, `decodeNormals`, `leafTransform`, `Family`, `PRESETS`, `presetById`). The core, the Wasm binding and the published package do not change.

## Acceptance Criteria

- **R1:** `packages/three/` follows `packages/render/`'s workspace conventions: a private `package.json` named `@telperion/three` with source `.ts` exports, `telperion` as a `file:../..` dependency, and the root `tsconfig.json`, `vitest.config.ts` and npm workspaces picking it up with no new config file. `three` is a `peerDependency` and a `devDependency` (with `@types/three`) of that package only.
- **R2:** `buildThreeTree(output, family)` returns a `TelperionThreeTree`, a `THREE.Group`, holding:
  - one `THREE.Mesh` per `SurfaceChunk`: `Float32` positions, normals from `decodeNormals`, `Uint16` indices, sharing one `MeshStandardMaterial` whose colour is the family's bark colour (`barkRed/Green/Blue`, linear) and whose roughness is `barkRoughness`;
  - one `THREE.InstancedMesh` for `foliage`: the leaf mesh, one instance per packed leaf with its matrix from `leafTransform`, a per-instance colour that is the family's leaf front colour turned by a hue offset in `hueRangeLow..hueRangeHigh` and scaled by a brightness offset in `brightnessRangeLow..brightnessRangeHigh`, drawn per instance from the same hash and hue rotation the reference renderer uses (`vary`, `hue_shift` in `crates/telperion-render/src/shaders/common.wgsl`), on a double-sided material;
  - one `THREE.InstancedMesh` for `organ` (flowers) when the output carries one, its base colour the family's bloom front colour, varied per instance by the same rows; `[inferred]` the reference shader applies the same hue and brightness line to petals;
  - no species branch: every value comes from the family's rows or the output.
- **R3:** `TelperionThreeTree.dispose()` disposes every `BufferGeometry` and `Material` it allocated and every `InstancedMesh`'s instance buffers, and a second call does nothing.
- **R4:** Malformed input fails with an error that names what is wrong, never a partial or fallback tree: an output carrying neither `surface` nor `foliage`; a chunk whose positions, normals and indices disagree in length or whose index points past its vertices; leaves present with no reference box; a family colour, roughness or variation row that is not a finite number. `[inferred]`
- **R5:** A Vitest suite in `packages/three/` builds every shipped preset (`PRESETS`, the flowering Telperion and Laurelin and the non-flowering natural presets alike) through `TreeEngine` and `@telperion/three` and checks: chunk vertex, index and normal validity (finite positions, unit normals, indices inside the chunk); foliage and flower instance counts equal to the packed leaves and florets; per-instance colours finite and within 0..1; a finite, non-empty bounding box for the group; the R4 errors; and disposal of every geometry and material.
- **R6:** `packages/three/README.md` shows a 5–10 line drop-in example that works with `WebGLRenderer` and `WebGPURenderer` (only standard materials and instancing, no `onBeforeCompile` or GLSL injection).
- **R7:** The change touches no file under `crates/`, `src/`, `dist/` or `scripts/artifact-budgets.json`; `node scripts/artifact-budgets.mjs` reports the same sizes as on master. `npm run typecheck`, `npm test`, `npm run build`, `node scripts/artifact-budgets.mjs` and `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` pass.

## Boundaries

- No change to `telperion-core`, `telperion-wasm`, the published `telperion` package, its artifact budgets, the root `version` or `CHANGELOG.md` (a `release/0.3.0` PR is in flight).
- The adapter is not published to npm in this change; it stays `private` like `@telperion/render`.
- The reference renderer's shading (bark relief, plates, lichen, leaf veins, backlit transmission glow, withered-leaf colour, crown shade) stays in `telperion-render`. The adapter maps the base colour, roughness and per-leaf variation rows only.
- No options argument, LOD, streaming or growth animation; a caller rebuilds and disposes per tree.
- The parked `fn-17-first-external-engine-integration` stays parked: it asks for one external engine proven end to end with measured latency and memory, which this adapter does not claim.

## Decision Context

- The owner named this package and its API in the request (12 Dec 2026); the parked fn-17 spec covers a wider integration proof and is not started by this one.
- Leaf roughness is `1 − cuticleGloss` (the row is "how tight the highlight on a leaf's upper face is", 0..1) and petals share it, since no petal gloss row exists. `[inferred]`
- The per-leaf colour is written whole into `instanceColor` over a white material colour, because a hue rotation is not a per-channel multiply of the base colour. `[inferred]`
- Colour rows are linear reflectances; Three.js's working colour space is linear sRGB, so the values go in unconverted. `[inferred]`
- Double-sided leaves are the backlit-friendly shading: Three.js flips a back face's normal, so a leaf seen from behind is lit by its own facing side instead of going black. A transmission pass (`MeshPhysicalMaterial.transmission`) was rejected: it renders the scene a second time and is not needed for a drop-in adapter. `[inferred]`

- `three` is a peer at `>=0.187.0`, the version tested; `InstancedMesh.dispose()` freeing its instance buffers is what R3 relies on. `[inferred]`
- Evidence: [RESULT.md](../evidence/official-threejs-adapter/RESULT.md) (tests, and the live WebGL and WebGPURenderer proof).

## Friction

- 13 Dec 2026: the first gate run waited about 3 minutes for room in `telperion-heavy`. I committed the round-2 fix during that wait, and the gate then refused the dirty tree by name. Cost: one requeue. Disposition: none needed. The refusal worked as designed, and the mistake was editing the checkout while a gate was queued on it.

## Open Questions

None.
