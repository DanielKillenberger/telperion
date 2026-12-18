# Shadowed sunlight and four-level bloom

18 Dec 2026 · RTX 3080 · native Vulkan and browser WebGPU · initial captures a07289043, reviewed implementation 55ebb5a3b against 0d0467fb3.

## What to look for

[Comparison sheet](lighting.jpg), base on the left, revision on the right. From top to bottom, Daylight, Backlight, Low sun, Forest Golden Hour. All originals are 1920 × 1080. The sheet scales both columns equally.

The first three rows use the headless example, European beech seed 42, no figure, with the patch from each Studio rig. Daylight uses azimuth 115° and elevation 13.415°. Backlight and Low sun look through the crown toward the light from azimuths 134° and 236° at elevation −8°, fill 1.25, target height 0.39, field of view 44°. The base receives the same patches without the three new keys.

Forest Golden Hour uses eight copies of that beech through `add_tree_streaming` at x/z (0,0), (6,−18), (4,16), (18,−8), (30,8), (45,−20), (65,−3), (105,−26) with placement yaw in radians equal to index. Camera (−28,2,10) to (0,8,0), 42°, near 0.2 and far 500. Cinema grade on, wind held still, `landscape_scene_row()` on each revision.

## Rendering contracts

- AC1. SceneRow owns the JSON names, defaults and bounds. The shared numeric Studio scene map carries them. A zero density returns before allocating the veil, building its pipelines or encoding either pass.
- AC2. Twenty-four stable jittered comparisons per quarter-resolution pixel sample the active sun cascade. Two procedural noise octaves modulate exponential height falloff. The direct term uses Henyey–Greenstein scattering. A nine-tap bilateral filter compares linear depths per sample and blends over linear HDR before extraction. Only the main lit picture gets this pass.
- AC3. Karis-weighted extraction feeds four levels, each half the preceding width and height. The additive tent returns light to the next finer level. The glow regression checks a pixel 40 px from the source. The exact grade bypasses both effects.
- AC4. Backlight and Low sun set density 0.82 and 0.76, Daylight and Overcast set zero. Golden Hour and Morning Mist use 0.12 and 0.28. Clear Noon sets zero. Landscape consumes the Rust mood table directly.

## GPU timing

The first GPU timestamp pair from `Session::read_ms` spans the main picture through the HDR composite. Each renderer draws the same camera, tree and Golden Hour row described above. Six consecutive blocks of 72 frames drop the first 12 each. On the revision even blocks disable scattering and odd blocks enable it. The base has no veil. Durations are medians of the block medians in milliseconds.

The initial run shared the GPU with other builds and reached a p95/median ratio of 2.85, so it is excluded. In the repeat on 55ebb5a3b the first streamed forest block still reached 4.32 during installation. To compare steady states, the figures below exclude the first off/on pair for **every** path. They use blocks 2–5, 240 retained base frames and 120 per state on the revision. The highest retained block p95/median ratio was below 1.02. Even including the first pair, active minus dormant median differences were 0.160–0.397 ms across the four paths.

| 1080p path | Base | Fog off | Fog on | Off − base | On − off | On − base |
|---|---:|---:|---:|---:|---:|---:|
| Tree 1× | 1.2780 | 1.2877 | 1.4561 | +0.0097 | +0.1684 | +0.1781 |
| Tree 4× | 1.8939 | 1.9082 | 2.2881 | +0.0143 | +0.3799 | +0.3942 |
| Forest 1× | 1.4823 | 1.4838 | 1.6502 | +0.0015 | +0.1664 | +0.1679 |
| Forest 4× | 2.8411 | 2.8580 | 3.2461 | +0.0169 | +0.3881 | +0.4050 |

The largest active delta against the base was 0.405 ms, below 0.5 ms. With scattering off the four-level bloom still runs. The total differences were below 0.017 ms (under 0.8%), comparable to frame-to-frame variation. These measurements do not establish a literal zero cost for the bloom change.

## AC5 checks

- Generation and shader compile-size guards passed. The focused ci-profile renderer run covered `hdr::tests`, `scene::row::tests`, `forest::landscape::tests::every_mood` and `shader_tests`. 22 passed, two ignored (dump and separate Tint release check). Static 1× and 4× tests require off → on → on → off to change pixels, repeat exactly, then restore every byte.
- Studio and colour picker Vitest checks passed all 53 tests. `npm run build` and `node scripts/artifact-budgets.mjs` passed local ceilings. Published `dist/telperion.wasm` weighed 1,334,506 bytes against 1,338,000. The separately built `packages/render/telperion-render.wasm` weighed 3,793,421 bytes. CI evaluates PR-relative growth.
- The full gate used `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full --base 0d0467fb36f9fbea8c887b261e85c9076ae4937c`. The host approved an explicit exception for the seven pre-existing RTX failures, conditional on no new failures. See [master's earlier independent base comparison](../gpu-twig-quality-parity/RESULT.md#local-gate-and-reproduction) and [the previous local gate](../trunk-contact-bands-and-collar-polish/RESULT.md#local-gate). No tests were relaxed.

| Failing case | Previously observed on master | This run |
|---|---:|---:|
| Grazing oak mean / p95 | 2.96522 / 12.75 | 2.96522 / 12.75 |
| Fallen log pixels left / right | 0 / 350 | 0 / 350 |
| Unclamped close foliage demand | 62,438 | 62,438 |
| Mid draw calls | 15 | 15 |
| Lower lobe retained light | 0.82 | 0.82 |
| Oak prefix / full | 0.06326 / 0.04412 | 0.06326 / 0.04412 |
| Thinned coverage / full | 0.0511 / 0.0395 | 0.0511 / 0.0395 |

The gate remained red. The host accepted the wall-budget exception for this PR alongside those seven pre-existing failures. 1,326 of 1,333 nextest cases passed, 58 skipped, with only the seven failures above. Concurrent jobs shared the host. The Rust pool took 1,662 s against its 1,560 s wall budget, which independently prevents green receipts for all four Rust suites. Core without geometry passed 181 tests, four ignored. Node passed all 669 in 60 files and TypeScript checking passed.

## Review

Three reviews on Piniburger, Gemini 4 Neon. The contracts and integration reviews found that opening Two Trees from Backlight left fog at 0.82, although the pair's twilight scene should be clear. A failing test reproduced it. At 55ebb5a3b twilight overrides density to zero without changing the saved rig. The inactive near cascade now uses one renderer-owned buffer across resizes. Malformed negative and non-finite native densities also skip the march. All 63 focused Studio tests passed, including the new twilight regression. A second review of the full change returned SHIP. The approved gate exceptions above apply to the full run on a07289043. No dedicated security review was requested for this shader change.

Rebuilt the renderer with `npm run render:build` after review. The revised `packages/render/telperion-render.wasm` size is reported above. Type checking and the same 22 focused Rust checks passed again, including the invalid native input cases. The two ignored checks were unchanged.

## Visual and live checks

The original Daylight PNGs share SHA-256 `22983a4114344bb1830e25270570186e7659696c5523e2255aee04a8695987fb`. Sun shafts separate above the right edge of the Backlight crown and below the right-hand boughs in Low sun. At native resolution the inspected branch edges retain their silhouettes, with no bright sky outline visible. Golden Hour softens the distant trees while leaving the near trunk and ground shadows distinct. The repeat after review reproduced both Golden Hour PNGs byte for byte.

The MergeFoundry browser had no WebGPU adapter. The live checks used headless Chromium with Vulkan on the NVIDIA Ampere hardware adapter, served on localhost port 5191. Safari and Firefox were not run.

- On `/tree/european-beech/scene`, changing rigs yielded fog 0.82 → 0.76 → 0 → 0 → 0.82. An arrow-key edit set 0.81. Inspected the painted tree and three sliders at 1280×900 and the open panel at 390×844 and 375×812. The phone panel scrolls and each slider fits. The Two Trees pair showed both glowing crowns at twilight. Back to Studio restored 0.81. No alerts, page or console errors.
- `BROWSER_URL=http://localhost:5191 npm run test:landscape` passed. 256 trees matured over 10,120 steps in 24.52 s. During the tour there were 11 uploads and up to 14 Hero trees. The stop check saw two additional Heroes and five uploads. Moving animation-frame p50/p95 were 16.7/16.8 ms with a 150 ms maximum. The harness reported 110 skipped of 1,388 frames and zero errors. Inspected growth, motion and both stop stills.
