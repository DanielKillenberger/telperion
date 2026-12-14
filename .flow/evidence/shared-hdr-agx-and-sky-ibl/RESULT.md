# Shared HDR, AgX and sky light · 14 Dec 2026

Evidence for [shared-hdr-agx-and-sky-ibl](../../specs/shared-hdr-agx-and-sky-ibl.md). Base `a53cd4e34`, RTX 3080 (NVIDIA 620.85.02, Vulkan), every GPU run serialised through `flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ WGPU_BACKEND=vulkan`. The branch changes no tree: the generator and `crates/telperion-core/` are untouched.

## Stills

`capture.sh <bin-dir> <out-dir>` drew every still at 1920×1080 from the `headless` and `forest_grove` examples of each commit: the Studio trees at seed 7, the grove at the eight seeds its example fixes (11 to 88). The base's `forest_grove` draws its stills at 1280×720 only, so the base's binaries were built in a second checkout with this branch's `--size` flag added to that example and nothing else changed. The after stills and timings are of the branch as it stands after review round 3 (`1f3afe51c`). Every before and after still was viewed, singly or in its sheet.

- `studio-before-after.jpg`: Oregon white oak, Yoshino cherry, Japanese maple, Scots pine, before on the left.
- `forest-before-after.jpg`: the 8-tree grove, establishing and wide views.
- `landscape-live-before-after.jpg`: `landscape.html` at 256 trees, Golden Hour, stopped at Creekside, from each commit's own served build.

What changed in the picture: the sky runs from the row's pale horizon into a clear blue instead of one grey-blue; foliage is brighter and more saturated on its own hue (the maple crown's red over green, as linear means of a 700×420 crop, went from 2.05 to 2.67, so crimson stayed crimson); the floor has a grain at a stride and a hand's breadth and is darker under the crown; no channel is cut off (a lit white of radiance 1.0 stays under the display's white, and a colour the look carries past the display's brightest is drawn back toward its own grey, both held by `hdr::tests`). The valley page holds its look, a little brighter in the grass. The clay view is the base's byte for byte: 0 of 2,073,600 pixels of the oak's clay still differ (39 by one level before review round 3 toned every multisampled frame a sample at a time). A target that does not encode sRGB takes the clay's numbers as they were drawn, as on the base.

## GPU cost

Vegetation p50 in milliseconds, 120 measured frames, 4 samples a pixel. The pair now closes on the composite, so the after column includes the resolve for the glow, the three glow passes and the tone pass, which since review round 3 shades each of the four samples.

| Studio | before | after | delta |
| --- | --- | --- | --- |
| Oregon white oak | 0.463 | 0.771 | +0.308 |
| Yoshino cherry | 0.921 | 1.115 | +0.194 |
| Japanese maple | 1.620 | 1.800 | +0.180 |
| Scots pine | 1.856 | 2.080 | +0.224 |

| 8-tree grove | before | after | delta |
| --- | --- | --- | --- |
| establishing, all hero | 1.422 | 1.710 | +0.288 |
| establishing, tiered | 0.871 | 1.078 | +0.207 |
| establishing, tiered, wind | 0.838 | 1.083 | +0.245 |
| wide, all hero | 0.908 | 1.170 | +0.262 |
| wide, tiered | 0.312 | 0.563 | +0.251 |
| wide, all mid | 0.449 | 0.709 | +0.260 |
| wide, all far | 0.290 | 0.543 | +0.253 |
| close, hero oak | 0.788 | 1.051 | +0.263 |
| close, hero birch | 1.240 | 1.526 | +0.286 |
| close, hero spruce | 2.077 | 2.311 | +0.234 |

Every Studio delta is under the 0.6 ms the spec allows. Toning each sample, round 3's change, is 0.05 to 0.12 ms of a Studio delta and 0.11 to 0.13 ms of a grove's, read against the same tables as round 2 left them (oak 0.688, cherry 1.013, maple 1.753, pine 1.958). The sky light's bake costs p50 0.138 ms, max 0.140 ms over 32 bakes, the same in three runs (`ibl::tests::the_bake_costs_under_150_microseconds`, run with `--ignored`; 0.127 ms before review round 1 split the sky's light from the ground's), and runs only when the row's sky, ground, sun, glow or valley sky changes: the haze's distance bakes nothing.

Memory: the float picture is 8 bytes a texel at each sample count plus two quarter-size glow textures, 81.1 MiB at 1920×1080 and four samples, reported as `post` in `ForestRenderer::gpu_bytes`. At more than one sample the tone pass writes the caller's own multisampled colour target, as the lit passes did on the base.

## Checks

- `cargo nextest run --cargo-profile ci --profile gate -p telperion-render`, after review round 3: 475 run, 475 passed, 16 skipped. Before round 1 it was 471 of 472: `prefix_lod::crown_coverage_is_preserved_across_prefixes` (European beech at prefix 0.06) failed at ratio 1.522 against a bound of 1.5, and fails on the base commit too, built in its own checkout and target directory, at 1.511. The test is not changed here. It measures the crown from drawn pixels, so it moves with the light, and it sits that close to its bound: since round 1 it passes, in every run made (six).
- The same suite on the branch's merge of master's #230 (fibrous bark, no conflict): 476 run, 476 passed, 16 skipped; one lit Scots pine still from the merged build was viewed, with vegetation p50 2.088 ms.
- `generation_limit_guard` 2 passed; `compile_size` 2 passed; `cargo fmt --all --check` clean.
- `npm run build`, `node scripts/artifact-budgets.mjs`, `npm run typecheck` clean; `npm test` 539 passed in 52 files; `npm run test:bindings` passed.
- `scripts/gate.py --full` was not run, by the parent's instruction; CI runs the full suite.

## Live pages

MergeFoundry's session browser offers `navigator.gpu` and no adapter, so the pages were proven with headless Chromium on the Vulkan adapter.

- `landscape.html`: `node scripts/test-landscape.mjs` passed at 256 trees, run again after each review round. In the last run: 0 errors, non-blank, moving rAF p50 16.7 ms and p95 16.8 ms, 10 Hero uploads in motion, 5 after the stop.
- `index.html`: `studio-live.mjs` passed, run again after each review round. 0 page or console errors on the lit Japanese maple, with the collider overlay on (188 capsules) and with one obstacle placed and its guide drawn; both overlays viewed, crisp over the toned tree. `npm run test:render` skips headless on this machine (no adapter under its flags), so it proves nothing here.
