# Wind evidence, 18 December 2026

The original measurements cover `38692b44f`. The [streamed handoff](#streamed-mid-to-hero-handoff) covers the renderer follow-up at `bc5b1df08`. The 32-byte rig, CPU contact solver and felling hinge stay in place. The GPU evaluates an analytic 2D field at absolute time, using one write per texel and no temporal history. The [NVIDIA reference](https://github.com/nvpro-samples/vk_forest_ray_tracing/blob/main/shaders/scene/wind_update.comp.glsl) informed the wind field. The stateless, horizontal field here omits volumetric history and advection buffers.

## Branch ownership and GPU measurements

- The core tests exercise the catalogue at age eight. They check repeat ordering, a nondecreasing error in metres, surviving parents, unmerged roots and error/count mappings. The render worker wire now carries compact owners with the coarsened joints in TPK1 v8.
- The GPU test reads two full 128×128 RGBA16Float grids one second apart. Both the front and the pulse peak move 16 cells in the 64 m domain, or 8 m/s. Calm and expired pulses skip dispatch. The first return to calm resets the active uniform once.
- NVIDIA GeForce RTX 3080, eight emitters plus ambient wind. After eight warmups, 120 timestamped grid passes measured 0.00333 ms median, 0.00384 ms p95 and 0.00410 ms maximum. This is the grid dispatch alone.
- With eight coincident maximum-strength blasts, the device evaluated the shared shader on a nested synthetic branch with reordered owners at 0, 25, 50, 75 and 100% Hero weight. All three distances were exactly zero at every weight — parent to child at the collar, wood to leaf and wood to caster at the tip. The compact-only and resident paths matched exactly at 0%. Tip motion between endpoints was 2.468 m. This checks the tested joints, without claiming a measurement of every real fork.

## Headless motion

Left to right, each sheet shows 0.25, 1, 2 and 3.25 seconds. The lower row shows absolute RGB differences from a separate calm render at the same time, multiplied by six for display. Each table entry sums the largest absolute channel difference per pixel in one equal-width strip before amplification.

| View and time | Left | Centre left | Centre right | Right |
|---|---:|---:|---:|---:|
| Grove 0.25 s | 101568 | 96601 | 1 | 0 |
| Grove 1 s | 57045 | 123892 | 37003 | 0 |
| Grove 2 s | 18 | 36589 | 107956 | 6491 |
| Grove 3.25 s | 0 | 0 | 0 | 0 |
| Valley 0.25 s | 276406 | 103331 | 216550 | 102672 |
| Valley 1 s | 222251 | 95303 | 219084 | 166762 |
| Valley 2 s | 114585 | 67025 | 153721 | 154860 |
| Valley 3.25 s | 0 | 0 | 100 | 19 |

The first eight-tree capture showed phantom motion at the far right (80414 at 0.25 s). Choosing stable foliage caster pages across calm and animated frames removed it. In the [grove](grove.jpg), four Mid and four Hero trees move from left to right with their ground shadows. The bottom quarter changed by 50475, 65742, 40669 and 0. No gap appeared in the [collar close-up](collar.jpg), which also returned exactly to calm. The [valley](valley.jpg) loaded 1,024 unique trees and 14,326,185 coarse leaves. The camera sees 16 Hero, 63 Mid and 69 Far trees. Change recedes on the left as the gust reaches the right bank. The residual at 3.25 s is 119 in the bottom quarter, down 99.98% from peak.

## Streamed Mid-to-Hero handoff

[Five consecutive frames at 60 Hz](handoff.jpg) show the last Mid draw and the first four Hero draws without settling. The 500×500 headless cameras stayed fixed. Each dark row shows absolute RGB differences from the immediately preceding draw ×6, including the first column's comparison to 133.3 ms. The close-up is cropped vertically. No visible silhouette jump, collar tear or shadow snap remained in these views.

The Oregon white oak (seed 102, age 24, yaw 0.7) grew once. `add_tree_streaming` placed its 14 mm, 30% coarse mesh. `submit_hero_mesh` delivered the full mesh from that session at 10/60 s, precisely when the +X pulse reached peak amplitude at the trunk. The pulse’s initial centre was (−4/3, 0) m, radius 12 m and strength 1 over ambient 0.4. The 380 px policy had a 0.25 ramp and no forced tier. The Hero wind weight rose 0, 2, 4, 6, 8% as detail rose 0, 6, 12, 18, 24%. The calm control disabled ambient and pulse. Its wind weight has no effect.

Each entry sums the maximum absolute change among RGB channels per pixel at upload, before amplification. The bottom quarter contains the cast shadow.

| First Hero frame vs last Mid | Whole view | Bottom quarter |
|---|---:|---:|
| Calm before | 819,674 | 194,865 |
| Calm after | 12,037 | 1,698 |
| Gust before | 844,720 | 203,311 |
| Gust after | 250,099 | 29,677 |
| Gust control staying in Mid | 247,202 | 28,843 |

The remaining gust delta closely tracks the moving Mid control. In a second test the camera and gust time stay fixed while the renderer uploads a hidden detail page below the promotion threshold. On `1c7c5e8e9`, `prewarming_hero_keeps_mid_foliage_and_shadow_seats` failed with 22,087 changed pixels. On `bc5b1df08` the same assertion passed with exactly zero.

The old page switch assumed matching leaf seats. The coarse oak had 2,354 leaves, the full oak 7,811. Only 20 coarse rotations matched any full rotation, all over 35 cm away. A permutation could not restore the original positions. Each existing page now uses its own position box and limb owners. The renderer scales leaves and shadow samples together, with squared scales summing to one. Both pages draw during the glide. The descriptor grows 176 → 208 B, or 32 KiB for 1,024 trees. No additional geometry or readback is required.

Naga validation, shader coverage, storage limits, wide shadow cache invariance and the two-tree layout fixture passed, as did the reflected Hero and detail bounds tests. The 11 tests matching `prewarm`, `glide`, `detail_slot_streams_full_crown` or `only_a_pass_that_follows_motion` passed, including the GPU alignment readback. Artifact ceilings passed. Core Wasm stayed at 1,336,022 B and render Wasm reached 3,899,172 B.

The follow-up Landscape harness with 6 GB and two threads missed first-tree and growth p95 limits (9.205 s and 100 ms). With warm builds and 8 GB and four threads it passed unchanged (4.016 s and 50 ms). Both runs reached 256 mature trees, had zero page errors, a nonblank canvas and 16.8 ms moving p95. The latter recorded 23 Hero uploads during growth and 11 during motion. The runs do not isolate the timing cause. The coordinator requested focused checks for this delta and no repeat of the full gate.

## Live WebGPU

In the original checks the MergeFoundry browser supplied no WebGPU adapter. Headless Chromium with Vulkan used NVIDIA. At 1280×900, 390×844 and 375×812, Wind field switched off and Send gust re-enabled it on both pages. Inspected all six screens. The Landscape harness reached 256 mature trees in 10,120 growth steps, with 49 Hero uploads during growth, 11 during movement and no reported errors.

The first standalone Studio benchmark opened a desktop browser because I omitted its headless flag. It closed on exit after an oak orbit outlier of 80 ms. The dedicated headless run with the GPU lock passed 11 presets, parameter changes, all three views, two timing sessions, two orbits and the missing-adapter message. Across 601 frames each, both oak and spruce had a 16.8 ms worst frame. Oak GPU p95 was 1.869 ms in the orbit. The optional five-minute soak was off. The motion sheets, six UI checks and Landscape harness all ran headless.

## Reproduce

Run captures through the hardware queue with exclusive GPU access. Release the lock before waiting for memory and recheck it on admission. Run the grove and inspect it before the one valley capture per commit.

```sh
cargo test --profile ci -p telperion-core --lib motion::tests
cargo test --profile ci -p telperion-render --lib wind::grid -- --include-ignored --nocapture --test-threads=1
cargo build --profile ci -p telperion-render --example forest_flythrough
out=.flow/evidence/motion-aware-limb-merge-schedule-and-stateless-gpu-2d-wind/raw
target/ci/examples/forest_flythrough --wind-proof "$out"
target/ci/examples/forest_flythrough --wind-proof "$out" --valley
npm run test:landscape
RENDER_HEADLESS=1 RENDER_EVIDENCE="$out/render-headless" npm run test:render
```

## Gate and review

- `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full --base f6c7290aa` ran 1,346 Rust tests. 1,328 passed, 18 failed, 59 were skipped. With other builds and gates active the pool took 1,770 s against the 1,560 s wall budget. The time limit and every assertion stayed unchanged.
- The new grid occupied scene bindings 4–6. A test-only bark probe aliased the atlas into the same group, failing ten tests. Commit `214c2b6b9` isolates the probe's scene group. All ten passed in the focused run. The Laurelin lazy-map wall-clock check took 108.18 ms against 80 ms. Eleven independent measurements using the same CI library and the original input measured 31.83–52.01 ms. The change adds a separate map for packed prefixes and leaves the timed function unchanged.
- After both guards passed, the incremental gate on `214c2b6b9` reran the 18 failures. The ten probes and original Laurelin check passed. The seven remaining failures match the [existing renderer baseline](../trunk-contact-bands-and-collar-polish/RESULT.md#local-gate). The gate stops the Rust pool on this failed set and stays red. The coordinator approved stopping at a draft PR with the baseline failures and shared-host overrun disclosed.
- The original package check passed, including the local ceilings. `dist/telperion.wasm` measured 1,336,022 B (1,978 B below 1,338,000). `packages/render/telperion-render.wasm` measured 3,897,118 B. The schedule is opt-in on the native motion hierarchy and only render packing calls the new prefix mapper. The local script leaves base-relative size checks to CI. TypeScript passed, as did 671 Node tests in 61 files and 181 core tests without geometry.
- Piniburger Gemini 4 Neon reviewed correctness, contracts and integration. The first round identified 19 overlapping findings, including Mid weights that fell to zero before promotion, stale caster motion, reflection ownership and wrong world origins for organs. The second returned SHIP. The reviewer accepted declining S7 because Hero pages with positive sway have a pose range, including a sentinel for empty geometry. The third confirmed the test-only isolation fix and returned SHIP. The fourth reviewed the handoff delta and returned SHIP with one comment correction, S8. The caster field now identifies a detail page. Dedicated security review was omitted under the generator and shader convention.

| Existing failure | Incremental gate |
|---|---|
| Grazing oak | 2.965222 mean, 12.75 p95 |
| Fallen log | 0 left, 350 right |
| Close foliage | 62,438 against 64k |
| Mid-tree draw count | 15 against 14 |
| Lower lobe | 0.82 |
| Oak prefix | 0.06326 against 0.04412 |
| Thinning | 0.0511 against 0.0395 |
