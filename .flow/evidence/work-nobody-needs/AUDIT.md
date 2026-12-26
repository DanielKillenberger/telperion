# Work nobody needs: audit

27 Dec 2026. The owner asked on 26 Dec 2026: "check for things that can be deleted that would improve performance so things that we do unnecessarily to make sure that we run to at least what we currently know maximum efficiency with the current structure." This is measurement and proposal. No product code changed. `PROPOSAL.md` groups the deletions.

Measured on `0ca6ac7de`, the head of `lighting-the-forest-s-leaves-takes-half-the-card-s-time`; every `file:line` is of that commit. Each deletion was made in a throwaway build and taken out again.

**How to read the figures.** The desk was busy (load about 28), so wall and processor seconds swing by 15 %. Rankings therefore use the processor's count of instructions, which repeats to 0.1 %. Cycles from alternating pairs stand beside it where they say something. An instruction is not a fixed time: where the two disagree, both are given. "Same" means positions, leaves, wood and steps have the same hash as before.

## Where time and memory go

**One tree, native, one thread, seed 1.** Milliseconds, and peak MiB with the wood mesh.

| tree, age | growth | tracing the wood | wood mesh | placing leaves | whole | peak |
|---|---|---|---|---|---|---|
| oak 30 | 30 | 47 | 16 | 16 | 111 | 36 |
| oak 80 | 523 | 413 | 87 | 79 | 1,108 | 346 |
| oak 150 | 4,684 | 1,434 | 338 | 367 | 6,852 | 1,098 |
| spruce 30 | 213 | 201 | 36 | 32 | 532 | 136 |
| spruce 80 | 3,860 | 1,117 | 180 | 153 | 5,373 | 796 |
| spruce 150 | 13,977 | 2,221 | 291 | 199 | 16,746 | 1,520 |
| beech 30 | 112 | 123 | 21 | 28 | 289 | 135 |
| beech 80 | 276 | 128 | 26 | 36 | 472 | 182 |
| beech 150 | 446 | 122 | 20 | 27 | 620 | 136 |

At 80 years, for spruce, oak and beech, the annual growth step takes 61, 34 and 40 % of a drawn build, and the solver's trials another 25, 9 and 6. Tracing takes 17, 32 and 26 %. The shares come from a sampling profile, and callers and callees overlap, so they do not add up.

**One model for the three.js forest**, 30 years, `{ surface, foliage, steps: { finest: 0.07 } }`. Native, serial: spruce 1,364 ms, oak 415, beech 1,888. The steps of detail are 78 to 90 % of it. In Wasm (Node, a fresh engine a build, median of 5):

| | build | of it copying out | making the forest | arrays handed to the page | of it wood | Wasm memory |
|---|---|---|---|---|---|---|
| spruce | 3,899 ms | 60 | 431 ms | 60.9 MiB | 32.7 | 131 |
| oak | 846 | 24 | 81 | 21.4 | 8.7 | 39 |
| beech | 5,695 | 125 | 581 | 91.9 | 33.0 | 170 |

**The package.** `telperion.wasm` is 1,718,072 bytes, 535,911 with brotli: 35 % more than the 1,273,894 recorded on 23 Dec. The four shader scripts for three.js are 185 KB together, 50 KB with brotli. The tarball is 919,583 bytes. The module compiles in 7.4 ms in Node and an engine is ready in 8.1, so the download is the start, not the compiling.

**The forest of 1,000 trees**, RTX 3080, 2560x1440, turning, from that branch's `RESULT.md`; not measured again here. The whole picture is 15.5 to 16.7 ms from above and 26.0 to 28.7 on the ground. On the ground in ms: lit pass 20.1, shadow 2.3, ground and wood 2.0, choosing and recording leaves 1.5. Card memory is about 2.1 GB (`the-forest-does-no-work-twice-while-nothing-changed`). The browser held 6,349 MiB, of which 3,327 are the workers' growth sessions; `a-tree-that-stands-costs-its-worker-no-growth-memory` owns that.

## The ten best

| | what goes | gain, measured | changes the picture or the tree | risk | effort |
|---|---|---|---|---|---|
| 1 | Thin wood built for the three.js forest, which drops it | build −7 to −10 % instructions; peak of the native spruce build 162 to 81 MB; arrays handed to the page 61 to 32, 21 to 14 and 92 to 61 MiB; copying out 60 to 21 ms | no | low | small |
| 2 | Clusters and fillets for builds nobody draws from the curve | −7 to −12 % of a 30-year wood mesh build, −6 to −7 % at 80; −3 to −6 % of a forest model; peak −4 to −33 MB at 80 | wood mesh same; steps move unless the wood's box is worked out alike | medium: see 3 | small |
| 3 | The processor's wood mesh in tests and tools that only draw | −33 to −46 % of the build's instructions, peak a third (oak 33 to 12 MB, spruce 110 to 39) | box differs by about 0.00002 m | low | small |
| 4 | Some 30 copies of the standard sort in the module | module −147,025 bytes (−8.6 %), −32,171 with brotli (−6.0 %) | same | low; +0.6 to +2.3 % instructions if the hot sorts change too | medium |
| 5 | Shader text no pipeline uses, and its comments | making the forest page's shader modules in Chromium 1.3 to 0.55 s; comments alone −270,697 bytes of the renderer's module, −60,675 with brotli (−5.2 %) | no | low | medium |
| 6 | WGSL sent to WebGL pages | up to −75 KB, −11.8 KB with brotli | no | medium: touches a public call | medium |
| 7 | Shader text repeated in the type declarations | tarball −47,429 bytes (−5.2 %), unpacked −128 KB | no | none found | tiny |
| 8 | Yearly sums that only tests read | −0.4 to −0.7 % of a tree of 80 drawn, −1.6 % with its wood mesh; −2.3 % of a spruce of 30 | same | low | tiny |
| 9 | Two wastes in the steps: an unread cover, and walking runs known to be thin | −0.6 to −1.1 % of a forest model | same | low | tiny |
| 10 | Exports nobody calls | renderer −39,867 bytes (−9,259 brotli) and −10 KB of glue; package module −5,854 bytes (−2,055 brotli) | no | needs a word, see below | small |

Taken together in one forest model, 1, 2, 9 and the double sampling below save 17.0, 14.1 and 10.7 % of the instructions and 12, 22 and 13 % of the cycles, for spruce, oak and beech. In Wasm, build and forest together went from 4,397 to 3,092 ms, 941 to 838 and 6,280 to 5,040. Those are medians of five on a busy desk.

## The proofs

### 1. Thin wood for the three.js forest

`ThreeForest` keeps, through `limbsOf`, the triangles at least `twigs.under` in radius (10 mm at `finest` 0.07) and nothing else of the surface (`packages/three/forest.ts:168`, `limbs.ts:18`). The rest was meshed, given light, bark ages and charts, and copied to the page first. Triangles: spruce 1,563,126 to 201,536, oak 484,008 to 69,318, beech 1,704,394 to 87,126. The page keeps the arrays as long as it keeps `output`.

- `telperion/sight` reads `structure`, not `surface`. `buildThreeTree` on its own needs the whole surface and keeps it. The forest's own test reads `surface.bounds`, which must stay the whole tree's.
- The throwaway left out whole runs by their widest ring, so it also left out thin roots that `limbsOf` would keep in part. The gain is slightly overstated.
- Names: one new value a caller may ask for. `limbsOf` can go once no forest is given a whole surface.

### 2. Clusters and fillets

Every traced curve gets a box and an index per stretch (`surface/curve.rs:344`) and contact tables where wood meets wood (`curve.rs:358`).

- Read by: Studio (`render/src/curve.rs:82`, `:178`, `:226`; `curve/static_wood.rs:178`), the forest (`forest/wire.rs:394`, `:503`; `forest/arena.rs:101`; `curve_arena/pack.rs:350`, `:456`), and `Curve::bounds`.
- Not read by: the wood mesh, the steps, the motion rig, glTF export, the C interface and Unreal (no use of a curve in `telperion-ffi`, `telperion-export` or `telperion-wasm`), or the Studio export.
- `Curve::bounds` is read by `steps.rs:214` and `mesh.rs:517`, so the box needs another source. The throwaway took it from ring centres and radii; the steps' hash changed for that reason, the wood mesh's did not.
- Instructions: forest model spruce −5.6, oak −4.1, beech −2.7 %. Wood mesh at 30 years −9.1, −12.0 and −6.8 %; at 80 spruce −5.6 and oak −7.3 %.
- A tree drawn from its curve needs them. There the two cost 13 to 22 % of the build at 30 years and 8 to 12 % at 80. The forest's far wood reads only runs of at least 14 and 85 mm, so part of that is waste too; how much was not measured.

### 3. A wood mesh for tests and tools that draw

The renderer draws from the curve and never reads `TreeMesh.wood`; `mesh::drawn` exists for that (fn-351). 51 files of the renderer still call `mesh::build`, and 48 of them never read `wood`. Two calls are in the headless program's film path (`examples/headless.rs:190`, `:235`), whose still path was already moved. Everything else is tests and examples, so this speeds the gate and films, not the product. The gate itself was not timed. It must come before 2, or those files draw a tree without clusters.

### 4. One sort

The module holds 192,666 bytes of code for the standard library's sorts, a copy for each type sorted. `math.rs:115` already states the rule ("each kind of sort is six kilobytes more in the browser's module") and `ranked` follows it; some 30 other calls in 23 files do not. The throwaway sent them all to one merge over numbered places, and every tree and mesh that was hashed stayed the same. Keeping the standard sort where lists are long and hot (`foliage/prefix.rs:130`, `ranked`) should give the lost speed back for part of the bytes; that mix was not measured.

### 5. Shader text

Each lit module is the same front part plus its own stages (`shaders.rs:49`, `lit`). A check of every module by naga: 7.1 MB of text in 49 modules, of which 2.1 MB are functions no entry point reaches. The module that marches sunlight carries 140 such functions, the sky 179, the leaf record 186. The npm package's shaders are already cut to what is used and shortened (`telperion-materials/src/three.rs`); the renderer's are not.

- With dead functions and comments out, every module still compiled in Chromium. All 38 ordinary modules: 2.4 to 4.2 s before, 1.4 to 2.4 after. Those the forest page may use: 1.13 to 1.57 s before, 0.48 to 0.77 after, six rounds each in turn.
- That browser had a software adapter. Reading a module is processor work, so the saving should carry over, but neither a pipeline's own compile nor the page's first picture was measured.
- The size figure is for comments and indentation only. Cutting unused functions saves little of the module's size, since the front part is stored once.
- No picture can change: what is cut never runs. Markers that end a line (`// PEEL`, `// FRUIT`, `// BURL`, `// INSPECT`) must stay until they were read.

### 6. WGSL on WebGL pages

`three-bark.js`, `three-light.js`, `three-marks.js` and `three-stalk.js` hold each shader twice, in GLSL and in WGSL. Only `WebGPURenderer` reads WGSL (`surface.webgpu.ts:31`, `light.webgpu.ts:27`, `stalk.ts:65`), and only a caller that passes `tsl` reaches it. Without WGSL the four are 109,534 bytes instead of 184,815, and 38,088 instead of 49,860 with brotli. The marks and stalks load only for trees that have them, so a plain tree saves 9.4 KB with brotli. `buildThreeTree` is synchronous, so the WGSL half cannot simply load later: the page would import it beside `three/tsl`.

### 7. Type declarations

`dist/three/*.generated.d.ts` declare each shader constant as a literal type, so its whole text is there again. No public entry exports those constants. Giving them the type `string` where they are written (`telperion-materials/src/three.rs`) takes 128 KB out of the installed package. It changes no page's download.

### 8. Sums only tests read

`compute_arena_stocks` walks the whole tree each year (`grow/engine.rs:751`, also `:313`, `:414`, `:597`) to fill `max_eps_flow` and `max_eps_stock`. Outside `engine.rs` only the grower's own tests read them, and `self.stocks` has no other use. They guard that growth creates no wood from nothing, so the tests must keep them: compiled for tests alone. The throwaway skipped only the walk at `:751`.

### 9. The steps

- The gathered twigs build a second cover, seen from above, that only leaf crowns read; twigs have none (`steps.rs:226`). −0.3 to −0.4 %.
- `thick` walks a run's points from its tip to find where it is thinner than a limit, though the run stores its widest radius (`steps/wood.rs:71`). −0.3 to −0.7 %.

### 10. Exports nobody calls

- **Renderer module:** `addTreeStreaming`, `updateTreeMeshBytes`, `clearTerrain`, `clearTreeTrunkCarving`, `compactIfFragmented`, `memoryJson`, `setMaxHeroes`; for felling `pickTree`, `terrainHeightAt`, `stepFelling`, `clearFallenLogs`, `setTreeStumpOnly`, `fellingContactsJson`, `fellingStatesJson`; and `advanceTreeCoarse`, `takeCrownJson`, which one unit test names. No app, package or script calls them; some old evidence scripts do.
- The repository's rule names `add_tree_streaming` as the path to test, and felling was finished on purpose with "No page calls the API yet". `our-renderer-draws-unique-trees-inside-a-three-js-game` asks for felling. So those should stay, and the figure is an upper bound.
- **Package module:** `catalogue` is called by `scripts/build-wasm.mjs:21` and `tests/browser/bindings.mjs:232`, `preset` by that test alone. The TypeScript entry uses neither.

## Not in the ten

| what | figure | why not |
|---|---|---|
| Each run of wood is sampled twice, to rank it and to draw it (`surface/rings.rs`, `widths` and `sweep`) | −2.2 to −2.6 % at 80 | keeping the first samples cost 34 MB more at the peak of a spruce of 80 (258 to 292). That is a cache, not a deletion |
| The solver tries 8 times where 4 may do (`grow/solver.rs`) | spruce of 80 −19.2 % (cycles −23), beech −10.1, oak −8.4 | changes the tree. A question of accuracy for the owner's eye, not a deletion |

## Suspicions that turned out false

- **Dead wood kept in the grower.** Clearing it at 5 % dead instead of 25 % gained nothing.
- **Lists that grow by doubling.** Making room at once gained nothing.
- **Felling costs every tree.** Each forest pass asks whether a tree is cut. With that answer fixed to "no", the 8-tree grove at 1920x1080 took the same: 1.391, 1.392 and 1.403 ms with it, 1.387, 1.388 and 1.408 without, in turn on the shared card.
- **The forest repeats itself every picture.** A standing camera already reuses the far shadow, the tessellated wood and the leaf choice. Tables are uploaded only when a row changed. The sunlit air is skipped without fog (`hdr/veil.rs`), and the wind grid sleeps in calm.
- **Studio builds a mesh to draw a curve.** It uses `mesh::drawn`, as the landscape does.
- **The wind rig is costly.** It does not show in a profile.
- **Hiding covered leaves, and a finer conifer step.** Already tried on the lighting branch; neither pays.
- **Heavy dependencies for one small use.** `slotmap`, `libm`, `futures-channel` and `serde_json` each do a job; `serde_json` is 40 KB of the package's module and reads every family.

## Tidying, without a measured gain

- Some twenty shader functions no renderer module reaches at all, such as `bark_noise`, `bark_frame`, `leaf_environment` and `occluded_ambient`. Check the Unreal export of the shared material maths first.
- The fourth value of `barkChart` is the same for every vertex: 2 bytes each. It is public.
- `committed_external` is cloned twice a year in `grow/engine.rs`.
- The twigs rebuild the tree summary the steps had just built (about 2 % of a forest model by the profile, not proven by a deletion).
- Formatting numbers for refusal messages is part of 42 KB in the module; taking it out would make the messages worse.

## What was not done

- No quiet card was asked for: no candidate's gain rests on card time. The one card run was short and shared.
- The forest of 1,000 trees was not run; its figures are from the evidence named above.
- `bench:game`, the gate and the test suites were not run, since no product code changed.
- The renderer was read for work repeated or unread in its frame, tables, passes and shader modules. Its vertex formats were not each checked, field by field, against every shader.

## Second reading

Pending.
