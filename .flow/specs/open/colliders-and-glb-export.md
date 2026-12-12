---
id: colliders-and-glb-export
title: Fitted Collision Capsules and glTF/GLB Export
---

## Goal

A game or DCC user who grows a Telperion tree today can only draw it in Telperion's own renderer: there is no physics shape for the trunk and limbs, and no file an engine (Unity, Godot, Unreal, Blender, Three.js) can import. This spec adds two consumers of the one pipeline's existing outputs, with no change to how a tree grows or draws:

1. **Fitted collision capsules** in `telperion-core`: a pure, deterministic query on the wood's `Curve` that returns capsules along the trunk and structural scaffolds.
2. **A glTF 2.0 binary (`.glb`) exporter**, `crates/telperion-export`, a native workspace crate with a CLI, that writes the wood surface, the foliage and flowers, an optional skinned rig from `MotionHierarchy`, and the capsules as node metadata.

## Acceptance Criteria

- **R1:** `telperion_core::colliders::fit(&Curve, Fit) -> Result<Vec<Capsule>>` returns capsules `{ a, b, radius, run, parent, order }` along every curve run whose order (parent hops from a root run) is at most `Fit::max_order` and whose widest ring reaches `Fit::min_radius`; each run is cut where its rings first fall below `min_radius`. The widest run (the trunk) always yields at least one capsule. No count caps the output.
- **R2:** Each capsule contains every ring it covers (ring centre's distance to the segment plus ring radius ≤ capsule radius) and stands at most `Fit::segment_error` outside the thinnest ring it covers, except where a single ring interval already exceeds it. Consecutive capsules of a run share end points; `parent` is the previous capsule of the run, or for a run's first capsule the nearest capsule of its nearest kept ancestor run, or `u32::MAX` for a root.
- **R3:** `fit` is deterministic (same curve and controls give identical output) and refuses a non-finite or negative `min_radius` and a non-finite or non-positive `segment_error` with `Error::InvalidValue` naming the control.
- **R4:** Colliders are opt-in: no `pipeline::Request` field and no default build path calls `fit`; `telperion.wasm` gains no bytes beyond its existing budgets (`node scripts/artifact-budgets.mjs` green).
- **R5:** `crates/telperion-export` writes a valid glTF 2.0 binary from a `Family` (`export(&Family, Options) -> Result<Vec<u8>>`) or from a `TreeMesh` built with its CPU wood (`write(&Scene) -> Result<Vec<u8>>`): a 12-byte header, a JSON chunk and a BIN chunk, every chunk 4-byte aligned, lengths consistent.
- **R6:** The wood is written as one mesh with one primitive per `SurfaceChunk` (positions, decoded unit normals, `u16` indices), front faces counter-clockwise as glTF requires. A `TreeMesh` without its CPU wood (`mesh::drawn`) is refused by name.
- **R7:** Leaves and flowers are written as their element mesh instanced with `EXT_mesh_gpu_instancing` (translation, unit-quaternion rotation, uniform scale from each stored leaf), withered leaves apart under their own material. Materials come from the family's `MaterialParams` rows (bark, leaf front, dead leaf, bloom front) with no species branch.
- **R8:** With `Options::skin`, the wood carries `JOINTS_0`/`WEIGHTS_0` (one joint per vertex, weight 1) bound to a `skin` whose joints are the `MotionHierarchy` limbs on the scaffold runs `Options::scaffold` selects, as a node hierarchy following the limbs' parent links, with inverse bind matrices; each other run's wood and leaves follow their nearest kept ancestor limb. Each joint node carries its limb's compliance, frequency, phase, tip and radius in `extras`. More joints than `JOINTS_0` can index (65,536) is refused by name.
- **R9:** With `Options::colliders`, each capsule from `colliders::fit` is a node whose local +Y axis runs from `a` to `b`, with `extras.telperion.collider` holding `shape`, `radius`, `height`, `a`, `b`, `run`, `parent` and `order`; under its run's joint when skinned.
- **R10:** A round-trip test parses each export of every shipped preset (Ordinary, Oak, Spruce, Beech, Birch, Palm, Telperion, Laurelin) at its shipped age and checks the header, chunk lengths, JSON integrity, every accessor's bounds and counts against its buffer view, every index below its vertex count, joint indices below the skin's joint count with weights summing to 1, and non-empty capsules covering the trunk and at least one scaffold run.
- **R11:** A CLI, `telperion-export <preset-id> <out.glb>`, writes a preset's tree with skin and colliders; an unknown preset or an unwritable path exits non-zero with the reason.
- **R12:** `[inferred]` The new crate's tests run in the gate and in CI inside the existing small-crates suite (`rust-wasm`, beside `telperion-wasm`), so a change to the core reruns them.

## Boundaries

- No change to growth, the wood sweep, leaf placement or any renderer; the one exception is a `run` field on `WoodRun` naming the curve run a piece draws, which the skin needs and which keeps `WoodRun` at 24 bytes.
- No textures, bark detail maps, flower stalks (laid by the renderer's draw, not stored in the element) or seasonal colours; materials are base colour, roughness and metallic only.
- No engine plugin or importer script; consumers read the standard glTF plus the documented `extras`.
- No package version bump and no `CHANGELOG.md` edit (a `release/0.3.0` PR is in flight).
- The exporter is native only; `telperion-wasm` does not depend on it.

## Decision Context

- **Opt-in by query, not by `Request` field.** `colliders::fit` reads a `Curve` the caller already has (`TreeMesh::curve`, `Outputs::curve`), so a default build pays nothing and nothing new is linked into the Wasm module unless a binding calls it.
- **Instanced foliage, not baked.** Measured at seed 42 on the shipped ages: the spruce has 40,396 leaf instances of a 5,772-vertex element (233 M vertices baked) and Telperion 189,286 instances. Baking cannot ship; `EXT_mesh_gpu_instancing` stores 40 bytes an instance. It is listed in `extensionsUsed` but not `extensionsRequired`, so a loader without it still opens the file and shows the wood. `[inferred]`
- **Skin on scaffold runs, not every run.** Every curve run as a joint gives 33,782 joints on the spruce and 50,467 on Telperion, which engines import slowly or not at all. The skin's joints are the runs the same `Fit` selects for colliders, so physics and rig share one skeleton; a caller wanting a joint per run sets `min_radius: 0` and `max_order: u32::MAX`. `[inferred]`
- **Foliage follows the rig by hierarchy.** Instanced meshes cannot be skinned in glTF, so each limb's leaves are an instancing node under that limb's joint node.
- **Capsules as nodes with extras.** Every importer named keeps node transforms and exposes extras (Blender custom properties, Godot metadata, Three.js `userData`, Unity via glTFast's extras), so a capsule is a node aligned to +Y, the axis Unity, Godot and Three.js capsules use, rather than a vendor extension no importer reads.

## Open Questions

None.
