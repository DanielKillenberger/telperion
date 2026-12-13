# public-wind-and-contact-solver: result

Measured on 13 Dec 2026 on the owner's desk, base `bd4f37652`. "Measured" means the command ran and its output was read; "inferred" means read from source.

## R1: the solver moved, bit for bit (measured)

A throwaway test (`zz_base_pose_hash`, not kept) grew the Oregon white oak to age 20, ran 420 steps of lagged wind at strength 0.75 and then calm, held one contact from step 60 to step 300, and hashed every `LimbPose`, the lazy foliage and floret maps and `run_to_limb`.

| Where the solver lives | Hash | Limbs |
|---|---|---|
| `crates/telperion-render/src/wind.rs` at `bd4f37652` | `49a64dc9f158c8db` | 384 |
| `crates/telperion-core/src/wind.rs` at `ddb5ee394` | `49a64dc9f158c8db` | 384 |

`crates/telperion-render/src/wind.rs` now holds the GPU wrapper and one `pub use`. The solver's tests moved with it and all pass in the core; the render crate's own wind and contact tests pass unchanged (see Checks).

## R2: a build without `motion` is the build it was (measured)

`npm run build` on the base (a detached worktree with its own `target/`) and on the branch, then the same three presets built by each `dist/` with `{ surface, foliage, structure, field: { n: 24 } }`: SHA-256 over every buffer and the diagnostics less their timings.

| Preset (age at most 20) | Bytes hashed | Base | Branch |
|---|---|---|---|
| oregon-white-oak | 1,593,400 | `df5dae07056bfe5e` | `df5dae07056bfe5e` |
| norway-spruce | 5,457,952 | `b844b30b1cc87fad` | `b844b30b1cc87fad` |
| telperion | 4,149,848 | `59ba83836ae1399c` | `59ba83836ae1399c` |

The output's keys are the same on both. `src/browser/motion.test.ts` and `crates/telperion-wasm/src/motion/tests.rs` also hold that asking for motion changes no other buffer of the same build.

## R8: artifact sizes (measured)

| Artifact | Base | Branch | Change | Ceiling |
|---|---|---|---|---|
| `dist/telperion.wasm` | 941,131 | 994,977 | +53,846 (+5.72 %) | 1,338,000 |
| `dist/telperion.js` | 2,461 | 2,544 | +83 (+3.37 %) | 200,000 |
| `dist/core.js` (no budget) | 5,773 | 11,753 | +5,980 | none |
| `dist/presets.js` | 88,556 | 88,556 | 0 | 200,000 |
| `dist/field.js` | 1,269 | 1,269 | 0 | 16,000 |
| `dist/voxelize.js` | 4,573 | 4,573 | 0 | 16,000 |
| `dist/three.js` (new entry, `telperion/three`) | none | 12,538 | new | 16,000, new |
| field page growth path, Brotli | 279,235 | 297,345 | +18,110 | printed, not enforced |

The branch column is the build at the reviewed head `d451ed86a` merged with master (`4411ae16d`); before the review's fixes it was 994,868 bytes (+53,737). No existing ceiling is raised. `dist/three.js` imports `three` and `telperion` by name and nothing else (held by `npm run test:dist`), and adding the entry changed no other artifact by a byte: the five entries, `core.js` and the Wasm measure the same before and after it. `telperion.wasm` is above the 5 % per-PR share, so the PR's Decisions section names it; CI's size check then passes it as declared. The growth was not broken down by function: the shipped module carries no name section.

## R8: `telperion/three` as a consumer gets it (measured)

`npm pack` of the build, installed into an empty project outside the repository (26 files in the tarball; `dist/three.js` and `dist/three/{three,bend,colour}.d.ts` among them).

| Check | Result |
|---|---|
| `npm install <tarball>` with no Three.js | one package installed, no `three` |
| `import("telperion")` there | loads; `TreeEngine` is a function |
| `import("telperion/three")` there | `ERR_MODULE_NOT_FOUND`: cannot find package `three` |
| after `npm install three@0.187.0`: build an oak with motion, `buildThreeTree`, 60 steps of wind | a `THREE.Group` of 2 meshes, moving |
| `tsc --strict --moduleResolution bundler` on a file importing `telperion` and `telperion/three` | clean |
| the same under `--moduleResolution nodenext` | fails on extensionless relative imports in `dist/index.d.ts` and `dist/three/three.d.ts`: the package's declarations were already written that way on the base, for every entry; not changed here |
| `dist/three.js` imports | `three` and `telperion`, nothing else (12,538 bytes) |

## R6 and R7: the bend on a GPU (measured, `npm run test:three`)

Headless Chromium on ANGLE's SwiftShader (the software renderer CI has). Oregon white oak at age 12: 384 limbs, 12,825 wood vertices in the first chunk, 4,206 leaves.

| Check | Result |
|---|---|
| Shader compile or link errors under `WebGLRenderer`, shadows on | 0 |
| Farthest a gust and a push carried a wood vertex | 1.418 m |
| GPU wood vertex against `deformPoint`, worst of 12,825 | 0.124 mm |
| GPU leaf seat against `deformPoint`, worst of 4,206 | 0.048 mm |
| A leaf's corner keeps its distance from its seat, worst | 0.160 mm |
| Rotated normal's length error, wood and leaf, worst | 3.4e-4 and 4.3e-4 |
| Pixels differing, moving tree at rest against the still tree (384 x 384) | 0 |
| Pixels moved by wind, of the drawn frame | 23,074 |
| Shadow-only pixels moved by wind (shadow covers 4,407 at rest) | 5,507 |
| Pixels differing after `setWind(0)`, against the rest frame | 0 |

The length errors are SwiftShader's 32-bit sine and cosine; the test's bars are 1 mm and 2e-3. `three-motion.jpg` is the run's frame: the oak in wind on the left, at rest again on the right, each with its shadow.

Not run: `WebGPURenderer` (the tree is expected to draw at rest there, inferred from three 0.187's source, where `onBeforeCompile` is read only by the WebGL renderer), a hardware GL adapter, and point or spot light shadows (the distance material is bent by the same code and checked in Node only).

## Live reference renderer (G1): inconclusive

The change touches `crates/telperion-render/src/web.rs`, `web/forest.rs` and `forest/contact.rs` (how a contact's refusal is worded and how a world contact enters a tree's frame), so the reference pages owe a live check. It was not obtained on this desk on 13 Dec 2026, and nothing here counts as a pass.

- MergeFoundry session browser: the studio page reported "WebGPU couldn't access your graphics processor". No adapter.
- Headless Chromium on the desk's Vulkan adapter, with the earlier contact spec's live script (recovered from `0f1024b44`, run from the ignored `raw/`): seven runs, none reached a drawn tree. Three stalled until their time limit, one was offered only the software adapter, one no adapter, and two were given the adapter and refused the device (`vkCreateDevice failed with VK_ERROR_INITIALIZATION_FAILED`), the last of them at `4411ae16d` with the desk's GPU lock held and nothing else of this run on the card.
- The cause is the desk's driver, not the page: the kernel log holds 10,248 `NV_ERR_STATE_IN_USE` lines that day, from 13:20 on (see Gate).

What ran instead, on the native adapter one test at a time: the render crate's wind, contact and forest streaming tests, which draw through the same solver (Checks and Gate). They do not prove the browser path.

## Checks

| Command | Result | At |
|---|---|---|
| `cargo fmt --check` | clean | `5e627197c` |
| `cargo test --profile ci -p telperion-core --lib` | 544 passed, 37 ignored, 94 s | `19d1a95ab` |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | 157 passed, 6 ignored | `4411ae16d` (in the gate) |
| `cargo test --profile ci -p telperion-render --lib wind` | 6 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-render --lib contact` | 4 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-wasm --lib` | 15 passed | `5e627197c` |
| `cargo test --profile ci -p telperion-render --lib compile_size` (guard) | 2 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` (guard) | failed at `19d1a95ab` on the solver's 48 undeclared sites; 2 passed once they were declared | `ea98f74e6` |
| `npm test` | 48 files, 434 tests passed (master's 2 files and 31 tests among them) | `4411ae16d` (in the gate), and again with `telperion/three` |
| `npm run typecheck` | passed | `4411ae16d` (in the gate) |
| `npm run build`, `node scripts/artifact-budgets.mjs` | passed, ceilings held | `4411ae16d` (in the gate), and again with `telperion/three` (six ceilings) |
| `npm run test:bindings` | all ten groups passed, the motion checks among them | `5e627197c` |
| `npm run test:three` | passed (table above; the same figures after the review's fixes) | `5e627197c` |
| `npm run test:dist` | 24 preset cases, the refusal case, the motion case (384 limbs, 0.509 m of sway, exact rest) and the `telperion/three` case (2 meshes by the package's own name, 0.509 m of sway) passed | with `telperion/three` |

No Rust under `crates/telperion-core` or `crates/telperion-render` changed after `ea98f74e6`; the review's fixes are in `crates/telperion-wasm`, `src/browser` and `packages/three`, and the merge of master brought TypeScript only.

## Gate: did not pass on this desk; one test fails, on the driver

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` exited 1 three times, each time on `rust-render` alone and each time on one message: "the GPU device was refused on the device request: Parent device is lost".

| Run | Head | Outcome |
|---|---|---|
| 1, plain | `ce82ce35c` | 1,037 tests run, 980 passed, 57 failed, all in the render crate and all on that message; `rust-core`, `rust-tune`, `rust-wasm`, `package`, `node` (46 files, 403 tests) and the core without geometry passed |
| 2, `--full`, desk GPU lock held | `4411ae16d` | the 58 tests of the failed set rerun first: 47 passed, 11 failed on that message; `package`, `node` and the core without geometry passed; the suites did not start |
| 3, the same | `4411ae16d` | 12 passed, 46 failed on that message; the rest as run 2 |
| the failed set one test at a time (`nextest run -R b88d33a1 --profile gate -j 1`), lock held | `4411ae16d` | 57 passed; 1 failed: `telperion-render::concurrent_request devices_asked_for_at_once_all_arrive` |
| `nextest run --profile gate -p telperion-wasm -p telperion-export` | `4411ae16d` | 32 passed |

The one test left asks the driver for several devices at once, and it is the desk's known failure: the kernel logged 10,248 `NV_ERR_STATE_IN_USE` lines (a channel the driver would not allocate) between 13:20 and 19:43 on 13 Dec 2026, 7,020 of them before this run began at 18:14. The gate's device groups let two device tests share the card; this evening the driver gave one, so which tests lost their device changed from run to run (57, 11, 46) while the test left over, run alone, did not.

So every test of the workspace has passed at the inputs of the final head except that one: the 980 of run 1 (the core and render crates have not changed since, and their gate keys at `4411ae16d` are run 1's), the 57 one at a time, the Wasm suite, and the Node, package and no-geometry checks at `4411ae16d`. The gate as declared has not passed locally, and `--full` never reached its suites. CI is the run that decides.

## Review

Main Codex (`gpt-6.3-astra`, another family than the builder's `claude-fable-5-2`), three lenses in round 1 (correctness, contracts, integration) and one reviewer after. Seven findings in round 1 and one in round 2, all fixed, none declined; round 3 returned `SHIP` at `d451ed86a`. The findings and their fixes are in the commit messages of `5e627197c` and `d451ed86a` and in the spec's Decision Context. Round 4 read the `telperion/three` packaging at `92e329257` and returned `SHIP` with two nits on the README (the package overview did not name the adapter; the example never added its group to the scene), both fixed in the commit after it. The merge of master (`4411ae16d`, one commit, TypeScript under `apps/` and `packages/render` that this change does not touch) was left out of the review's scope, and the README and evidence commit after round 4 was not reviewed.

```
Flow-Review: ce82ce35c7047331095c88b452c9c60ccb892442 NEEDS_WORK round=1 by=openai/gpt-6.3-astra family=other lenses=3/3 declined=-
Flow-Review: 5e627197c372dd7497239c8a406ab86d0222deb8 NEEDS_WORK round=2 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: d451ed86a9b68c9c02c9753009794f94d292bbf4 SHIP round=3 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
Flow-Review: 92e329257929da519d45cc681634298a5c9df874 SHIP round=4 by=openai/gpt-6.3-astra family=other lenses=1/1 declined=-
```
