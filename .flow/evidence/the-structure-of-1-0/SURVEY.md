# The structure of Telperion before 1.0: what is there

26 Dec 2026, read at `7bec85e9a` (0.6.2 is on npm). Facts only; the target is `DESIGN.md`.

How a fact was checked is marked where it matters: **run** means run against the published 0.6.2 package, a script or a search; **read** means read in the code and not run. No repository build or test was run for this survey.

## 1. In one minute

- The heart is sound. One Rust core grows every tree, one pipeline shapes it, and everything else reads that. No second grower was found.
- The outside has grown by addition. The same tree is described in different ways in npm, C, Unreal, the Studio, the library and the MCP server.
- The largest fault is in saved trees: only the website knows how to open an old one. The published package refuses all four old library trees kept as test data, and fills a missing row differently from the website without saying so.
- The C interface passes 462 numbers by position. That list has changed its length 28 times since the interface was added on 14 Dec 2026, while the interface version stayed 1. Once it changed its meaning and kept its length.
- Inside the repository, the website's folders import each other in circles.

## 2. The map

Lines are source / tests.

| Part | What it is for | Depends on | Who uses it | Lines |
|---|---|---|---|---|
| `crates/telperion-core` | grower, pipeline, parameter table, presets, wind, colliders, blend | `libm`, `slotmap` (optional: rayon, serde) | every other crate | 77,152 / 42,393 |
| `crates/telperion-materials` | bark and leaf patterns, once as WGSL and once on the CPU; writes the three.js and Unreal copies | core | render, wasm, export, ffi | 9,388 |
| `crates/telperion-render` | our own WebGPU renderer, native and in the page | core, materials, a wgpu fork | the site, tune | 80,235 / 28,998 |
| `crates/telperion-wasm` | the core for npm | core, materials | `src/browser/core.ts` | 1,817 |
| `crates/telperion-ffi` | the C interface | core, materials | the Unreal plugin | 7,702 / 2,215 |
| `crates/telperion-export` | GLB files | core, materials | studio-export | 1,957 / 1,637 |
| `crates/telperion-studio-export` | the export worker's Wasm | core, export | Studio | 340 |
| `crates/telperion-tune` | moves a species by hand (`tune`) | core, render | people, the fitting skill, `scripts/studio-bridge.mjs` | 4,209 / 2,248 |
| `src/` | the npm package without three.js | nothing | everybody in TypeScript | 1,755, and 6,799 generated |
| `packages/three` | the npm package's three.js half | `telperion`, three (peer) | npm users | 2,212 / 1,259, and 873 generated |
| `packages/render` | private TypeScript shell over our renderer | `telperion` and its internals | the site | 2,693 / 2,134 |
| `apps/studio` | the Studio | the packages, gift, library, the MCP worker | visitors | 13,277 / 5,199 |
| `apps/gift`, `landscape`, `grove` | planted gifts, the valley, the grove | render; gift and landscape also library | visitors | 2,526 / 2,373 / 735 |
| `apps/field-probe`, `three-forest` | measuring pages, not on the site (`vite.site.config.ts:10-11`) | npm entries | developers | 72 / 138 |
| `library`, `functions` | the tree library's rules and web API | gift, render, `src/browser` | the site | 1,100 / 154 |
| `workers/mcp` | MCP server: passes calls to an open Studio tab | Studio, `src/browser` | AI clients | 1,547 |
| `plugins/unreal/Telperion` | Unreal 5.9 plugin, Linux | the C interface | games | 11,699 |

All eight crates say version 0.1.0, the package says 0.6.2, and the plugin's `.uplugin` says 0.1.0.

**Rust.** The arrows between crates are clean: core knows nobody, materials knows core, the rest stand on those. Two loose ends: `telperion-tune` includes two of core's example files by path (`crates/telperion-tune/src/measure.rs:11,13`), and a render test reads `apps/studio/scenarios.json` (`crates/telperion-render/src/environment/tests/scenarios.rs:11`).

**TypeScript.** The folders are not clean. Relative imports that leave their folder, `*.test.*` files left out (**run**, search):

| From | Into |
|---|---|
| `library` | `src/browser` (6), `apps/gift` (2), `packages/render` (1) |
| `apps/gift` | `library` (5), `apps/studio` (5) |
| `apps/studio` | `workers/mcp` (9), `library` (7), `apps/gift` (2), `scripts` (1) |
| `workers/mcp` | `src/browser` (4), `apps/studio` (3, two of them in the test helper `testing.ts`), `scripts` (1) |
| `apps/landscape` | `apps/gift` (2), `library` (1) |

So `library` and `gift`, `studio` and `gift`, and `studio` and the MCP worker import one another. These are circles between folders; whether any two modules load each other in a circle was not checked. Examples: `library/gifts.ts:13` reads `apps/gift/chnl/url`; `workers/mcp/src/tools.ts:5` reads `apps/studio/fit/camera`; `apps/studio/fit/mcp-tools.ts:9-10` reads `workers/mcp/src`.

## 3. The public surfaces

### npm, `telperion` 0.6.2

Eight entries (`package.json`, `exports`). Names listed from the published package (**run**).

| Entry | Gives |
|---|---|
| `telperion` | `TreeEngine`, `presetById`, `PRESETS`, six named presets, `TWO_TREES`, `TreeMotion`, `deformPoint`, `bakeMaps`, `initializeTreeCore`, decoding helpers |
| `telperion/presets` | the same presets again, without the engine |
| `telperion/field` | `growField`, `compileField`, `NO_LIMB` |
| `telperion/field/voxelize` | `voxelize`, `grid`, `coin`, `side`, `centre` |
| `telperion/sight` | `createSight`, `PlacedSight`, `SightForest`, `visibleThrough`, `Sight` |
| `telperion/three` | `buildThreeTree`, `buildThreeSteps`, `TelperionThreeTree` (one tree) |
| `telperion/forest` | `ThreeForest` (many trees) |
| `telperion/telperion.wasm` | the file, 1.7 MB |

### C, `crates/telperion-ffi/include/telperion.h`

77 functions, written by hand, 801 lines: growth sessions, meshes, materials, wind, damage. The plugin calls 72. No caller at all: `telperion_params_default`, `telperion_wind_reset`. Only tests or scripts: `telperion_preset_params`, `telperion_session_grow_to`, `telperion_session_build_mesh`. Nothing compares the header's structs with the Rust ones field by field.

### Unreal

An actor, a component and a subsystem for Blueprint. A tree is a preset id or a path to a JSON file, a seed, a first age and a last age. There is no forest actor.

### Rust

`telperion-core` has 20 public modules (`crates/telperion-core/src/lib.rs`). Four are named by no other crate: `capability`, `envelope`, `noise`, `ranges`; the first two are used by core's own tests. The crates are not on crates.io. The page that should tell a Rust or C user where to start, `docs/native-entry.md`, says there is no C interface and no Unreal plugin, and describes `pipeline::growth::begin`, which is private. The real door is `mesh::GrowthSession` (`crates/telperion-core/src/mesh.rs:171`).

### MCP server

20 tools (`workers/mcp/src/protocol.ts:19-24`). It grows nothing itself: it passes calls to an open Studio tab. A tree there is an id, an age, a seed and a list of changed rows by path.

### Files and links

| Where | Holds | Which version it is |
|---|---|---|
| a family (JSON) | the rows, seed and age among them | not said |
| library record | family, seed and age (both twice), names, sources | core version and parameter hash; neither is read when opening |
| gift | family, seed, age, carving | not said |
| Studio's Fit download, `tune` export | family, seed, age, sources | `schema_revision: 1` |
| `tune`'s "Look" | preset, family, changes | `schema_version: 1` |
| links | id, seed, age, changed rows | not said; old names still read |

`CORE_VERSION` has always been `"0.1.0"` (`src/browser/parameters.generated.ts:1485`), so it tells nothing.

## 4. One idea, several shapes

| Idea | npm | C | Unreal | Site and MCP |
|---|---|---|---|---|
| **Parameters** | nested object by name, 64-bit | 462 32-bit numbers by position (`telperion.h:404-460`) | the same array (`SetParameters`, `GetCurrentParameters`), or a JSON file | rows by path |
| **Reading a JSON tree** | bare family only (**run**) | bare, or inside `family` or `family_json` (`crates/telperion-ffi/src/params.rs:102`) | as C | through `library/hydrate.ts` first |
| **An unknown row** | "unknown family parameter", without the name (**run**) | names the row | as C | names the row |
| **Seed** | inside the family, `skeleton.seed` | an argument that overrides | a property, 42 by default; negative means "take the file's" | an argument, and inside |
| **Age** | inside, `family.age`, whole years | a last age at the start, rounded, at least 1 (npm refuses a fraction and 0); then years stepped | two properties | an argument, and inside |
| **Wood** | `surface` in the output, `wood` in steps | `wood` | `wood` | both |
| **Flowers and fruit** | `organ` in the output; in a step `flowers` is the vertex they start at; the three.js child is named `flowers` | `organ` | `organ` | bloom |
| **Steps of detail** | coarse to fine, `error` in metres | fine to coarse, `error_m`, `deviation_m`; no step of a whole tree | as C | as npm |
| **Wind** | degrees; strength and gust 0 to 1, others refused | radians; no upper limit | degrees; strength to 2 | degrees |
| **Placement** | `Matrix4` in the forest; position, quaternion, scale in sight | none | the actor's transform | x, z, yaw |
| **Walls, cuts, neighbours** | none | walls and cuts | walls and cuts | walls and cuts (`packages/render/environment.ts`), neighbours in the landscape |
| **Blend of species** | none | two families (`telperion_params_blend`) | two presets | the Studio's own rule, up to three families |
| **Errors** | `Error`, `RangeError` or `TypeError` with a sentence; the core's own code is dropped (`src/browser/core.ts:239`) | five codes and a sentence | true or false, and the log | a code and a sentence |

Notes:

- **32-bit against 64-bit** (**run**, npm's core with its rows rounded to 32 bits, seed and bloom rows left alone; three species at 12 and 30 years, two at 45): other bytes, the same number of segments, the same height to the millimetre. A tree from C is close to npm's and not the same tree.
- **The crown summary** in C has Z up while the walls beside it have Y up. Only `docs/unreal-plugin.md:125` says so.
- **The default species** `european-beech` is written three times (`packages/render/params.ts:43`, `apps/studio/router.ts:16`, `library/gift-rows.ts:18`).

## 5. Old saved trees: the largest finding

There are several readers with different policies.

- The site's `library/hydrate.ts` (203 lines) removes rows that no longer exist and gives rows added later a value that leaves the old tree as it was. It refuses by name the three old fluting rows it cannot translate.
- The core (`crates/telperion-core/src/params.rs:97`), and so npm, C and Unreal, refuses every removed row and fills a missing one from the neutral preset. For somebody who states only a few rows that is the intended meaning, and a C test holds it (`crates/telperion-ffi/src/tests.rs:1545`). For a saved tree it is wrong, and nothing tells the two apart.
- C adds its own checks: envelopes, unknown fields, a seed or age that contradicts the family (`crates/telperion-ffi/src/params.rs:161-202`).
- `tune` refuses any left-out row, because it resumes its own work and does not open old trees (`crates/telperion-tune/src/fit.rs:30`).

What that does (**run**, package 0.6.2):

1. All four old library trees kept as test data are refused by the package (`/canopy/divergence is retired…`). All four open after the site's reader.
2. A 12-year cherry without the five flowering calendar rows and the two leaf variation rows, as saved before they existed: 3,244 leaves and no flowers from the package, 3,244 leaves and 13,245 flowers through the site's reader. No message. (The case was made for this survey from the shipped cherry.)
3. The site's reader knows the earlier value of 72 rows. For two of them, leaf colour and leaf shape variation, the core fills in something else (0.64 and 0.83 instead of 0).

PR #365 (the texts of 1.0) asks users to copy a 40-line converter into their own code. The reasons for removed rows are written in three places: `crates/telperion-core/src/catalogue.rs:31`, `library/hydrate.ts`, `library/schema.ts`.

A bare family carries no number, so a package cannot say "this comes from a newer Telperion". The Fit download and `tune`'s export already have one, `schema_revision: 1`; it has not changed while the rows did.

A tree kept in the browser or in a link is something else: a species and the rows that differ from it (`apps/studio/trees.ts:22`). It follows the species as we improve it. One removed row in such a link makes the Studio drop all the other changes too, with a warning (`apps/studio/router.ts:262-272`).

The site's reader also runs on the server: a gift's stored family is opened there both to show it and to apply the holder's next change to it (`library/gifts.ts:77,166-189`). The client may not send a whole family, so this cannot move to the page. Four scripts use it or the shared engine too: `scripts/library-check.mjs`, `scripts/tree-check/card.mjs`, `scripts/mcp-seed-library.mjs`, `scripts/gift-card.mjs`.

## 6. The C list of numbers

`TELPERION_ABI_VERSION` is 1. The list's length changed 28 times on the main line since 14 Dec 2026, between 401 and 476 (**run**, from the history of `crates/telperion-core/src/catalogue/tests.rs`). The header still says 463 (`telperion.h:404`). The length is checked, and each value against its own bounds; nothing says which list it is. That has already gone wrong once: `863421d26` of 23 Dec 2026 and today both have 462 rows and version 1, but the older one holds `/canopy/divergence` and today's holds `/bloom/stalkBranching` instead (**run**). Every number between those two places would be read as its neighbour. An Unreal project that kept such an array has no way to know. The plugin logs a wrong interface version and goes on (`TelperionRuntimeModule.cpp:52-57`).

## 7. Wind turns with the tree

`TelperionTreeComponent.cpp:942-960` hands the world's wind direction to each tree's solver as it is. The solver works in the tree's own frame (`crates/telperion-core/src/wind.rs:756`), and no turn by the actor's yaw was found. Our own renderer does turn it (`crates/telperion-render/src/forest/placement.rs:157`). So two Unreal trees placed at different angles should bend to different sides in one wind. **Read, not run.** *Wrong for Unreal (run on 27 Dec 2026): the plugin tells the solver how the tree is turned (`UpdateBodyMotion`), and the solver turns the wind by it (`wind.rs`, `substep`). Turned trees bend to one side.* A three.js tree inside a turned group reads the same way (`packages/three/three.ts:69`); its comments say "in its own space" for contacts and not for wind.

## 8. The same work twice

- The old-tree reader (section 5).
- Blending: `apps/studio/tree-space.ts:59-85` and `crates/telperion-core/src/blend.rs`. The open spec `the-studio-blends-trees-by-the-core-s-rule` removes the first.
- Applying changed rows to a family: `apps/studio/router.ts:204` and `apps/studio/trees.ts:43` are the same work. `apps/studio/fit/tools.ts:75`, `library/gift-rows.ts:83` and `packages/render/look.ts:55` look alike and have rules of their own.
- `packContacts` in `packages/render/contact.ts` (used by the page renderer) and, with checks, in `src/browser/motion.ts`.
- The page's stage: `packages/render/rust-stage.ts` and a second one in `apps/gift/gift-stage.ts:39`.
- Bark and leaf patterns on the CPU and on the card; choosing a step in three.js, in our renderer and in Unreal; small maths helpers. `DESIGN.md` says why these stay.

## 9. Exports nobody should need, and things missing

- `initializeTreeCore` calls itself a harness convenience and is exported from the main entry.
- `coin` and `side` are helpers of `voxelize` and `grid`. `centre` is documented for users (`docs/field-package.md:93`).
- The types `MapInputs` and `Stalks` are reached from `TreeOutput` and exported nowhere. `FieldAnswer`, `FieldGrid` and `Grid` are exported by `telperion/field` only.
- To share one compiled core between workers, `TreeEngine.create` points to `compileField` in `telperion/field` (`src/browser/core.ts:223`).
- `growField(family, n)` is `engine.build(family, { field: { n } }).field`, with loading and releasing the engine around it.
- npm has no blend at all, though goal R10 of `telperion-1-0` wants the tree space open to a game through the package.
- Our renderer's page module exports 14 functions that no TypeScript or JavaScript file outside `.flow/` names, tests included (**run**, search); at least one kept live check under `.flow/evidence/` calls some of them: `setMaxHeroes`, `clearTerrain`, `memoryJson`, `addTreeStreaming`, `updateTreeMeshBytes`, `compactIfFragmented`, `clearTreeTrunkCarving`, `pickTree`, `terrainHeightAt`, `stepFelling`, `clearFallenLogs`, `setTreeStumpOnly`, `fellingContactsJson`, `fellingStatesJson`. The Rust methods behind them may still have native callers.

## 10. What nobody reads

- `experiments/` holds 376 tracked files, 108 MB. 367 of them are `fn9-iterations`, old pictures and runs. `tests/migration/README.md:168` links to them; no code reads them. The README points at `experiments/rust-surface-benchmark`.
- 16 example programs, 3,405 lines, are named nowhere but in their own file, the changelog and `.flow/` (**run**, search): core `generation_stages`, `limb_girth`, `node_budget`, `push_reach`, `radii_sweep`; render `bark_close`, `bark_score`, `environment_scenarios`, `forest_flythrough`, `forest_thousand`, `frond_probe`, `generation_digest`, `leaf_share`, `prefix_lod_verify`, `push_frames`, `r2b_parity`. That does not make them useless: the open spec `continuous-shadow-and-valley-proof` measures with `forest_flythrough`.
- `docs/pipeline.md` and `docs/native-entry.md` describe parts that are gone (`telperion-space`, `balance_one`, the public growth module). So does `docs/tree-space.md:54`. `AGENTS.md:3` and a keyword in `package.json` still say space colonization.
- The Unreal zip script refuses unequal versions (`scripts/ue-release-zip.sh:36-38`), and they are unequal today, so it would stop (**read**). No CI check notices earlier.

## 11. A newcomer's walk

**One tree in three.js.** README, first example: `TreeEngine` and `presetById` from `telperion`, `buildThreeTree` from `telperion/three`. Wrong turns: `family.seed = 7` gives "unknown family parameter" without saying which (**run**); an age of 8.5 is refused (**run**); editing the constant `TELPERION` changes it for the whole program, which is why the README copies it first; the wood is called `surface`.

**A forest in three.js.** `ThreeForest` from `telperion/forest`, while one tree sits in `telperion/three`. Trees are planted by `Matrix4`; there is no wind; models are fixed at the start.

**Own instancing.** `steps: true`, then `buildThreeSteps` from `telperion/three`. The guide is `packages/three/README.md`, which is not in the npm package. Without three.js one uses the word layouts and helpers of the main entry.

**Line of sight without drawing.** `createSight` from `telperion/sight`, from an output built with its structure, leaves and flowers. With a forest, the README's example takes each matrix apart into position, turn and scale by hand, because the two entries describe a place differently.

**Unreal.** Build from source, or a zip that is not published yet. Put the actor in the level; nothing shows before Play; every tree has seed 42, so ten trees are ten copies. A JSON tree must be packaged by hand. Changing the species during play needs `SetPreset`, not the property.

One README example is run by a test, the line of sight one (`packages/three/sight.test.ts:12-32`). A small consumer of every entry is compiled against the packed package (`scripts/test-tarball.mjs:36-56`), but it is not the README's code.

## 12. Already held by structure

Worth keeping and copying: the pipeline's private stages; the parameter table that writes `docs/parameters.md`, the TypeScript types and the presets, with a check; size ceilings on shipped files; a consumer compiled from the packed package.

## 13. What this survey did not do

Unreal was not started, no build or suite was run, no card was used. Whether anybody outside uses the C interface directly is unknown. How far the single-tree and forest shaders overlap was judged by name only. The Unreal wind finding was not seen in motion.

Corrected on 26 Dec 2026 after the design review (`DESIGN.md`, last part).
