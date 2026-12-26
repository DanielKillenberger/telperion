# Work nobody needs: six pieces

27 Dec 2026. Recommendations, not approved scope. Proof and figures are in `AUDIT.md`. Each piece ships alone. A, B, D, E and F name no source file in common, except that A and E's second half both change the example `apps/three-forest/main.ts`. C changes a line or two in files of A, B and the rest, so it goes last.

| | piece | gain | owner needed |
|---|---|---|---|
| A | The forest gets only the wood it draws | a third to half of a model's arrays on the page; up to 7 to 10 % of its build | yes: scope |
| B | The package traces a curve without drawing tables | up to 3 to 6 % of a forest model and 9 % of a moving tree; another 1 % in the steps | no |
| C | The module holds one sort | up to 147 KB, 32 KB as a download | no |
| D | The renderer's shaders carry only what they run | about 0.75 s of shader reading at the forest page's start, 61 KB as a download | no |
| E | A page downloads shaders for its own renderer | 9 to 12 KB as a download; 128 KB less installed | for its second half |
| F | Tests pay for their own checks, and unused exports go | a third or more off tree builds in up to 42 test files; 0.4 to 2.3 % of growth-heavy builds; a few KB | no |

Suggested order: D, B, F, A, E's first half, C. D gains most for a visitor and touches nothing public.

## A. The forest gets only the wood it draws

**Goal.** A model for `ThreeForest` is built, held and copied without the wood its constructor throws away.

- **R1** A build can ask for the surface only where it is as thick as the steps' own `twigs.under`. The forest's documented call uses it. A plain `surface: true`, with or without steps, is unchanged to the byte.
- **R2** The cut is made after leaves are seated and the wood is shaded, by the corner test `limbsOf` uses today, so limbs, leaves, twigs and bark are the same to the byte. A forest given a whole surface still works.
- **R3** Spruce, oak and beech at 30: arrays handed to the page and peak memory before and after, against 61 to 32, 21 to 14 and 92 to 61 MiB here. The build's gain will be smaller than the 7 to 10 % measured, since that cut came earlier.
- **R4** `surface.bounds` stays the whole tree's, and motion's index matches the chunks that are left.

**Files.** `core/src/pipeline.rs`, `core/src/pipeline/surface/build.rs`, `telperion-wasm/src/generate.rs`, `src/browser/core.ts`, `packages/three/forest.ts`, `limbs.ts`, the READMEs, `apps/three-forest/main.ts`. **Public:** one new value for `surface`; its name is open. **For the owner:** on 25 Dec speed work was sent to the 1.0 entry and away from `telperion/forest`. I recommend this one all the same, because it deletes, and because `telperion/forest` stays for WebGL.

## B. The package traces a curve without drawing tables

**Goal.** Clusters and fillets are made for those who draw or cut wood from the curve, and not for steps and motion.

- **R1** A build says whether it wants them. `mesh` and `drawn` do, so Studio, the forest, the C interface, Unreal and glTF export are unchanged to the byte. The package's module does not.
- **R2** The wood's box has a source of its own, equal to today's with lobes and buttresses, so steps and wind are the same to the byte. What that box costs comes off the measured gain, so measure first and stop if less than 2 % of a forest model is left.
- **R3** The twigs make no cover they do not read, and the search for where a run thins is skipped when its widest ring is already below the limit.

**Files.** `core/src/pipeline/surface/curve.rs`, `pipeline/drawn.rs`, `pipeline/steps.rs`, `pipeline/steps/wood.rs`; the request's one new field is in `pipeline.rs`, a line beside A's. **Public:** none.

## C. The module holds one sort

**Goal.** The rule in `math.rs`, one kind of sort, holds everywhere.

- **R1** Sorts of short or rare lists go through one shared sort. Long, hot ones keep the standard one, each named with its cost.
- **R2** Where equal keys are possible and order reaches a result, the key is made complete first. Trees of every preset are then the same to the byte, or a change is shown to be rounding.
- **R3** Growth and steps cost at most 0.5 % more instructions, and the module shrinks by at least 100 KB. The mix R1 asks for was not measured, so 100 KB is a target, not a finding.

**Files.** `core/src/math.rs` and a line or two in 24 others, among them `surface/rings.rs`, `surface/shoulders.rs`, `steps/*` and `grow/storage.rs`. **Public:** none.

## D. The renderer's shaders carry only what they run

**Goal.** A shader module holds the functions its entry points reach, and the shipped text has no comments.

- **R1** No shipped module holds a function its entry points do not reach; a test says which, beside `every_shader_parses_and_validates`. Shared source files stay whole, since Unreal and the npm shaders are written from them.
- **R2** Comments and indentation do not reach the renderer's Wasm; source files keep them. Comments that code reads, `// End bark sample` and the line markers among them, are used first or replaced.
- **R3** Pictures are the same to the pixel in the render tests.
- **R4** The landscape page's time to its first picture, before and after, in a browser with a real card. The 0.75 s here is reading alone, on a software adapter.

**Files.** `render/src/shaders.rs`, `render/src/shaders/common.wgsl`, `canopy.wgsl`, `render/src/material_atlas/bark.rs`, `render/src/shader_tests.rs`, perhaps a new `render/build.rs`. **Public:** none. **Choice for the host:** cutting with naga while building, as the npm shaders are, or splitting the shared front part by hand. The second needs no new step but reaches less.

## E. A page downloads shaders for its own renderer

**Goal.** A WebGL page gets GLSL, a WebGPU page gets its nodes, and the declarations repeat no shader.

- **R1** The generated text constants are declared as `string`; `MARKS` keeps its list type. This needs no decision and can ship first.
- **R2** Without `tsl`, no WGSL is downloaded, the marks' part included. With it, trees, forests and steps look as before in both backends of `WebGPURenderer`.

**Files.** `telperion-materials/src/three.rs`, `packages/three/light.ts`, `light.webgpu.ts`, `surface.webgpu.ts`, `marks.ts`, `stalk.ts`, `vite.config.ts`, `package.json`, `apps/three-forest/main.ts`. **For the owner:** R2 needs WebGPU callers to import from one more entry, so existing WebGPU pages change a line. For 9 to 12 KB of about 590, I recommend R1 now and R2 only with the next change to those calls.

## F. Tests pay for their own checks, and unused exports go

**Goal.** Growth does no bookkeeping for tests, tests build only what they read, and modules export what is called.

- **R1** The yearly conservation sums are compiled for tests alone; every test that reads them stays.
- **R2** Renderer tests and examples that never read the wood mesh build with `mesh::drawn`, the headless film path too. At most 42 of 51 files; one that leans on the box keeps `mesh::build`. The gate's processor seconds before and after are stated.
- **R3** Renderer exports with no caller go: `updateTreeMeshBytes`, `clearTerrain`, `clearTreeTrunkCarving`, `compactIfFragmented`, `memoryJson`.
- **R4** `catalogue` and `preset` leave the package's module only if the build script and the test's checks of stable numbers and refused ones find another home; 2 KB as a download, so drop this when it costs more than a few lines.

**Files.** `core/src/pipeline/grow/engine.rs`, `grow/arena.rs`, `render/tests`, `render/examples`, `render/src/web/forest.rs`, `web/forest/streaming.rs`, `web/forest/carving.rs`, `telperion-wasm/src/lib.rs`, `scripts/build-wasm.mjs`, `tests/browser/bindings.mjs`. **Kept on purpose:** felling's exports, which the 1.0 entry asks for; `addTreeStreaming`, which the repository's rules name; `setMaxHeroes`, `advanceTreeCoarse` and `takeCrownJson`, which scripts or a test use.
