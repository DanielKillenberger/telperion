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
| `npx vitest run` (whole suite) | 51 files, 492 tests passed |
| `npm run typecheck` | clean |
| `npm run build`, `node scripts/artifact-budgets.mjs` | built; every ceiling held (`telperion.wasm` 1,049,418 of 1,338,000 bytes; unchanged crate) |
| `npm run rust:test:wasm` | ran to its end |
| `generation_digest` on the base and on the branch, twice each (R2) | 16 lines a run, all four runs byte-identical (see "Open sky") |
| `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py` | **not run** (the task's instruction: no local 25-minute gate); CI runs the suites |

## Open sky (R2)

`cargo run --profile ci -p telperion-render --example generation_digest` prints, for each of the eight shipped presets at seeds 1 and 7, digests of the pipeline's artifacts for a full request, for the field alone, and of the mesh. It ran twice on the base (`18f5fab83`, a separate checkout with its own `target/`) and twice on the branch, each run about 30 s in the queue. All four outputs are the same 16 lines, byte for byte (SHA-256 `1e348c0de699298dd529b761152041b52025a8a658be0af3162f3dc721cc2160`); the lines are in `raw/digest-*.jsonl`, ignored. So the tree every preset builds under the open sky is unchanged by this branch, and repeat runs agree. In Studio an empty scene still calls `setTree`, and clearing a walled scene lets the growth go and calls it again (`grow-in.test.ts`).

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
| R2 open sky preserved | tested | all eight presets digest byte-identically on the base and the branch, twice each ("Open sky"); the scheduler takes `setTree` and builds no growth for an empty scene, and returns to it when a scene is cleared (`grow-in.test.ts`); the preview is absent for an empty scene and is not restated when unchanged. Drawn frames unseen (R9) |
| R3 solid fidelity | tested natively | conversion, yaw, plane signs, approximation error, preview-to-solid agreement, named refusals (`environment/tests.rs`); add/select/move/resize/delete in the model and tools (`environment.test.ts`). In-canvas editing unseen |
| R4 alcove | tested | core test passes; the reader's solids equal the core's and the crown shifts +0.019/+0.039/+0.067 m at 3/4/5 |
| R5 wall, overhang | tested | core wall test passes; overhang frozen and measured (spec, "Build record") |
| R6 topping | tested | core test passes; through the reader the cut severs 4 axes and removes 337 segments, 7.30 m at 40 |
| R7 timeline | tested | `grow-in.test.ts` (jumps, 2.7/3/3.35, consecutive and same-year cuts, backward seek, deletion, obstacle change after pruning, continuous equals fresh) and `scenarios.rs` on real growth |
| R8 picking | tested natively | ray and pick within two pixels at both viewport sizes after orbit, pan and zoom (`environment/tests.rs`); scaled and bent tree cut on its structural place (`mesh_pick_tests.rs`); CSS-box conversion at any backing size (`rust-stage.test.ts`). DPR 1 and 2 in a real browser unseen |
| R9 live geometry | **inconclusive** | no adapter |
| R10 cost, cancellation | partly | zero builds during a drag, one edit on release, second finger/blur cancel, a cancelled cut press taken back (`rust-stage.test.ts`, `environment.test.ts`); superseded runs stop before a cut (`grow-in.test.ts`). Timings **not measured** |
| R11 desktop and phone | partly | DOM layout inspected at both sizes; two-finger zoom and slide over a tool, the brush and the camera (`rust-stage.test.ts`); canvas interaction unseen |
| R12 recovery, isolation | partly | a refused cut or year releases the growth (`grow-in.test.ts`); Blend and AI Fit pass no scene and show no guides; a scene's draw is the way back from Two Trees (`rust-stage.test.ts`); a specimen the dials refuse commits no scene (`fit/session.test.ts` for the refusal; the session's use of it is untested, see FRICTION). The editor's revert-on-failure was not exercised live |
| R13 live visual proof | **inconclusive** | no adapter |
| R14 placement | seen | six tabs, switcher inside Scene, at both sizes |
| R15 one-line note | seen | first line of the panel |

## Integration with master (13 Dec 2026)

`origin/master` at `2bca44ad7` (#217 petal notch, #219 leader relaxation and self-pruning, #221 v0.5.0, #222 GLB export and collision capsules) was merged in. Four files conflicted and were resolved by keeping both sides: `apps/studio/GrowerDev.tsx`, `crates/telperion-render/src/lib.rs` (the guide layer, then the collider overlay, in the single tree's pass), `packages/render/render.ts`, `packages/render/rust-stage.test.ts`.

- **Scenario figures after #219: unchanged.** Rerun on the merged tree, the tests print the same numbers as before: alcove crown +0.0189, +0.0393, +0.0672 m at 3, 4, 5; overhang leader +0.2742, +0.6288, +0.4437 m and crown +0.0373, +0.1440, +0.3711 m at 4, 8, 12, top 3.79 of 4.85 m; side wall crown −0.3653 m at 30; topped Ordinary 1001 "cut 2.51 m, 18 sprouts, 6.46 m". No fixture or assertion changed.
- **Export and colliders beside a scene.** #222's GLB export and collider overlay rebuild the tree from its parameters alone, so for a tree the scene shaped or cut, or one looked at in an earlier year, they would show another tree than the canvas. Both are refused there with a reason ("Export and colliders take the tree alone: clear the scene's obstacles and cuts first."); under an empty scene, and in Blend and AI Fit, they work as on master.
- **Checks on the merged tree:** `npm test` suite 52 files, 500 passed; typecheck clean; `cargo fmt --all --check` clean; both guards; render `environment` 14, `shader` 8, core `mesh::pick` 3 and the five named core tests passed; core without default features builds; `npm run build` and artifact budgets held (`telperion.wasm` 1,053,976 of 1,338,000 bytes); `npm run test:bindings` and `npm run rust:test:wasm` ran to their ends. Not run: `scripts/gate.py`, any GPU test. The open-sky digests of "Open sky" compare the branch with its base before the merge; after it, open-sky bytes are master's own (#219 changes growth), which CI's suites pin.

## Friction

`FRICTION.md`, eight entries.

## Review

Round 1 (three lenses on `3a910061a`): NEEDS_WORK, thirteen merged findings, all fixed, none declined. Round 2 (one reviewer, all lenses, on `e70bdd175`): NEEDS_WORK, two findings, both fixed: the pair is let go only after a growth's upload succeeds, and a dial marker puts down a cut or obstacle being placed before it opens its row. Round 3 (the same reviewer, on `3885d010d`): **SHIP**, no open findings, none declined in any round. Round 4 (the same reviewer, on the merge `5d171d59d`): NEEDS_WORK, one finding (N1), fixed: export and colliders stay refused while a scene's tree is still on the canvas and its open-sky replacement is on the way. Round 5 (on `deb36a12b`): NEEDS_WORK, one finding (N2), fixed at its cause: whether the tree is a scene's is read from what the scene does to it (obstacles, cuts, an earlier year), not from a scene having been passed, and any scene edit drops a playback asked of the scene before it. Round 6 (on `a5c669b8b`): **SHIP**, no open findings, none declined in any round; `npm test` (52 files, 500 passed) and typecheck reran clean on that head. The session hook's fixes (guides off in Blend and AI Fit, no rebuild on a tab change, compare and cut exclusive, refused swaps, hidden cut regions, Dismiss) are covered by tests only where they reach a pure function or the stage; the rest was read, not run, because hooks render once here.
