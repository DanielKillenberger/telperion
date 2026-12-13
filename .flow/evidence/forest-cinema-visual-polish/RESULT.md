# Valley cinema · 13 Dec 2026

The 1,024-tree native run passed both G3 budgets. The RTX 3080 averaged **15.2315 ms GPU** across eight 1920×1080 keyframes and peaked at **1,035.73 MiB** of settled renderer allocation. The Chromium streaming result is **inconclusive**. Neither MergeFoundry nor the stock headless landscape harness obtained a hardware WebGPU adapter.

## Native run

Base `132ce8f32` includes PR #224. All GPU work used `flock /tmp/telperion-gpu.lock`. After checking the eight-tree views, ran the stock CI-profile `forest_flythrough` example once with `--keyframes .flow/evidence/forest-cinema-visual-polish/raw/valley`, under `telperion-heavy 8 --threads 4` with `WGPU_BACKEND=vulkan` and `VK_LOADER_LAYERS_DISABLE=~implicit~`. The run grew 1,024 unique trees with 16,444,972 coarse leaves and used the standard cinema grade and streaming Hero policy.

| Flight time (s) | 0.5 | 4 | 8 | 11.5 | 14.5 | 17.5 | 20.5 | 24.5 |
|---|---|---|---|---|---|---|---|---|
| Timed draw (ms) | 5.146 | 8.036 | 14.525 | 18.750 | 21.935 | 18.021 | 21.486 | 13.953 |

Each sample is the example's third timed draw at a settled pose. Four exceeded 16.7 ms. The mean has 0.2685 ms of headroom. Memory is the maximum reported by `gpu_bytes().total` across these poses, excluding driver allocations and intervening transients. No browser frame-rate claim follows.

## Images inspected

- [Five moods and a second summer view](moods.jpg). The same creek camera shows cool spring mist, warm summer sun, copper foliage reflected in the creek, bare winter branches and a low blue storm deck. The far bank remains legible through the mist. The storm has the least contrast in shaded ground cover.
- [Before and after, left and right](comparison.jpg). Both rows compare 1920×1080 source frames. The original angular fronds hid the root flare. The new fronds have three pairs of narrower pinnae and taper down near the collar. Early testing exposed a second issue with dark streaks in the litter. Two scales of moss and soil detail now separate the base from the ground without a black ring.
- [Eye at 1.7 m above terrain](eye.jpg). Fissures are legible into the flare, with no visible gap at the soil. Nearby fern outlines still resolve as triangles in close views. A blade crosses the front root.
- [210 m spruce detail](distance.jpg). Left to right, original summer, updated summer and winter. The leader is sparse and the stem is visible. Green needle clusters persist around it. An indicative count of green pixels (G exceeds both R and B by more than 2 on an 8-bit scale) in the same 80×66 crop at (920,504) is 73, 74 and 245 respectively. Lighting differs in winter. The geometry and optical-area tests provide the controlled parity checks.
- [All eight full-forest views](valley.jpg). The opening and return separate layered ridges, with low-angle glare softening the right skyline. The descent shows the trail, open groves and some thin conifer crowns. In the four creek views the sky and bank reflect along the channel, lit birch bark stands out and the ground stays connected to the trees. Fine twig silhouettes are still sparse against the sky. No separate lake or cut-stump scene was available in this eight-tree harness. Those views remain for goal integration.

### Small-scene recipe

The temporary probe used the example's `add_tree_streaming`, refiner, grade and timing path at 1920×1080. It used the first eight landscape specs with the eighth assigned to the existing ridge stand at age 38 to put an evergreen in the sample. The comparison ran first on the base, then on this branch. The raw PNG directories are `raw/before`, `raw/after`, `raw/eye` and `raw/valley`. The JPEG sheets preserve the judged images in Git.

The first two cameras are flight times 14.5 and 17.5 s. The collar camera is offset (1.5, 1.94, −1.8) from the first tree, aimed 0.58 m above its origin. The additional eye view uses (1.25, −1.7) in XZ and the measured terrain height there plus 1.7 m. The distance camera looks from (210, 6, 0) to (0, 8, 0) relative to the eighth origin with terrain and undergrowth removed to avoid intervening ridges. The next four frames return to 14.5 s with spring, autumn, winter and storm. The last frame repeats the isolated spruce in winter.

## Controls and checks

Rust uses `landscape::ForestMood::preset(name)` then `ForestRenderer::set_mood`. Web uses `setMood(name, season?)`. The names are `spring`, `summer`, `autumn`, `winter` and `storm`. Phase 0 is green, 0.5 full autumn pigment and 1 winter. An explicit phase overrides the preset. Applying a scene row alone controls lighting and wind. The season remains in effect until the next mood change.

The host approved using the existing scene contact vector's spare components for pigment, wetness and frost. The batch table carries leaf scale in the unused forward-height lane after frame sync. The inverse height still drives wind. Carry `ForestTree.deciduous` and the same value's bits in material `atlas_layers[2]` through worker packing. The winter factor follows the grower's one-to-four-year retention ramp. Leaf, mirror and shadow geometry scale together. This is continuous display of a grown tree, with no changes to its growth history.

| Check | Result |
|---|---|
| Formatting and whitespace | Passed |
| Generation limit and compile size | 2 passed and 1 ignored each |
| Shader filter | 8 passed, 2 ignored (dump and release Tint) |
| Mood and landscape | 3 mood checks included in 33 passing landscape checks |
| Undergrowth | 4 passed |
| Render conifer and core optical-area and distance tests | 2 render and 2 core passed |
| Forest continuity | 5 passed, 4 Heroes during motion, stopped MAD and jump zero, no prewarm shadow changes |
| Generator and renderer Wasm, typecheck | Passed |
| MergeFoundry and headless Chromium | Inconclusive. ANGLE reported Vulkan device creation error −3. Software fallback excluded. |

The streaming mood test keeps light and wind fixed. Deciduous pixels change through green, amber, partial loss and bare winter, then return exactly. The five-year foliage case stays pixel-identical throughout. An initial comparison included the second tree's independent spawn fade. The test now checks that the fade has finished before changing season.

## Friction

The first native device creation failed even though Vulkan listed the RTX 3080. The explicit Vulkan run with implicit layers disabled succeeded. The browser failed on the stock harness, bundled full Chromium and system Chromium. Record both as host setup observations. A browser adapter preflight would avoid unnecessary launches. No desktop services or drivers were changed.
