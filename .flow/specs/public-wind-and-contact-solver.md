---
id: public-wind-and-contact-solver
title: Public wind and contact solver for package consumers
after: [interactive-limb-contact-response, official-threejs-adapter]
---

## Goal

A consumer of the npm package (a game on Three.js, a voxel engine, a collider) gets the same moving tree the reference renderer draws: wind that sways it and a hand or a body that pushes its branches aside, from one solver, with no second implementation to drift. Until now the hierarchical spring-damper solver lived in `crates/telperion-render`, which the package does not ship, so a consumer had the wood and the leaves and no way to move them.

## Acceptance Criteria

- **R1 (one solver, in the core):** `WindSolver`, `Contact`, `LimbPose`, `run_to_limb`, the foliage and floret limb maps and the cantilever (`LimbPose::deform`) live in `telperion-core::wind`. `crates/telperion-render/src/wind.rs` keeps only the GPU wrapper (`WindGpu`) and re-exports the core's types; no solver arithmetic exists twice. `LimbPose` stays 80 bytes, calm dormancy and `ForestWindPool` behave as before, every render wind and contact test passes, and the poses are bit-identical to the base commit's on a recorded run. `telperion-core --no-default-features` still builds and tests.
- **R2 (opt-in motion output):** `engine.build(family, { ..., motion: true })` adds `limbIds: Uint32Array` to each `SurfaceChunk` (a limb per wood vertex), to `foliage` (per leaf) and to `organ` (per floret), and a `TreeMotion` as `output.motion`. With `motion` omitted or false, every buffer and the diagnostics are byte for byte what the base commit builds, and no `limbIds` or `motion` key appears. A `motion` flag that is not a boolean is refused by name.
- **R3 (`TreeMotion`):** `limbCount`; `limbs` (each limb's `baseRest`, `tipRest`, `parentLimb` with -1 for a trunk, `order`); `setWind(strength, direction, gust)`; `setContacts(contacts)`; `advance(timeSeconds): Float32Array` of 20 floats a limb; `poses()`; `settled()`; `deformPoint(limbId, restPoint)`. `setWind(0)` returns the limbs to their exact rest poses unless a contact is moving them. A wind share outside 0 to 1, a non-finite direction or time, a contact with a non-finite centre or push or a radius that is not finite and positive, and a limb id outside the poses are each refused by name; a refused contact set leaves the one before in force.
- **R4 (stale handles):** A `TreeMotion` belongs to the build that made it. After the engine builds again, releases, or is disposed, every call on the handle throws by name and touches no other tree's state.
- **R5 (Three.js adapter):** `buildThreeTree` on an output with motion gives each wood mesh a per-vertex `aLimbId` `BufferAttribute`, the leaves and flowers a per-instance `aLimbId` `InstancedBufferAttribute`, and one `DataTexture` of poses (RGBA, float, 5 texels wide, `limbCount` high, nearest). Its `MeshStandardMaterial`s carry the reference cantilever through `onBeforeCompile`: a wood vertex and its normal are moved, a leaf or floret is moved and turned whole about its seat. `tree.setWind`, `tree.setContacts`, `tree.updateMotion(time): boolean`, `tree.applyPoses(poses)` and `tree.deformPoint` drive it; `dispose()` frees the texture. A tree built without motion has no attribute, no texture and its stock materials, and each motion method throws saying how to get motion.
- **R6 (the GPU agrees with the CPU) [inferred]:** In a browser, the bent stock shaders compile and link under `WebGLRenderer`; the GPU puts every wood vertex and every leaf seat within 1 mm of `deformPoint` on a tree a gust has carried over a metre; a moving tree at rest draws the same pixels as the still tree; and calm air returns the frame to it exactly.
- **R7 (shadows follow) [inferred]:** A moving tree's meshes cast their shadow in the pose they are drawn in, for directional, spot and point lights.
- **R8 (package and budgets):** `packages/three` stays a private workspace package and nothing is published; its README says how it can ship later as `telperion/three` or `telperion-three`. No artifact ceiling in `scripts/artifact-budgets.json` is raised, the version and `CHANGELOG.md` are untouched, and the exact byte deltas are recorded.
- **R9 (verification):** Rust, Node and browser tests cover R1 to R7; the two guards and `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` pass; a cross-family review returns `SHIP`; CI is green on the draft PR.

## Boundaries

- No leaf flutter: a leaf rides its limb and does not turn on its own hinge, as the reference renderer's leaves do in wind.
- No motion under Three.js's `WebGPURenderer`, which does not run `onBeforeCompile`; the tree draws there at rest.
- One moving tree per engine; a forest of moving trees takes an engine each or shares poses through `applyPoses` and clones.
- No change to `packages/render`, the apps, or the reference renderer's drawing. Its `Contact` and `packContacts` stay as they are beside the package's own.
- No publishing, no version bump, no `CHANGELOG.md` entry, no `telperion/three` export yet.

## Decision Context

- **The move is by line range, not a rewrite.** `wind.rs` is split by concern in the core (`math`, `gust`, `grid`, `rig`, `contact`) with the statements unchanged, so the poses stay bit-identical: one recorded run (oak, age 20, 420 steps of lagged wind then calm, a contact held from step 60 to 300) hashes to `49a64dc9f158c8db` over 384 limbs on the base commit and on the moved solver. The core gained an optional `bytemuck` feature so the render crate can still cast `LimbPose` slices; the core's default build takes no new dependency.
- **The solver's constants are inventoried, not exempted.** The core's `generation_limit_guard` reads every limit-shaped expression under `crates/telperion-core/src`, so the move put the solver's 48 sites in front of it (spring ranges, time steps, grid clamps, `MAX_LIMBS = 384`). Each is declared in `docs/generation-limits-inventory.json` with its reason; the guard itself is unchanged. `MAX_LIMBS` bounds the limbs the solver simulates, and every run past them rides its nearest simulated ancestor, so it sets the motion's resolution and limits nothing that grows (AGENTS.md, "No artificial limits", is about growth). It is the value the render crate already had.
- **Refusals name the member.** `Contact::new` now returns the core's `Error::InvalidValue` (`contact.radius = -1`), and the render crate maps it to its own `InvalidInput` with the same words. The wording of the render binding's contact error changed with it; no caller in the repository matches on the old text.
- **A leaf rides the limb that bears it; a floret the nearest.** The pipeline already knows which run carries each leaf (`MotionHierarchy::foliage_limbs`), so a leaf's limb is its twig's limb exactly, and leaf and twig cannot part. Florets have no such table, so they take the solver's own nearest-limb map, the one the reference renderer uses for both. A floret's seat is its own position; the reference renderer seats a whole inflorescence.
- **One solver per engine, tied to the build's revision.** The solver holds references into nothing, but its limb ids index one build's buffers. Checking the revision at every call makes a stale handle a named error instead of another tree's motion. A pool of solvers inside one engine would need its own lifetime rules; a second engine already gives a second tree.
- **The clock and the wind row mirror the reference renderer.** `advance(timeSeconds)` is `Renderer::set_wind_time`: absolute time, steps of at most a tenth of a second, calm snapping to rest unless a contact moves the limbs. `setWind(strength, direction = 45, gust = 0.35)` takes the scene row's ranges and defaults. A `step(dt)` was not added; nothing asked for it.
- **The pose is the interface.** Twenty floats a limb are the reference shaders' `LimbPose`, so `deformPoint` in TypeScript, `LimbPose::deform` in Rust, `eval_limb` in WGSL and the adapter's GLSL are one cantilever in four places, each held to another by a test: Rust against the WGSL's arithmetic (`wind::tests`), TypeScript against a pushed limb's continuity (`motion.test.ts`), and the GLSL against TypeScript on a GPU (`npm run test:three`).
- **Instancing is undone in the shader.** Three.js applies `instanceMatrix` after the chunks a hook can reach, so the adapter writes a placement's move and turn in the element's own space (`m^-1` is the transpose over the scale squared, the placements being rotations with one scale).
- **A tree at rest takes the still tree's path.** A `telperionMoving` uniform shuts the bend, so a moving tree at rest costs no texture upload and draws the still tree's pixels (measured, R6). A moving mesh is never frustum-culled, because a bend carries it out of its rest bounds.
- **Shadows (R7).** Three.js draws shadows with its own depth materials, which know no bend, so a swaying tree cast a frozen shadow. Each moving mesh now names a bent `MeshDepthMaterial` and `MeshDistanceMaterial`, one pair per tree.
- **`telperion.wasm` grows 53,737 bytes (5.71 %), above the 5 % share.** 941,131 to 994,868 bytes, under the 1,338,000 ceiling. The binding now reaches the curve tracer, the motion hierarchy and the solver, none of which it linked before; the growth is not broken down further. On the field page's growth path that is 279,235 to 297,303 Brotli bytes. `telperion.js` grows 83 bytes (2,461 to 2,544) and `core.js`, which has no budget, 5,327 (5,773 to 11,100). The PR's Decisions section names `telperion.wasm`, as the budget check requires.
- **A browser test of the shader, in CI.** No Node test can compile GLSL, and a bend that fails to compile draws a tree that never moves, silently. `npm run test:three` runs in the `bindings` job on Chromium's software WebGL 2; with no WebGL 2 context it fails as inconclusive.

## Evidence

`.flow/evidence/public-wind-and-contact-solver/RESULT.md`: the base hash comparison, the artifact sizes, each test run, the browser measurements with their frame, the live reference-renderer run, the gate and the review rounds.

## Friction

The entries are in `.flow/evidence/public-wind-and-contact-solver/FRICTION.md`, each with a proposed disposition for the host.

## Open Questions

- **Should motion stay in the main module at 5.7 % of its size, for consumers who never move a tree?** *(owner: owner)* The field page's growth path was already above the 250 KB Brotli mark on the base (279,235 bytes) and this adds 18,068. A separate motion module would keep the main one as it was and cost a second build of the tree for a consumer who wants both.
- **Which name does the adapter ship under, `telperion/three` or `telperion-three`?** *(owner: owner)* Both are described in `packages/three/README.md`; neither is built.

---

**Digest.** Inferred first: R6 (the GPU's bend is held to `deformPoint` in a browser test that CI runs) and R7 (shadows follow the pose). Thesis: the reference renderer's wind and contact solver moves into the core and out through the Wasm binding, so a package consumer moves a tree with the same poses the renderer draws, and `@telperion/three` draws them with stock materials. Criteria at a glance: R1 one solver in the core, bit-identical; R2 opt-in `motion` output, byte-identical without it; R3 `TreeMotion`; R4 stale handles refuse; R5 Three.js adapter; R6 GPU equals CPU; R7 shadows; R8 no publish, no raised ceiling; R9 gate, review, CI. Out: leaf flutter, `WebGPURenderer`, several moving trees per engine, publishing. Open, for the owner: whether 5.7 % on `telperion.wasm` belongs in the main module, and the adapter's published name.
