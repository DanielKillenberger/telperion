# Rolled blade margins and felted undersides

18 Dec 2026. Compared with `7ab80d9497f1f8d73c7cdffbba374cf78c653574`. Code review reached SHIP on `a1d94bd95` and the subsequent harness review returned SHIP on `3b2cfddd8`. The operator chose Main Codex Astra 6.3 for implementation and Piniburger Gemini 4 Neon for review. The independent visual verdict belongs to the host.

## Margin roll

Run `cargo test --profile ci -p telperion-core --test margin_roll`. Both tests passed. The cross-section sweep covers −1, −0.5, −0.1, 0, 0.1, 0.5 and 1 at cups −0.35, 0 and 0.35. The central half matches the original coordinates. Both outer arcs turn smoothly, stay on their side and have no crossing segments. The blade validates through nested levels and the coarse cup starts from its original chords. A closed needle section ignores the new parameter. See [grazing views](ROLL.jpg), left to right then down.

## Gloss and felt

The [native sheet](FELT.jpg) shows upper, lower and grazing faces, left to right at 0, 0.25, 0.5, 0.75 and 1. Upper-face RGBA stayed identical across all five steps. Both underside views brightened at every step. The upper face retained its highlight. The native test uses a stiff lamina to isolate the margin from tip movement. The shader uses the existing grain and face normal. The generated Unreal include passed the canonical byte check. The C++17 smoke harness passed, including the new FFI getter.

The [UE 5.9 Vulkan control run](UE.jpg) passed the automated checks including 80.1 fps for the age-40 oak. After recooking graph 4.6, `scripts/ue-visual-qa.sh --skip-cargo --leaf-detail` produced the [same five densities](UE-FELT.jpg) on the Oregon white oak, age 40, seed 42. The underside lightens to a matte silver. The upper highlight remains in place. Unreal upper PNGs alternate between two hashes with matching endpoints. The 15 additional captures are excluded from the paired camera list.

## Botanical views

[Two seeds](SHRUBS.jpg) and [one blade from each family](BLADES.jpg) show rosemary, rhododendron and olive, top to bottom. The seed columns are 1 and 7. Blade columns show the upper and lower faces. These are in-memory study families. Rosemary uses a narrow blade with rolled green lips and a pale underside. Olive now shows separate, smooth lanceolate blades and their short stalks. The close-ups show material contrast more clearly than wax highlights. No new preset ships.

For the 33 native 1024×1024 PNGs, build the `leaf_felt` test with the ci profile. Set `FELT_GALLERY` to an existing directory and run its binary with `--include-ignored --test-threads 1`. The local path is `raw/gallery-final/`. The neutral grazing view is `roll-3.png`. Unreal controls and detail images are in `raw/ue-final/` and `raw/ue-felt-final/`.

### Evidence revision after independent visual QA

The first verdict vetoed the rosemary and olive sprays and requested active rolled leaves in both UE and Forest. The revised study uses a mixed crown (0.001 m² rosette capacity) so the generator places individual leaves at opposite stations. Rosemary is five years old with 19 × 3.6 mm blades and density 0.85. Olive is eight with 68 × 14 mm blades, 5 mm petioles and density 0.40. These changes apply only to the two shoot studies. Both rhododendron images and all six isolated blades retained the original SHA-256 values. The original roll and felt controls are unchanged.

[UE 5.9 Vulkan](UE-ROLL.jpg) and [Forest](FOREST-ROLL.jpg) show grazing, lower and upper views in columns. The rows are neutral, revolute and involute (0, −0.9, +0.75), with underside density 0.94. At −0.9 the green lip encloses the silver channel. At +0.75 the edge turns onto the upper face. The angles and lighting differ by engine. These comparisons test the direction of roll and the face assignment.

- Forest used the ignored `forest_roll` test and `shrubs` on an RTX 3080. All nine isolated shots and the first rosemary view asserted one batched Mid tree, exercising the on-demand material. The second rosemary view asserted one promoted Hero tree. Fine wood is less resolved at forced Mid. The eleven PNGs are in `raw/forest-roll-final/`.
- For live UE, the component accepts preset IDs. An isolated archive of 9a1338660 under `raw/roll-stage/` supplied three temporary copies of Ordinary to the FFI build. Only study values and capture framing differed. No revised presets or plugin binaries ship. All three used age 8 and seed 42, rosette leaf capacity 1, thickness 2.3, gloss 0.95, zero form and chroma variation, and front linear RGB (0.018, 0.078, 0.028). The 115 × 46 mm blade with 7 mm petiole, 16 axial and 32 cross segments, zero cup and curl matched the Forest geometry. The QA commandlet framed one unscaled instance at 100 cm with WPO off. Aim (0, 0, 106.1) cm, upper and lower offsets (±14, 0, 0) at 81° horizontal FOV and lower grazing offset (−5, 1, −12) at 53°. Each run recorded three successful captures and zero commandlet errors. Two Vulkan bindless warnings and the 512-byte image warning at teardown also occur in the standard control. Nine 1280×720 PNGs are in `raw/ue-roll-final/`.
- The original production code, package sizes, dormancy comparisons and single post-specialization ABBA remain unchanged. The host accepted the 3 µs Forest increase for this draft given the 7–9 µs within-pair spread.

## Tree Studio

Neither the session browser nor stock headless render harness provided an adapter. Those attempts were inconclusive. Chromium with the landscape harness hardware flags reported Ampere, fallback false. [Studio](STUDIO.jpg) settled on the desktop and was checked at 1280×900, 390×844 and 375×812. [All Traits](STUDIO-LEAVES.jpg) changed the displayed leaf at margin roll −0.9, then pubescence 1. See `raw/studio-*.png`. The direct asynchronous renderer test `streamed_felt_tracks_live_undersides` passed.

## Zero-value controls

The current `artifact_digest` example replaces the historical `space_hash` example absent from this checkout. SHA-256 of its consumer-visible output matched between the two builds for each catalogue entry at seed 1 and the preset age.

```
date-palm 32d8c95626a7b611ee59b07738fc16cdfaf9ad3d4c1668d60b0cce0192fcf083
european-beech 646080e1c5a4cb6ee2a9aa68a509a3bba28914a35ce8a65fa4a2b54e4aefc4a8
japanese-maple 475e3e903f0274f224e5013d46db969d3ee8282a987c5219cc8fa3685bf2e61e
laurelin 7a6b08edf25453cb27421aaea04aced4a9c3b7aaf225d3a973e3936f35126aca
norway-spruce 74f16d64fbbc417f84e94419899d10b536ea2a2684fcaa362a0e16e678be21c9
ordinary 1ce7577c984e9c852fceb23e3925ef7a50f0bfc26b8984e6861d7bd2ef65c9fe
oregon-white-oak 34216558dd5763f3777832c5cb2d705647ede7850f879dec69da2ede89b67bdb
scots-pine dd5f2ecdbce99828797831e44d33eb35f77c9a051c4715d38a64fc40920887bc
silver-birch 005a2e67545c70cf5690978714e766d7a85b4df8c72b0c1fa2eeb1c6afd0b24c
telperion 858372b981a168d7cc3c03488864534bfe96221f0952d8daa523ebc4918ec1fa
weeping-willow 36af030e91783e52e81fb5b6da6203b45a48a7fe2df2cdb7e741e9dc1742b952
yoshino-cherry 84cc0a99c6dad43294dc3f0f4ec1b3aad3c9cf6b952fd21aa179da857ac46162
```

## RTX 3080 timing

One final locked Vulkan ABBA block after forest specialization, driver 620.85.02. The GPU lock was acquired outside the 8 GB, two-thread scope. A is the base and B the reviewed shader. Hero uses `headless --preset oregon-white-oak --seed 1 --size 1024x1024` with 120 measured frames per leg. Forest uses the eight-tree `forest_grove --no-stills` establishing-tiered row at 1920×1080. Values are total GPU p50 in milliseconds. The change compares the median of each pair of leg medians.

| View | A1 | B1 | B2 | A2 | A | B | Change |
|---|---:|---:|---:|---:|---:|---:|---:|
| Hero | 1.8601 | 1.7116 | 1.7170 | 1.7234 | 1.79175 | 1.71430 | −4.32% |
| Forest | 2.767 | 2.769 | 2.778 | 2.774 | 2.7705 | 2.7735 | +0.108% |

Forest exceeds the requested 0% limit by 3 µs. All four [Hero controls](CONTROL.jpg) have PNG SHA-256 `7794fed864dc70c0ea784b557c5a429d87b7632b1e6aceb7e13d0e0f5aeeaeec`. Earlier runs with a dynamic forest branch measured +1.57%, +0.65% and +1.07% for Forest. The specialization compiles the felt shader on demand and shares it across ordinary, fading and mirror passes. The final block is in `raw/final/`.

## Checks

Both guards passed, as did package build, artifact budgets, type checking, 674 JavaScript tests, and Rust formatting. Wasm is 1,322,571 bytes and three.js is 15,973 under unchanged limits.

The no-geometry suite passed 183 tests. The full gate on 6cac7bbe2 ran 1,395 Rust tests in 977.365 s, 1,388 passed and seven failed. The frozen geometry fixture now asserts zero for the new missing field before checking every original field. Its focused rerun passed. All six renderer failures reproduced with unmodified assertions on an isolated ci-profile build of 7ab80d949 with its own target directory.

| Check | Same result on base and branch |
|---|---|
| Grazing oak at half resolution | Mean 2.965222, p95 12.75 |
| Felled log | 0 left, 350 right |
| Fresh close-view sizing | 62,438 demand |
| Lower lobe | 0.82 |
| Oak prefix quarter coverage | 0.06326 versus 0.04412 |
| Thinned crown | 0.0511 versus 0.0395 |
