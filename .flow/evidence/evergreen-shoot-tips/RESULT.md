# Evergreen shoots on 18 Dec 2026

Tested against e33c4a721 on the operator’s RTX 3080. The operator selected Main Codex Astra 6.3 high to implement and Piniburger Gemini 4 Neon high for code review.

## Shoot and root crown

Seed 7 of the European beech rosemary overlay, age 12, margin roll −0.95 and underside pubescence 0.88, had 26,517 sprays and a lowest seat at 27.74 mm. The initial overlay failed with InvalidInput("unknown family parameter"). The new overlay passed. The basal-only sweep at 0.15, 0.25 and 0.35 retained 26,019, 25,231 and 24,573 sprays. All packed transforms above half height matched including multiplicity. The prefix distribution strides by the surviving count, so the comparison sorts both sets. Twig-layer tests check intermediate taper, untouched connected joints, exact plan and prediction counts against placement and a tree with no annual retention.

[Individual leaves](BLADES.jpg) and [composite sprays](SPRAYS.jpg) show Hero tip, Forest tip, Hero base and Forest base from top to bottom. Left to right the parameters are (0, 0), (0.5, 0.175) and (1, 0.35). Full-size 1024 × 1024 PNGs remain locally under raw/single and raw/full respectively. The first study uses the five-year single-blade settings from leaf_felt. The second retains the original dense spray grouping. Smaller terminal foliage exposes the growing wood beneath it. The soil views show individual bare canes and smaller sparse foliage above. Composite leaves remain crowded in the original study, making individual tips harder to see. No study ships as a preset.

Build the evergreen integration test with the ci profile and run its binary with --ignored, setting EVERGREEN_DIR to the output directory and SINGLE_BLADES=1 only for the five-year study. Use the GPU lock outside the two-thread heavy queue. Forest uses add_tree_streaming and verifies promotion. The common gallery settings on base and the first branch build produced four byte-identical dormant PNGs under raw/before and raw/carried. The final views hide Hero’s scale figure. GPU work at zero is unchanged by construction, with identical generator output and no changes to shaders, GPU input layout, draws or dispatches. No before-and-after GPU timing claim is made. Independent review flagged two pointed bare shoots in the first dense study. The revised sheets above show the [corrected ends](../evergreen-apex-coverage/RESULT.md). The original leaf cards still look angular under magnification.

## Studio

The cockpit had no WebGPU adapter. Desktop Chromium in headless mode sometimes returned no adapter and sometimes showed only the backdrop even after the renderer reported instances. Those captures are inconclusive. The standalone harness passed on the RTX 3080 using the bundled Chromium 1243 headless shell with RENDER_HEADLESS=1, CHROMIUM_EXECUTABLE pointing to chrome-headless-shell and BROWSER_URL pointing at the Vite site. It checked 11 listed presets, changes of age, whole, bare and leaf views, two timing and two orbit sessions. Both 601-frame orbits held a 16.70 ms wall p95 and 16.80 ms worst frame. The oak still timing was contended. The optional soak was off and the software adapter was refused as expected.

[Studio](STUDIO.jpg) shows the 12-year stress recipe at the default and at (1, 0.35), then the latter at both phone sizes. The desktop count moved from 26,517 to 24,593. This differs from the basal-only count above because the emerging leaves tuck along their spans before the shedding decision reads their height. The new view opens up the lower canes. The existing scale figure is partly visible at the right edge. The stills come from Playwright Firefox 155 build 1543 with WebGPU enabled and software page compositing. The WebGPU adapter reported isFallbackAdapter false. The Firefox process appeared on the RTX 3080 in nvidia-smi. The PNGs are in raw/ff.

## Package and catalogue

The first build grew by 5,617 B. The catalogue entry sorting network alone occupied 13,817 B in twiggy. Direct sparse indexing preserves ascending first-error order and brought the first draft to 1,310,535 B, down 12,036 B. Checking coverage on the revised draft brings the packaged Wasm to 1,314,327 B, down 8,244 B from base. Three.js remains at 15,973 B. All nine catalogue identity tests passed including the deliberately malformed rows on wires 61, 433 and 434. The four text digests reflect the additional schema rows. Both guards pass after classifying the two shedding-zone comparisons as parameter checks.

The type check, 674 JavaScript tests and 183 geometry-free library tests passed. The host deferred the full local gate to integration to avoid five concurrent Rosemary builds competing for the desktop. The independent visual verdict remains with the host.

## Review fixes

A bent single-internode shoot can carry its foliage one chord behind the woody apex. Expansion now marks the bearing chord and tapers only the free end. Frond axes and bases attach first, so a joint with an attached axis retains its radius. An expanded tree keeps its existing taper when handed back. A structure-only request validates the parameter before mutating radii. Opposed leaf and shoot directions at half share use the shoot tangent if their sum vanishes.

## Native SHA-256

Both builds gave the following artifact_digest output hashes at seed 1, preset age.

    oregon-white-oak 34216558dd5763f3777832c5cb2d705647ede7850f879dec69da2ede89b67bdb  -
    norway-spruce 74f16d64fbbc417f84e94419899d10b536ea2a2684fcaa362a0e16e678be21c9  -
    scots-pine dd5f2ecdbce99828797831e44d33eb35f77c9a051c4715d38a64fc40920887bc  -
    japanese-maple 475e3e903f0274f224e5013d46db969d3ee8282a987c5219cc8fa3685bf2e61e  -
    european-beech 646080e1c5a4cb6ee2a9aa68a509a3bba28914a35ce8a65fa4a2b54e4aefc4a8  -
    silver-birch 005a2e67545c70cf5690978714e766d7a85b4df8c72b0c1fa2eeb1c6afd0b24c  -
    weeping-willow 36af030e91783e52e81fb5b6da6203b45a48a7fe2df2cdb7e741e9dc1742b952  -
    date-palm 32d8c95626a7b611ee59b07738fc16cdfaf9ad3d4c1668d60b0cce0192fcf083  -
    yoshino-cherry 84cc0a99c6dad43294dc3f0f4ec1b3aad3c9cf6b952fd21aa179da857ac46162  -
    telperion 858372b981a168d7cc3c03488864534bfe96221f0952d8daa523ebc4918ec1fa  -
    laurelin 7a6b08edf25453cb27421aaea04aced4a9c3b7aaf225d3a973e3936f35126aca  -
    ordinary 1ce7577c984e9c852fceb23e3925ef7a50f0bfc26b8984e6861d7bd2ef65c9fe  -

## Wasm SHA-256 and bytes

Seed 1 at preset age, concatenating typed arrays in structure, surface and foliage. Both builds read the same recipe with both new properties omitted.

    oregon-white-oak e6c8b45a4ded47a5903c81d77246a17fcda7ac9a90f61520142317dbe3a58d84 9060988
    norway-spruce 592a47cca1e28eaea8daa3a9d282a3a3da96f5277bc65edecd3c165aadb65c45 33388932
    scots-pine 53f66e01a58ee3fafe7283677caf94f6c8804668b076a15645e33210112d3007 49389024
    japanese-maple a118cffec79b396e4a98858c3fc2ead57948c62cff939f8c37bf176e6e18ea59 28058744
    european-beech 5f3f6148c41e31748caa1ced46d70342c08a432456896429d75867dbc8071cee 46327912
    silver-birch ec27310d4f15e04f6a4ab7a7f1a5bfdf60aebfc1991b84c5a454c8f6e98bcb5a 25691524
    weeping-willow a3f043ab211d0dd8117e8634c5b9b59050435ccb96a2d55f831e3f671ee06a60 31951544
    date-palm 18c1da7fb858365138a341216b4965bd2cb494246e44a69929b8efbc5485e33d 4799736
    yoshino-cherry 34ec6c12b02d9a44d0a8dae29d56e8fd319f7e2c927c3dffa2c6206b6995b9a3 15289772
    telperion 074255c0b2fc1fc7d6eeda7524efc3a79a959e69b7a4b7d4a647186ff5ef12f2 207037336
    laurelin f20cd1edd63f26f5e15822878a5f48373b7a4eea1e353be3f90997c01ccfd0b0 234650168
    ordinary 0e06515c506841df1c118b47e69eb37e4530dc482911d61ccba91a6fb99032cb 14162104
