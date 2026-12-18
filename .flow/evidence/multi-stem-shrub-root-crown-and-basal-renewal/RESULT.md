# Root-crown renewal on 18 Dec 2026

Main Codex Astra 6.3 high built against ecb802efa. Daniel selected Piniburger Gemini 4 Neon high for independent code review.

## Development and parity

The European beech overlay in `crates/telperion-render/tests/common/stool/hazel.json` grew to 15 years on seed 7. The paired core probe kept the underlying beech root plate. Annual growth matched direct posed bases and tips at all six settings with carbon and stock errors below 1e-9. Eleven living renewal axes at full spread came from different years. The first cane and its siblings carry their own mechanical loads at grade.

| Spread | Central section, cm² |
|---|---:|
| 0 | 279.07 |
| 0.10 | 275.05 |
| 0.25 | 260.72 |
| 0.50 | 206.72 |
| 0.75 | 172.86 |
| 1 | 94.75 |

The slope probe used local height 0.12(x−z) and a level control. Independent pivots stayed within 0.5 mm per axis through 90 wind steps. The Forest full upload retained the Hero packed point for each cane with less than 1 mm error from the original. The device test compared 37,312 Hero vertices on the slope against CPU tessellation, maximum coordinate difference 0.000000477 m. Async streaming promoted four trees in motion and the post-stop jump fraction was zero.

## Inspection

The ignored `capture_spreading_stools` and `capture_streaming_shrub` tests write to STOOL_GALLERY_DIR. This run used `raw/gallery-final/` on the RTX 3080 with 1024 × 1024 PNGs. The three test overlays illustrate habits and are not calibrated species presets.

- [Shrubs](SHRUBS.jpg) pairs whole and bare views of rosemary, hazel and rhododendron on seeds 1 and 7. [Two more rosemary seeds](ROSEMARY.jpg) show the older canes close together on 13 and separated on 42. The initial leaf-rank layout aligned the canes on two sides of the trunk. Crown buds now take their own keyed azimuth. Young canes remain finer than established leaders.
- [Hazel sweep](WALK.jpg) reads in row order. The shared foot narrows and separates, with each new axis standing on soil.
- [Forest and Unreal](ENGINES.jpg) shows the streamed mesh arriving and a UE 5.9 offscreen Vulkan capture. A temporary staged SetPreset fixture applied the same Hazel overlay through the FFI parameter buffer. UE reported 423,338 wood vertices, 690,602 triangles and 14,175 leaves. All 13 UE captures were inspected. The oak pixel verifier does not apply to a custom shrub.
- [Studio](STUDIO.jpg) rendered the same recipe with 60% wind and 14,175 foliage instances on desktop and two phone sizes. The session browser lacked WebGPU. Headless Chromium with Vulkan reported NVIDIA Ampere, non-fallback.

## Dormancy

The native digest list below records the common result of `artifact_digest <preset> 1` on both builds for all twelve catalogue entries. Both guard suites passed. The packaged Wasm measured 1,320,940 bytes against the unchanged 1,338,000 ceiling.

The Wasm digest list below gives each seed-1 digest and byte count for the typed buffers in the structure, surface and foliage response. All twelve matched the pre-change Wasm with the new property omitted. [Dormant controls](CONTROLS.jpg) compare ecb802efa (left) with the branch (right). Oak seed 1 and Hazel seed 7 with basitony enabled and spread omitted each gave identical 1024 × 1024 PNGs on both builds.

The first full run exposed two catalogue test constants for 427 entries ending at 429. The exact checks now require 428 entries ending at 430, retaining the three retired vacancies and all uniqueness assertions.

## First review

The first slope probe checked centre points before tessellation. The surface emitters could still clamp a downhill stem to the global plane. After fixing clearance, the CPU mesh includes a cap centre within 1 mm at each local foot, and the Hero device probe compares emitted positions on the same slope. Forest readback on the RTX 3080 held the start rings of 12 mm and 60 mm radius stems at −48 mm elevation within 1 mm on both coarse and detailed uploads. The birth test now checks the source segment, too. Old-wood buds, aerial roots, voxel splats, flare and bark distance use the local attachment. The ten focused catalogue tests and both guards passed.

## Reproduction and follow-up

Build the render integration tests under the ci profile. With STOOL_GALLERY_DIR set to an absolute directory, run the basitony_multistem_gallery binary with `capture_spreading_stools capture_streaming_shrub --ignored --test-threads=1`. The final local directories are `raw/gallery-final/` for all 28 stills and `raw/ue-final/` for Unreal. The streamed Mid view is visibly sparser than the promoted Hero view. Rosemary seed 7 retains a dominant mature leader alongside juvenile stems. These examples show the root habit, not a new species catalogue.

A follow-up checks that a sloped build preserves old-wood bud sites, including seats below the central plane. The attachment surface and wood sweep now share the same distance calculation. The central surface plate always uses the same flat layout, including when aerial roots reach local soil. An intermediate shared callback build saved 19,241 packaged bytes by removing a second copy of the layout routine. Final SHA pairs also matched after this correction.

## Baseline renderer checks

The following failed with identical diagnostics in the local workspace gate and isolated ci-profile builds of ecb802efa (the branch point) and 4cea34422 (master when the baseline comparison started). Both archives used dedicated target directories and unchanged test assertions.

| Check | Observed on all three |
|---|---|
| Grazing oak bark | Mean 2.965222, p95 12.75 |
| Felled log | 0 left, 350 right |
| Close-view sizing | 62,438 demand |
| Batched Mid trees | 15 draw calls |
| Lower lobe | 0.82 |
| Oak prefix | 0.06326 versus 0.04412 |
| Thinned crown | 0.0511 versus 0.0395 |

The five original stool tests passed after the contracts review. Studio pruning pieces now begin at the same cane feet as the surface and stem volume. The surface root plate stays flat, including when aerial roots are present. A dormant shrub with aerial rooting never calls the ground callback. Cambial relief and branch shoulders fade from the shared socket as the cane roots.

## GPU timing after the slope fix

The 1024 × 1024 oak seed 1 dormant control on an RTX 3080 used eight conditioning frames, eight warmup frames and 120 timed frames per leg. A is ecb802efa, B includes the grounded Hero and Forest shaders at 135526a4a. The subsequent terrain, attachment and pick corrections leave the shaders unchanged. The schedule fixed three Hero blocks, ABBA, BAAB, ABBA. Only whole blocks with all four timings valid counted. The first attempt at the third block reported a p95/p50 of 7.4 on one leg and was discarded in full. All 16 PNGs had one digest.

| Total GPU p50 in ms | A | B |
|---|---|---|
| Hero block 1 | 1.8954, 1.9123 | 1.9167, 1.9131 |
| Hero block 2 | 1.7572, 1.9185 | 1.9190, 1.9182 |
| Hero block 3 | 1.9144, 1.9192 | 1.9169, 1.9190 |
| Forest eight-tree establishing-tiered, ABBA | 2.755, 2.759 | 2.760, 2.738 |

Hero median 1.91335 → 1.91755 ms (+0.220%) misses the threshold. Forest 2.757 → 2.749 ms (−0.290%) meets it. The earlier shader before the slope correction measured +0.071% Hero and −0.507% Forest, with three contended Hero blocks excluded.

The full gate ran 1,375 tests in 1,450.429 s. Nine failed, including the two catalogue assertions since corrected and the seven reproduced on both baseline archives above. The no-geometry check passed 183 tests. Both guards passed after retiring the inventory entry for the old absolute soil test.

## Final follow-up

Piniburger identified one more slope case. At 0.25 spread the cane feet use half of the local grade. A standalone test caught aerial roots targeting full height at that point. Both now use a common height lookup. Hero computes the four run flags once per cluster, preserving the emitted record format.

The follow-up freezes the same three Hero blocks and the first eight-tree Forest block before timing. Only an invalid four-leg block can be discarded, with at most three attempts per block. The host requested focused checks and hosted CI in place of a second full local gate. The first local run also passed all 670 JavaScript tests and type checking.

All three blocks were valid on the first attempt at c1a523d06. All twelve oak PNGs shared the previous control digest. Forest improved, and the Hero increase exceeded the requested zero and the host’s 0.25% draft threshold.

| Total GPU p50 in ms | A (ecb802efa) | B (c1a523d06) |
|---|---|---|
| Hero ABBA | 1.8386, 1.8396 | 1.8493, 1.8488 |
| Hero BAAB | 1.6919, 1.7567 | 1.8463, 1.8417 |
| Hero ABBA | 1.8419, 1.8378 | 1.8429, 1.8437 |
| Forest ABBA | 2.772, 2.758 | 2.754, 2.758 |

The median of the six Hero leg medians was 1.8382 → 1.8450 ms (+6.8 µs, +0.370%). Forest was 2.765 → 2.756 ms (−0.325%). No block was discarded. The per-cluster flag move did not demonstrate a speedup. No additional timing was attempted.

Formatting, both guards, six core tests, six device/stream/gallery checks and the package and size checks passed. All 28 files in the new gallery matched the inspected 1024 × 1024 PNGs byte for byte. All twelve native digest and twelve Wasm digest pairs matched. The local full-resolution paths are listed in `raw/PNG-PATHS.txt`.

### Timing breakdown and decision

The host accepted the measured difference for the draft and asked for no further timing attempts. Both Hero comparisons exceed the literal zero target. Most of the final increase appeared in the unchanged vegetation draw. The measurements do not establish its cause. Each cell is a median of per-leg medians. Component deltas need not add to the median total.

| Hero comparison | Component | A, ms | B, ms | Difference, µs |
|---|---|---:|---:|---:|
| First | Wood surfacing | 0.58730 | 0.58815 | +0.85 |
| First | Vegetation draw | 1.3138 | 1.3179 | +4.1 |
| First | Selection | 0.0110 | 0.0110 | 0 |
| First | Total | 1.91335 | 1.91755 | +4.2 |
| Per cluster | Wood surfacing | 0.5869 | 0.5874 | +0.5 |
| Per cluster | Vegetation draw | 1.2390 | 1.2457 | +6.7 |
| Per cluster | Selection | 0.0108 | 0.0110 | +0.2 |
| Per cluster | Total | 1.8382 | 1.8450 | +6.8 |

The final `dist/telperion.wasm` measured 1,320,940 bytes and `dist/three.js` measured 15,973 bytes. The repository no longer contains the historical `space_hash` example mentioned by the retention guide. The native `artifact_digest` and packaged Wasm comparisons below cover the same twelve catalogue entries before and after.

### Native SHA-256

```text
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
```

### Packaged Wasm SHA-256 and buffer sizes

```text
oregon-white-oak cff0cab0be2cd8a9111c868f607d329c5a0e3478c95a96b8d0687f534a21c185 9060988 equal
norway-spruce dd096a1fafa165fbaccb9ad69e608d4e8a6530d3978eea1c5cff88d09edf18a0 33388932 equal
scots-pine 13153874d88ba607522e4c676382132f3f599dbf897ed7e6e73e28ce9a54e606 49389024 equal
japanese-maple 9be1ec18907ab9c0bb9aa5dec9b800c49ee2bfa5520d7d8dcaae39516f8b455b 28058744 equal
european-beech 539d276297207f7b40241d88c98b12ade3c907dac52fd0a831e72b5180259c5d 46327912 equal
silver-birch 84b9c2a1ef9f67caadd9a0615915c5705ef6a4350bdd9f839096e3e06cd9e20e 25691524 equal
weeping-willow 03fb146143df12f5c7a8ff249138056abbe1fb42872b404d01671985ea8d8b61 31951544 equal
date-palm 0e846e67ea71f114788fb157a4f2bf414af598cbe1d15ccb44fc4d31fcc929b4 4799736 equal
yoshino-cherry 07707f4df7831c2f26cdc1a593d5829adbc5d8dfeb9dd5af203eae958f3b9c4e 15461576 equal
telperion 12c0407b94a6a4f087ab4f4cc7c3b4976d350871bfe797532cec1e12949ccfdd 207780376 equal
laurelin 2d3a925df6f9c50c12954c30de004da4d02bfb90e34bc704506a2a70fb1e14a5 235381172 equal
ordinary b2c6dedd6b33f9543055bf1f958c3575884547274e434a5abe84740c1814f910 14162104 equal
```

## Final checks

Piniburger Gemini 4 Neon returned SHIP on c1a523d06 in round four, confirming S6 resolved with no open findings. After the final shader and terrain changes, `npm test` passed 670 tests in 60 files. `npm run test:dist` passed 33 builds, all eleven public presets at seeds 1, 7 and 42, plus the memory refusal and recovery, wind, Three.js and field checks. The twelve-entry native and Wasm comparisons also include Ordinary, which remains available by ID outside the eleven-entry public list.

The first hosted render job failed to compile the new packing test after #285 added a third argument to `pack_tree_curve` on master. The test now invokes `pack_detail_tree_curve`, the same full-wood packer with real shoot links. Its signature matches on both revisions. The focused flat and sloped upload comparison passed with all assertions unchanged. This correction changes no product code.

The next renderer run passed 572 of 573 tests. The existing synthetic sapling test builds two unbranched, parentless runs. The private page now marks both ends as live. This follows the same cane classification used in the CPU mesh and both uploads. The local focused test reproduced the missing second terminal bit in the expectation. Adding the second terminal bit and its shoot flag to the expected data kept the full point and segment comparisons. All three focused sapling, crown and mixed-root tests passed. The seven baseline failures are separate and their checks remain unchanged.
