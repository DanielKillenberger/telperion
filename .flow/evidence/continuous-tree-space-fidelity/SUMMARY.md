# Stage 0 proof

On 12 Dec 2026, the native headless example built with the ci profile on 7f09dbab8 and the first integrated renderer produced 13 byte-identical PNGs on an RTX 3080. Each run uses one tree, 768×768, 4 samples, seed 7, age 16 (an explicit small-tree override), no figure. The files stay local in [raw/baseline/](raw/baseline/). Run the same headless example with the following settings to reproduce.

| Suffix | View | Camera | Scene |
|---|---|---|---|
| bark | bare | distance 0.55, elevation 0, targetHeight 0.08, azimuth 90 | default |
| junction | bare | distance 2, elevation 0, targetHeight 0.37, azimuth 105 | default |
| backlit | leaf | elevation 0, azimuth 15 | sunAzimuth 195, sunElevation 20 |
| smoke | whole | default | default |

Use silver-birch, oregon-white-oak, norway-spruce and european-beech for the first three rows and date-palm for smoke. File names are `<preset>-<suffix>.png`. The bark views resolve the stem, junction views show lateral attachments, leaf views isolate the element against the light and the palm shows the whole tree. These are comparison poses, with no mature-species fidelity claim.

## Verification on 6e51bfe46

All 13 final PNGs were byte-identical to the base again (`diff -qr raw/baseline raw/final` returned zero). The 8 GB, four-thread queue ran these checks with the ci profile.

| Test | Passed | Ignored | Failed |
|---|---:|---:|---:|
| generation_limit_guard | 2 | 1 | 0 |
| compile_size (also part of lib) | 2 | 1 | 0 |
| conformance | 5 | 1 | 0 |
| telperion-render lib | 225 | 3 | 0 |
| forest | 11 | 0 | 0 |
| forest_continuity | 5 | 0 | 0 |

The library tests include CPU bake interface inspection, streamed layer reuse through the worker codec and clear, and WGSL layout and source coverage. The first library pass caught missing shader registration, now fixed. Streamed replacement checked 5,592,400 neutral bytes, 8,388,600 after a bark split, 11,184,800 after both splits, and 5,592,400 after clear. These are allocated RGBA8 texel bytes.

Three Main Codex gpt-6.3-astra high reviewers found two issues. The fix carries the 24-byte blade descriptor over the private version 2 worker wire and exposes materialAtlas in browser memory JSON. Re-review returned SHIP. The native example log lines include the atlas in the total without itemizing it. This remains a reporting nit outside the API contract.

## Browser

The built-in browser had no WebGPU adapter. Scripted Chromium with Vulkan ran landscape.html at 1280×720, 256 trees. On the final code it showed partial growth, 10,120 updates, 256 mature trees, 37 compactions, growth p95 33.3 ms and zero errors. The first tree arrived after 811 ms. Motion reached 16 Heroes and 38 uploads. **The motion check failed** at 66.7 ms p95 against 55 ms. The first integration passed at 16.8 ms, but its motion sample ended at tour time 25.60 s with three Heroes and seven uploads versus 22.15 s on the final run. The camera advances during growth, so these are different loads.

A paired 256-tree benchmark to isolate the tour segment was terminated (SIGTERM) while waiting for queue admission. There is no matched timing comparison or attribution of the missed frame budget. No 1,024-tree capture was attempted.
