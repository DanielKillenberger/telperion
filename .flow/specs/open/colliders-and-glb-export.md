---
id: colliders-and-glb-export
title: Fitted Collision Capsules and glTF/GLB Export
---

## Goal

A game or DCC user who grows a Telperion tree today can only draw it in Telperion's own renderer: there is no physics shape for the trunk and limbs, and no file an engine (Unity, Godot, Unreal, Blender, Three.js) can import. This spec adds two consumers of the one pipeline's existing outputs, with no change to how a tree grows or draws:

1. **Fitted collision capsules** in `telperion-core`: a pure, deterministic query on the wood's `Curve` that returns capsules along the trunk and structural scaffolds.
2. **A glTF 2.0 binary (`.glb`) exporter**, `crates/telperion-export`, a native workspace crate with a CLI, that writes the wood surface, the foliage and flowers, an optional skinned rig from `MotionHierarchy`, and the capsules as node metadata.

## Acceptance Criteria

- **R1:** `telperion_core::colliders::fit(&Curve, Fit) -> Result<Vec<Capsule>>` returns capsules `{ a, b, radius, run, parent, order }` along every curve run whose order (parent hops from a root run) is at most `Fit::max_order` and whose widest ring reaches `Fit::min_radius`; which of a run's rings carry capsules is R13. The widest run (the trunk) always yields at least one capsule. No count caps the output.
- **R2:** Each capsule contains every ring it covers (ring centre's distance to the segment plus ring radius ≤ capsule radius) and stands at most `Fit::segment_error` outside the thinnest ring it covers, except where a single ring interval already exceeds it. Consecutive capsules of a run share end points; `parent` is the previous capsule of the run, or for a run's first capsule the nearest capsule of its nearest kept ancestor run, or `u32::MAX` for a root.
- **R3:** `fit` is deterministic (same curve and controls give identical output) and refuses a non-finite or negative `min_radius` and a non-finite or non-positive `segment_error` with `Error::InvalidValue` naming the control.
- **R4:** Colliders are opt-in: no `pipeline::Request` field and no default build path calls `fit`; `telperion.wasm` gains no bytes beyond its existing budgets (`node scripts/artifact-budgets.mjs` green).
- **R5:** `crates/telperion-export` writes a valid glTF 2.0 binary from a `Family` (`export(&Family, Options) -> Result<Vec<u8>>`) or from a `TreeMesh` built with its CPU wood (`write(&Scene) -> Result<Vec<u8>>`): a 12-byte header, a JSON chunk and a BIN chunk, every chunk 4-byte aligned, lengths consistent.
- **R6:** The wood is written as one mesh with one primitive per `SurfaceChunk` (positions, decoded unit normals, indices as R14 states), wound counter-clockwise outward as glTF reads it over at least 99% of its area, and drawn double-sided as Telperion's renderer draws it. A `TreeMesh` without its CPU wood (`mesh::drawn`) is refused by name.
- **R7:** Leaves and flowers (florets as R15 states) are written as their element mesh instanced with `EXT_mesh_gpu_instancing` (translation, unit-quaternion rotation, uniform scale from each stored leaf), withered leaves apart under their own material. Materials come from the family's `MaterialParams` rows (bark, leaf front, dead leaf, bloom front) with no species branch.
- **R8:** With `Options::skin`, the wood carries `JOINTS_0`/`WEIGHTS_0` (one joint per vertex, weight 1) bound to a `skin` whose joints are the `MotionHierarchy` limbs on the scaffold runs `Options::scaffold` selects, as a node hierarchy following the limbs' parent links, with inverse bind matrices; each other run's wood and leaves follow their nearest kept ancestor limb. Each joint node carries its limb's compliance, frequency, phase, tip and radius in `extras`. More joints than `JOINTS_0` can index (65,536) is refused by name.
- **R9:** With `Options::colliders`, each capsule from `colliders::fit` is a node whose local +Y axis runs from `a` to `b`, with `extras.telperion.collider` holding `shape`, `radius`, `height`, `a`, `b`, `run`, `parent` and `order`; under its run's joint when skinned.
- **R10:** A round-trip test parses each export of every shipped preset (Ordinary, Oak, Spruce, Beech, Birch, Palm, Telperion, Laurelin) at its shipped age and checks the header, chunk lengths, JSON integrity, every accessor's bounds and counts against its buffer view, every index below its vertex count, joint indices below the skin's joint count with weights summing to 1, and non-empty capsules covering the trunk and at least one scaffold run.
- **R11:** A CLI, `telperion-export <preset-id> <out.glb>`, writes a preset's tree with skin and colliders; an unknown preset or an unwritable path exits non-zero with the reason.
- **R12:** `[inferred]` The new crate's tests run in the gate and in CI inside the existing small-crates suite (`rust-wasm`, beside `telperion-wasm`), so a change to the core reruns them.
- **R13:** A kept run's capsules cover its rings from the first that reaches `min_radius` to the next that falls below it, so every kept run carries at least one capsule; a single such ring is a sphere (`a` equal to `b`). Replaces R1's "cut where its rings first fall below" (review round 1: a limb whose first ring alone reached the radius had a joint and no capsule).
- **R14:** Wood indices are `u16`, and `u32` for a chunk that uses vertex 65,535, which glTF reserves for primitive restart in a `u16` accessor. Replaces R6's "`u16` indices".
- **R15:** Only florets are written as flowers; an organ instance flagged as a rachis (the `WITHERED` bit, which the renderer draws as a stalk alone) is left out with the stalks. Narrows R7.
- **R16:** `fit` and `write` return an error by name, never panic, on input they cannot draw: a run whose points lie past the curve's, material rows outside their bounds, a capsule that is not finite, a motion hierarchy whose limbs are not one a run in run order, wood buffers that disagree with each other; a leaf of zero size is written with no rotation and zero scale.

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
- **Bark is double-sided.** Measured on the oak at its shipped age: 3% of the wood's triangles (0.3% of its area) are small folds at forks whose counter-clockwise face turns against their normals. Telperion's renderer draws wood with `cull_mode: None`, so these never show there; a single-sided glTF material would cull them. Every material is therefore double-sided, and the round-trip test holds the inward area under 1% on every preset.
- **Default `Fit`: 3 cm, order 2, 2 cm error.** Measured at the shipped ages: oak 28 joints and 162 capsules, spruce 91 and 308, beech 58 and 256, birch 31 and 154, date palm 315 and 1,096 (its frond rachises are 3 cm wood), Telperion 433 and 4,411, Laurelin 430 and 4,333 (after R13; `SUMMARY.md`); one fit takes under 1 ms. `[inferred]`
- **`WoodRun::run`.** A skin binds each wood vertex to its run's joint, and a run longer than a chunk is split into several pieces, so the run table alone cannot say which run a piece draws. The new field sits in the struct's padding (still 24 bytes); no renderer or binding reads `WoodRun`.
- **The new crate rides the `rust-wasm` suite.** A suite of its own would add a receipt, a CI job and four workflow outputs for eleven tests that run in about 3 s; the small-crates job already exists for this.
- **Capsules as nodes with extras.** Every importer named keeps node transforms and exposes extras (Blender custom properties, Godot metadata, Three.js `userData`, Unity via glTFast's extras), so a capsule is a node aligned to +Y, the axis Unity, Godot and Three.js capsules use, rather than a vendor extension no importer reads.

## Evidence

`.flow/evidence/colliders-and-glb-export/SUMMARY.md`: the Khronos glTF validator's results on every preset's CLI export, and the files' sizes.

## Open Questions

None.
