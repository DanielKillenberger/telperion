# Shared HDR, AgX and sky light · 14 Dec 2026

Evidence for [shared-hdr-agx-and-sky-ibl](../../specs/shared-hdr-agx-and-sky-ibl.md). Base `a53cd4e34`, RTX 3080 (NVIDIA 620.85.02, Vulkan), every GPU run serialised through `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`. The branch changes no tree: the generator and `crates/telperion-core/` are untouched.

## Stills

`capture.sh <bin-dir> <out-dir>` drew every still at 1920×1080 from the `headless` and `forest_grove` examples of each commit: the Studio trees at seed 7, the grove at the eight seeds its example fixes (11 to 88). The base's `forest_grove` draws its stills at 1280×720 only, so the base's binaries were built in a second checkout with this branch's `--size` flag added to that example and nothing else changed. The after stills and timings are of the branch as it stands after review round 1. Every before and after still was viewed, singly or in its sheet.

- `studio-before-after.jpg`: Oregon white oak, Yoshino cherry, Japanese maple, Scots pine, before on the left.
- `forest-before-after.jpg`: the 8-tree grove, establishing and wide views.
- `landscape-live-before-after.jpg`: `landscape.html` at 256 trees, Golden Hour, stopped at Creekside, from each commit's own served build.

What changed in the picture: the sky runs from the row's pale horizon into a clear blue instead of one grey-blue; foliage is brighter and more saturated on its own hue (the maple crown's red over green, as linear means of a 700×420 crop, went from 2.05 to 2.67, so crimson stayed crimson); the floor has a grain at a stride and a hand's breadth and is darker under the crown; no channel is cut off (a lit white of radiance 1.0 stays under the display's white, and a colour the look carries past the display's brightest is drawn back toward its own grey, both held by `hdr::tests`). The valley page holds its look, a little brighter in the grass. The clay view is the same picture: 39 of 2,073,600 pixels differ, each by one level, from the float picture resolving its samples before the 8-bit encode instead of after. A target that does not encode sRGB takes the clay's numbers as they were drawn, as on the base.

## GPU cost

Vegetation p50 in milliseconds, 120 measured frames, 4 samples a pixel. The pair now closes on the composite, so the after column includes the three glow passes and the tone pass.

| Studio | before | after | delta |
| --- | --- | --- | --- |
| Oregon white oak | 0.463 | 0.688 | +0.225 |
| Yoshino cherry | 0.921 | 1.013 | +0.092 |
| Japanese maple | 1.620 | 1.753 | +0.133 |
| Scots pine | 1.856 | 1.958 | +0.102 |

| 8-tree grove | before | after | delta |
| --- | --- | --- | --- |
| establishing, all hero | 1.422 | 1.585 | +0.163 |
| establishing, tiered | 0.871 | 0.947 | +0.076 |
| establishing, tiered, wind | 0.838 | 0.965 | +0.127 |
| wide, all hero | 0.908 | 1.050 | +0.142 |
| wide, tiered | 0.312 | 0.450 | +0.138 |
| wide, all mid | 0.449 | 0.589 | +0.140 |
| wide, all far | 0.290 | 0.425 | +0.135 |
| close, hero oak | 0.788 | 0.927 | +0.139 |
| close, hero birch | 1.240 | 1.395 | +0.155 |
| close, hero spruce | 2.077 | 2.198 | +0.121 |

Every Studio delta is under the 0.6 ms the spec allows. The sky light's bake costs p50 0.138 ms, max 0.140 ms over 32 bakes, the same in three runs (`ibl::tests::the_bake_costs_under_150_microseconds`, run with `--ignored`; 0.127 ms before review round 1 split the sky's light from the ground's), and runs only when the row's sky, ground, sun, glow or valley sky changes: the haze's distance bakes nothing.

Memory: the float picture is 8 bytes a texel at each sample count plus two quarter-size glow textures, 81.1 MiB at 1920×1080 and four samples, reported as `post` in `ForestRenderer::gpu_bytes`. The caller's own multisampled colour target is now written only when an overlay is drawn.

## Checks

- `cargo nextest run --cargo-profile ci --profile gate -p telperion-render`, after review round 2: 475 run, 475 passed, 16 skipped. Before the round it was 471 of 472: `prefix_lod::crown_coverage_is_preserved_across_prefixes` (European beech at prefix 0.06) failed at ratio 1.522 against a bound of 1.5, and fails on the base commit too, built in its own checkout and target directory, at 1.511. The test is not changed here. It measures the crown from drawn pixels, so it moves with the light, and it sits that close to its bound: since round 1 it passes, in every run made (five).
- `generation_limit_guard` 2 passed; `compile_size` 2 passed; `cargo fmt --all --check` clean.
- `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck` clean; `npm test` 539 passed in 52 files; `npm run test:bindings` passed.
- `scripts/gate.py --full` was not run, by the parent's instruction; CI runs the full suite.

## Live pages

MergeFoundry's session browser offers `navigator.gpu` and no adapter, so the pages were proven with headless Chromium on the Vulkan adapter.

- `landscape.html`: `node scripts/test-landscape.mjs` passed at 256 trees, run again after each review round. In the last run: 0 errors, non-blank, moving rAF p50 16.7 ms and p95 16.8 ms, 12 Hero uploads in motion, 4 after the stop.
- `index.html`: `studio-live.mjs` passed, run again after each review round. 0 page or console errors on the lit Japanese maple, with the collider overlay on (188 capsules) and with one obstacle placed and its guide drawn; both overlays viewed, crisp over the toned tree. `npm run test:render` skips headless on this machine (no adapter under its flags), so it proves nothing here.
