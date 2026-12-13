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
| `dist/telperion.wasm` | 941,131 | 994,868 | +53,737 (+5.71 %) | 1,338,000 |
| `dist/telperion.js` | 2,461 | 2,544 | +83 (+3.37 %) | 200,000 |
| `dist/core.js` (no budget) | 5,773 | 11,100 | +5,327 | none |
| `dist/presets.js` | 88,556 | 88,556 | 0 | 200,000 |
| `dist/field.js` | 1,269 | 1,269 | 0 | 16,000 |
| `dist/voxelize.js` | 4,573 | 4,573 | 0 | 16,000 |
| field page growth path, Brotli | 279,235 | 297,303 | +18,068 | printed, not enforced |

No ceiling is raised. `telperion.wasm` is above the 5 % per-PR share, so the PR's Decisions section names it; CI's size check then passes it as declared. The growth was not broken down by function: the shipped module carries no name section.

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

## Live reference renderer (G1)

The change touches `crates/telperion-render/src/web.rs`, `web/forest.rs` and `forest/contact.rs` (how a contact's refusal is worded and how a world contact enters a tree's frame), so the reference pages owe a live check.

- MergeFoundry session browser: the studio page reported "WebGPU couldn't access your graphics processor". No adapter, so nothing was proven there.
- Headless Chromium on the desk's Vulkan adapter, with the earlier contact spec's live script (recovered from `0f1024b44`, run from the ignored `raw/`): **inconclusive so far**. Five runs ended before any tree was set: two stalled until their time limit, one was refused with `vkCreateDevice failed with VK_ERROR_INITIALIZATION_FAILED`, one was offered only the software adapter and one no adapter. Another session held the desk GPU for a headless WebGPU job under `/tmp/telperion-gpu.lock` throughout; a sixth run is queued behind that lock.

What stands in for it meanwhile, on the native adapter: the render crate's wind and contact tests, which draw through the same solver (see Checks).

## Checks

| Command | Result | At |
|---|---|---|
| `cargo fmt --check` | clean | `ea98f74e6` |
| `cargo test --profile ci -p telperion-core --lib` | 544 passed, 37 ignored, 94 s | `19d1a95ab` |
| `cargo test --profile ci -p telperion-core --no-default-features --lib` | 157 passed, 6 ignored | `19d1a95ab` |
| `cargo test --profile ci -p telperion-render --lib wind` | 6 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-render --lib contact` | 4 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-wasm` | 15 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-render --lib compile_size` (guard) | 2 passed | `19d1a95ab` |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` (guard) | failed at `19d1a95ab` on the solver's 48 undeclared sites; 2 passed once they were declared | `ea98f74e6` |
| `npm test` | 46 files, 401 tests passed | `19d1a95ab` |
| `npm run typecheck` | passed | `19d1a95ab` |
| `npm run build`, `node scripts/artifact-budgets.mjs` | passed, ceilings held | `ea98f74e6` |
| `npm run test:bindings` | all ten groups passed, the motion checks among them | `19d1a95ab` |
| `npm run test:three` | passed (table above) | `19d1a95ab` |
| `npm run test:dist` | not yet run at this commit | |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` | not yet run at this commit | |

## Review

Not yet run at this commit.
