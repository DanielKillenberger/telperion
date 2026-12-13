# studio-environment-and-pruning: result

Built 13 Dec 2026 on `feat/studio-environment-and-pruning` from `18f5fab83`. Host: Linux 7.3.6, RTX 3080 (driver 620.85.02), Node 20+, cargo `ci` profile.

## What ran

| Check | Result |
|---|---|
| `cargo test --profile ci -p telperion-render --lib environment` | 14 passed |
| `cargo test --profile ci -p telperion-core --lib mesh::pick` | 3 passed |
| The spec's five named core tests (alcove, wall, repeat bit for bit, topped ordinary, trait response) | each passed |
| `cargo test --profile ci -p telperion-core --test generation_limit_guard` | 2 passed (after classifying the pick query's five numeric sites in `docs/generation-limits-inventory.json`) |
| `cargo test --profile ci -p telperion-render --lib compile_size` | 2 passed |
| `cargo test --profile ci -p telperion-render --lib shader` (parse, validate, tint rules, storage limit; `guide.wgsl` included) | 8 passed |
| `cargo build --profile ci -p telperion-core --no-default-features` | builds |
| `cargo fmt --all --check` | clean |
| `npx vitest run` (whole suite) | 51 files, 488 tests passed |
| `npm run typecheck` | clean |
| `npm run build`, `node scripts/artifact-budgets.mjs` | built; every ceiling held (`telperion.wasm` 1,049,418 of 1,338,000 bytes; unchanged crate) |
| `npm run rust:test:wasm` | ran to its end |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` | **not run** (the task's instruction: no local 25-minute gate); CI runs the suites |

## Live WebGPU proof: inconclusive

No browser on this host could get a hardware adapter, so nothing drawn by the guide layer or by a scene's playback was seen. R9 and R13 are **inconclusive**, not passed, and R10's browser measurements were not taken.

- MergeFoundry's session browser showed Studio's own "WebGPU couldn't access your graphics processor" card (`webgpu found no adapters`).
- Headless Chromium (Playwright, `--headless=new`) returned a null adapter with the landscape runner's Vulkan flags and only SwiftShader (`isFallbackAdapter`) without them; the renderer refuses a software adapter by design.
- The cause is the host: `vulkaninfo --summary` fails with `vkCreateDevice failed with ERROR_INITIALIZATION_FAILED` in the NVIDIA ICD, inside and outside the command sandbox.
- `npm run test:render` opens a headed window unless `RENDER_HEADLESS=1`, which the owner's desktop rule forbids, so it was not started.

What was looked at instead, and what it does and does not show: with the no-GPU card bypassed for one uncommitted run, the panel's DOM was inspected in MergeFoundry's browser at 1280 × 900 and 390 × 844 with no canvas behind it. The six-tab bar is unchanged; the `Lighting` | `Obstacles & Pruning` switcher, the four scene cards, the obstacle inspector, the cut form, the cut list, the dial's cut marker, the header chip and the phone's compact bar (`Edit`, `Done`) lay out without horizontal overflow, and every editor control is at least 44 CSS pixels tall. Two things that look found and fixed: the dial's marker was not aligned to the slider, and the cards' silhouettes did not read. This is layout only. It proves nothing about the canvas.

## Criteria

| | Status | Rests on |
|---|---|---|
| R1 one pipeline | tested | every scene build goes through `beginGrowth`/`growTo`/`cut`/`draw` (`grow-in.test.ts`); no species branch added |
| R2 open sky preserved | partly | the scheduler takes `setTree` and builds no growth for an empty scene (`grow-in.test.ts`); the preview is absent for an empty scene (`environment` tests); `convert_to_tree_parts` keeps its body behind one wrapper. An eight-preset byte comparison against the base was **not run** here; the repeat and pinned-output suites run in CI |
| R3 solid fidelity | tested natively | conversion, yaw, plane signs, approximation error, preview-to-solid agreement, named refusals (`environment/tests.rs`); add/select/move/resize/delete in the model and tools (`environment.test.ts`). In-canvas editing unseen |
| R4 alcove | tested | core test passes; the reader's solids equal the core's and the crown shifts +0.019/+0.039/+0.067 m at 3/4/5 |
| R5 wall, overhang | tested | core wall test passes; overhang frozen and measured (spec, "Build record") |
| R6 topping | tested | core test passes; through the reader the cut severs 4 axes and removes 337 segments, 7.30 m at 40 |
| R7 timeline | tested | `grow-in.test.ts` (jumps, 2.7/3/3.35, consecutive and same-year cuts, backward seek, deletion, obstacle change after pruning, continuous equals fresh) and `scenarios.rs` on real growth |
| R8 picking | tested natively | ray and pick within two pixels at both viewport sizes after orbit, pan and zoom (`environment/tests.rs`); scaled and bent tree cut on its structural place (`mesh_pick_tests.rs`); CSS-box conversion at any backing size (`rust-stage.test.ts`). DPR 1 and 2 in a real browser unseen |
| R9 live geometry | **inconclusive** | no adapter |
| R10 cost, cancellation | partly | zero builds during a drag, one edit on release, second finger/blur cancel (`rust-stage.test.ts`, `environment.test.ts`); superseded runs stop before a cut (`grow-in.test.ts`). Timings **not measured** |
| R11 desktop and phone | partly | DOM layout inspected at both sizes; canvas interaction unseen |
| R12 recovery, isolation | partly | a refused cut or year releases the growth (`grow-in.test.ts`); Blend and AI Fit pass no scene. The editor's revert-on-failure was not exercised live |
| R13 live visual proof | **inconclusive** | no adapter |
| R14 placement | seen | six tabs, switcher inside Scene, at both sizes |
| R15 one-line note | seen | first line of the panel |

## Friction

`FRICTION.md`, six entries.
