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

[SHA-256](DORMANT.sha256) records the common result of `artifact_digest <preset> 1` on both builds for all twelve catalogue entries. Both guard suites passed. The packaged Wasm measured 1,319,229 bytes against the unchanged 1,338,000 ceiling.

[Wasm SHA-256](WASM.sha256) lists each seed-1 digest and byte count for the typed buffers in the structure, surface and foliage response. All twelve matched the pre-change Wasm with the new property omitted. [Dormant controls](CONTROLS.jpg) compare ecb802efa (left) with the branch (right). Oak seed 1 and Hazel seed 7 with basitony enabled and spread omitted each gave identical 1024 × 1024 PNGs on both builds.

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

The five focused stool tests passed after the contracts review. Studio pruning pieces now begin at the same cane feet as the surface and stem volume. The surface root plate stays flat, including when aerial roots are present. A dormant shrub with aerial rooting never calls the ground callback. Cambial relief and branch shoulders fade from the shared socket as the cane roots.
