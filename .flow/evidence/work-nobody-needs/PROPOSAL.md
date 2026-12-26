# Work nobody needs: six pieces

27 Dec 2026. Recommendations, not approved scope. Proof and figures are in `AUDIT.md`. Each piece ships alone, and A, B, D, E and F touch no file in common. C changes a line or two in files of A, B and F, so it goes last.

| | piece | gain | owner needed |
|---|---|---|---|
| A | The forest gets only the wood it draws | about half the memory of a model, 7 to 10 % of its build | no |
| B | A curve carries drawing tables only when it is drawn | 7 to 12 % of a young wood mesh build, 3 to 6 % of a forest model; a third off tree builds in render tests | no |
| C | The module holds one sort | up to 147 KB, 32 KB as a download | no |
| D | The renderer's shaders carry only what they run | about 0.75 s of shader reading at the forest page's start, 61 KB as a download | no |
| E | A page downloads shaders for its own renderer | 9 to 12 KB as a download; 128 KB less installed | yes, for a public name |
| F | Sums and exports nobody reads | up to 0.7 % of an old tree, 2 % of a young one; 2 to 11 KB | yes, for the exports |

Suggested order: A, B, D, F, C, E.

## A. The forest gets only the wood it draws

**Goal.** A model for `ThreeForest` is built, held and copied without the wood its constructor throws away.

- **R1** A build can ask for the surface only where it is as thick as the steps' own `twigs.under`. The forest's documented call uses it. A plain `surface: true` is unchanged to the byte.
- **R2** What the forest draws is the same: limbs, twigs, bark, box. A forest given a whole surface still works.
- **R3** Spruce, oak and beech at 30: arrays handed to the page and peak memory before and after, against 61 to 32, 21 to 14 and 92 to 61 MiB here.
- **R4** `surface.bounds` stays the whole tree's.

**Files.** `core/src/pipeline.rs`, `core/src/pipeline/surface/rings.rs`, `telperion-wasm/src/generate.rs`, `src/browser/core.ts`, `packages/three/forest.ts`, `limbs.ts`, the READMEs. **Public:** one new value for `surface`; its name is open.

## B. A curve carries drawing tables only when it is drawn

**Goal.** Clusters and fillets are made for a renderer and for nobody else, and what only draws asks for a drawn tree.

- **R1** The 48 renderer files that never read `TreeMesh.wood` build with `mesh::drawn`, the headless film path too. This comes first.
- **R2** A build with no reader of clusters and fillets makes neither. Wood, leaves, motion, glTF and the C interface's answers are the same to the byte.
- **R3** The curve's box has a source of its own and is the same as today, so the steps are the same to the byte.
- **R4** Submitting a tree without them for drawing is refused by name, with a test.
- **R5** The twigs make no cover they do not read, and a run known to be thin is not walked.

**Files.** `core/src/pipeline/surface/curve.rs`, `pipeline/drawn.rs`, `pipeline/steps.rs`, `pipeline/steps/wood.rs`, `core/src/mesh.rs`, `render/src/submit.rs`, `render/tests`, `render/examples`. **Public:** `Curve.clusters` and `.fillets` are empty on such a build. **Trap:** a test that draws from `mesh::build` would show wood without its joints, which R4 must catch.

## C. The module holds one sort

**Goal.** The rule in `math.rs`, one kind of sort, holds everywhere.

- **R1** Sorts of short or rare lists go through one shared sort. Long, hot ones keep the standard one, each named with its cost.
- **R2** Trees are the same to the byte. Growth and steps cost at most 0.5 % more instructions.
- **R3** The module shrinks by at least 100 KB; the package check records it, and something stops a new copy. The mix R1 asks for was not measured, so 100 KB is a target, not a finding.

**Files.** `core/src/math.rs` and a line or two in 23 others, among them `rings.rs`, `steps/*` and `grow/engine.rs`. **Public:** none.

## D. The renderer's shaders carry only what they run

**Goal.** A shader module holds the functions its entry points reach, and the shipped text has no comments.

- **R1** No shipped module holds a function its entry points do not reach; a test says which, beside `every_shader_parses_and_validates`.
- **R2** Comments and indentation do not reach the renderer's Wasm; source files keep them.
- **R3** Pictures are the same to the pixel in the render tests.
- **R4** The landscape page's time to its first picture, before and after, in a browser with a real card. The 0.75 s here is reading alone, on a software adapter.

**Files.** `render/src/shaders.rs`, `render/src/shaders/common.wgsl`, `canopy.wgsl`, `render/src/shader_tests.rs`, perhaps a new `render/build.rs`. **Public:** none. **Choice for the host:** cutting with naga while building, as the npm shaders are, or splitting the shared front part by hand. The second needs no new step but reaches less.

## E. A page downloads shaders for its own renderer

**Goal.** A WebGL page gets GLSL, a WebGPU page gets its nodes, and the declarations repeat no shader.

- **R1** The generated constants are declared as `string`. This needs no decision and can ship first.
- **R2** Without `tsl`, no WGSL is downloaded. With it, trees look as before in both backends of `WebGPURenderer`.

**Files.** `telperion-materials/src/three.rs`, `packages/three/light.ts`, `light.webgpu.ts`, `surface.webgpu.ts`, `marks.ts`, `stalk.ts`, `vite.config.ts`, `package.json`. **For the owner:** R2 needs WebGPU callers to import from one more entry, so existing WebGPU pages change a line. For 9 to 12 KB of about 590, I recommend R1 now and R2 only with the next change to those calls.

## F. Sums and exports nobody reads

**Goal.** Growth does no bookkeeping for tests, and modules export what is called.

- **R1** The yearly conservation sums are compiled for tests alone; every test that reads them stays.
- **R2** `catalogue` and `preset` leave the package's module; the build script and the bindings test check the catalogue another way.
- **R3** Renderer exports with no caller go: `updateTreeMeshBytes`, `clearTerrain`, `clearTreeTrunkCarving`, `compactIfFragmented`, `memoryJson`, `setMaxHeroes`.

**Files.** `core/src/pipeline/grow/engine.rs`, `grow/arena.rs`, `telperion-wasm/src/lib.rs`, `scripts/build-wasm.mjs`, `tests/browser/bindings.mjs`, `render/src/web/forest.rs`, `web/forest/streaming.rs`, `web/forest/carving.rs`. **For the owner:** felling (`pickTree` and six more), `addTreeStreaming`, `advanceTreeCoarse` and `takeCrownJson` also have no caller in a page. Felling is asked for by an open spec, so I recommend keeping it. The raw module is a public file (`telperion/telperion.wasm`), so a page that loads it by itself could call `catalogue` or `preset`; no document tells it to.
