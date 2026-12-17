# Cambial burls and compression wrinkles

Compared b309cfea83778248f08304e408002aaedb9d0105 with revised production head 3d3fa7493819c31cf46c72cac7824ddf6c1cdd22 on 17 December 2026. The [spec](../../specs/cambial-burls-and-compression-wrinkles.md) records the approved mechanism and controls.

## Paired images

The gallery contains 60 pairs of 1024 × 1024 PNGs. The local manifest `raw/PNG-PATHS.txt` lists all 120 absolute paths. Use the ignored `burls` tests of `umbellate_crown_release_gallery` in both checkouts with separate Cargo targets. Copy only the gallery driver and module declaration onto the base. Set BURL_DIR to the absolute raw/before directory first, then raw/after. The second run reuses the base camera files. Both require an RTX 3080.

- [African](african-tree.jpg) and [Madagascar](madagascar-tree.jpg) have seeds 1, 7, 13 and 42 down the rows. Columns are whole before/after and bare before/after. These are the gallery families at storage 12, focus 0.50 and 0.92 respectively, and African basitony zero. Crown form, branch placement and feet read consistently at whole-tree distance.
- [African collars](african-collar.jpg) and [Madagascar collars](madagascar-collar.jpg) use the same rows, with left before/after then right before/after. The arcs turn with the exits. African seed 1 shows softer arcs that meet and fade along the collar. Madagascar seed 7 reads more clearly from the right than in left-side shadow. The straight dark slabs seen during review on African 1 and Madagascar 1 and 13 have cleared after reducing lip strength and fading socket shading in mature tissue.
- [Belly](belly.jpg) has one seed per column. African before and after occupy the top two rows, Madagascar before and after the bottom two. The strongest clusters appear on African 1 and 7. Some Madagascar surfaces have wider gaps. Sizes vary with healing, lineage and local tissue. No new polygons come from the material.
- [Controls](controls.jpg) show Mediterranean olive left/right, then Oregon white oak left/right. Rows are zero storage before and after, then storage 3 before and after. All four zero controls match byte for byte. With storage the existing ridged grain dominates and the arcs are subtler than on baobab.
- [Dormant](dormant.jpg) shows one copy per identical pair. The table below records all three SHA-256 comparisons.

## Independent visual QA revision

The first independent pass vetoed the collars. [Matched review crops](collar-revision.jpg) compare the first pass on the left to the revision on the right. Rows show Madagascar 7 right, African 13 right and African 1 left. All 120 pictures were rendered again from the separate base and revised builds with matched cameras. I inspected the eight named 1024² views directly and checked the seven paired sheets. All eight belly after-images still match the approved first pass byte for byte. SHA-256 over each 16-line PNG manifest (12 catalogue presets and both sides of storage-zero olive and oak) is `cb21464005c5fe9e72960ebcc07976bbfcdaf221f168863b0c99929fb3a57a5a` in both builds. See local raw/before16.sha and raw/after16.sha.

- B1. On Madagascar 7 right, diagnostic channels at x=492 crossing y=403–404 showed the noise channel jump from 65 to 182 at the projected lattice boundary while child circle, distance and parent share remained continuous. The jump was in the phase field. The five-bit share still interpolates across each triangle. A second dark crossing remained with folds disabled and disappeared with bosses disabled. Smooth rest-space waves and fading stretched boss charts out of the middle of the skirt remove both marks. Oak 3 left still has the base grain transition where trunk and bough meet. The vertical streaks running across that grain in the first revision are gone.
- B2. On African 13 left and right and Madagascar 13 left the new alternating streaks at the edges are gone. The branch shadow on African 13 left also appears in the base. Differentiating the waves analytically, filtering phase width and reducing bump at light and eye grazing angles were all needed. View attenuation alone left bright wedges.
- B3. African 1 and 42 left and Madagascar 1 left and 7 right vary in spacing and depth. Shorter arcs meet, diverge and fade. The upper surface and edge-on views carry less relief. The original burls and branch construction remain intact.

## GPU timestamps

NVIDIA GeForce RTX 3080, Vulkan 620.85.02, 1024², African seed 1. Each row is the median of five run medians per build, ABBA ABBA AB. Hero uses 8 conditioning, 8 warmup and 120 timed frames. Forest uses 8 placements, 20 warmup and 120 timed vegetation passes. The live 256-tree check is separate. Run the ignored burl_timing test, with DORMANT=1 for storage zero. Both executables were the same ci package build.

| Workload | Base ms | Branch ms | Change |
| --- | ---: | ---: | ---: |
| Active Hero draw | 1.0680 | 1.0803 | +0.0123 ms |
| Active Hero surface | 1.5281 | 1.4774 | −0.0507 ms |
| Active Hero total | 2.6053 | 2.5669 | −1.47% |
| Active Forest vegetation | 1.670144 | 1.673216 | +0.18% |
| Dormant Hero draw | 2.4269 | 2.1965 | −0.2304 ms |
| Dormant Hero surface | 1.1968 | 1.1971 | +0.0003 ms |
| Dormant Hero total | 3.6375 | 3.4097 | −6.26% |
| Dormant Forest vegetation | 6.545408 | 6.594560 | +0.75% |

Dormant Hero specializes out the new work at shader composition. The source test checks the absence of maturity transport and bark calls. The dormant path is unchanged by the revision. Measured surfacing ranges overlap at 1.1953–1.1976 and 1.1960–1.1996 ms. Draw had spikes to 2.94 ms on both builds. These results do not establish a dormant speedup. Active Forest base medians varied from 1.610752 to 1.672192 ms. The lit variant adds one-time pipeline creation. The WebGPU site program waits only for the selected variant.

## Dormant SHA-256

For each preset the same digest was observed on both checkouts. Native hashes the complete mesh debug representation, Wasm hashes length-prefixed buffers 0–34 and all four arrays of every surface chunk for surface, structure, foliage and motion, and PNG hashes the file bytes. The native driver asserts storage 0.0. The Wasm comparison uses the exported build API after wasm:build.

<details><summary>12 of 12 match on each path</summary>

```text
ordinary
  native 4b9d943cd1dea0b2ff28f6bc3fbc2d84a4683d6931fa35f67e4cc51dce72cc2a
  wasm   af1776a001dfd18ae87fbe828207437f9a773ddc54305b4f2f1cbff63c4d7f14
  png    773e892d3d66d89329242518e904a415a961f5d8560ffa88f934a6318c988603
oregon-white-oak
  native 6db4e92c1702408f8b0b45cf0f7d50c8f45fdf81844b4f333463dc9fe9c4773b
  wasm   13919f29aeb994a9cb3cad62d17275f27d8a364779169087998edf9c6e0acf5d
  png    50b71ac5ba86404b15335ba0c07ae8969f85d14ffd8ed403f2b4323964736b84
norway-spruce
  native f6575f2ac67253042a83fbdabece904e73dd4988f8c74f55363f25c19b084357
  wasm   b1c0b64a790d2cb99937456bf07cced2d55105ab0a26a6eb614e9dede5671544
  png    93fc4d345266f4a802135414e1c128ee00451ff1fc7d2d0710884431729b9286
scots-pine
  native 3ac206cc840916d590ba8482f8124eea2d7360b204e0bf39ab75494fd6ced7b8
  wasm   da4f921ce62b79cd0a3060603cffd31a0b54a7f7cb016b8a6eb7e28d2201624a
  png    e2efd20d2406b32b782cdee92cd5e43ff897bf36b9c5a73b79ae69575a4e09e9
japanese-maple
  native 8bc21eb778861bdd16eb756354689780d08fa42747b9c9a241a0b4a68eee84a0
  wasm   c5dbb3d065c19a5dd76131c38cc97da79655f786019a77e8d9bb73b69d5a31ce
  png    135488b39ab264484feae1a49318a35838d36d6ae2b43b8ab5241406966404de
european-beech
  native b651f7a9b601f826f634f33a8bc839a1f9fa280cd53c9d0d49cd80acc41fa697
  wasm   521823d09bd4da8e839667cc14d5151d466e949843320beb9b50f18923ed7b05
  png    c90c282415b9b01dbebf8792ba7d5f56a04e5ca8c1405c2f913b4afc1c823d6d
silver-birch
  native 51f62fa39ffc1b508b5bc414f5bcc08011c38583dad6bc949f24558c16fa20bd
  wasm   82cd79e4b8cf78a852c66ceb9c63390657b626097dfcaa74b6c46e4074c7c9e8
  png    d88314c177debba2c6fe7c983e3c4c531ae530c3d14ae7ae36077c0ab496e0f9
weeping-willow
  native 3abecfd6f08366568a6e17a0d457febab0223ca01de35bd28b248ef60c63d233
  wasm   a233b9c2433b2cb1f9868093e2113b7a096194153a036bc57789a5d3f7237117
  png    d45e78470ceea5ede5edd95f34de2b9e045db5c0edcc61ddf7dcce566d044376
date-palm
  native 35a856aca8b1ead8c72412da2e73dcd2f34b153349cd549e8056bfa436022bf1
  wasm   768179655cf430da4124027ca14d4973bbe5cd737805bd4c3df2fada02da1509
  png    888bcf4161efc2a1436f226c4e170b4d1b23f30b355a5eec19f8a9832b854545
yoshino-cherry
  native 061a9a84d70444ecea23c5563b397f6e1c17d8755a199da23eddf896286ae9f1
  wasm   7b214b0d6660799a70c6be24ff017577270680ae9743a75d74347043969ce903
  png    7c32c5a5e47251a4895feb0bc2ecf2984c320f2722cb796c262f3182f5e181a0
telperion
  native cfe5a4d20f80470af67d1d444df3577357c64bfb3c902aa752b86c6268e87d84
  wasm   94c9e3e3393b123329c14e58b9e3a91e1fe8c01002bf3394f7a0c70cf8416d03
  png    c50ee39ab4e1d258419072c09539a5bd2032664266d46890b1ebaab3fb095dce
laurelin
  native ee55cba249b9471432c4ad7734a3a551f4bc79bd305ba340919230c54d500698
  wasm   4dd67849d8d1c16ead75d64a778c30c40efece03e9bd843077c05d9143b2ae05
  png    cfd4d86d39bd0c7aa3b09c7629136a0c91a0201f8dd292dfaeed6c6d014c4a32
```

</details>

## First-pass verification and review

55 focused tests passed across storage and shoulder geometry, materials, both wire paths, GPU surface emission, shaders, streaming and the two guards. The geometry checks require at least 24 healing lobes and bough coverage alongside the existing scaffold and grounding assertions. The device check exercises every seven-bit code on both axis normals, including the flush-to-zero case.

Main Claude (claude-fable-5-2) reviewed the implementation independently. Three first-round lenses identified standalone bark composition, per-variant WebGPU readiness and rectangular crevice shading. Five affected standalone tests passed after isolating the storage helper. No weld seam was reproduced in the flagged stills, so the change adds no parent maturity channel. The second round returned SHIP on 163a82f9d. The workspace gate then caught a source-order assertion. The first-pass commit 0cf81f55737ee8be5411813653d1e07c100829d1 moves the Forest derivative helper declaration before the shade function and corrects a comment. The call already preceded the cut-face return. All executed expressions, Hero images and timing workloads are unchanged. The original ordering assertion, shader inventory, validation and both guards passed after rebuilding. Main Claude returned SHIP again on this commit. The subsequent independent visual veto prompted the revisions above.

## First-pass browser

The cockpit browser lacked a hardware adapter and standard headless Chromium skipped Studio. Playwright's Chromium headless shell with Vulkan ran the unmodified live tests. On 163a82f9d Studio passed all 12 presets, age and whole/bare/leaf switches, two timing sessions and both 601-frame orbits (16.7/16.8 ms wall p50/p95). The software fallback refused rendering as expected. The optional clockless session skipped and the five-minute soak was outside the protocol.

Forest in a two-thread scope during compilation missed first sapling at 6.68 s. Outside that scope after compilation, the unchanged test passed. First sapling appeared at 3.11 s. All 256 matured through 10,120 annual updates in 34.65 s. There were 42 growth uploads, 11 moving uploads, 753.52 MB settled, a nonblank image and zero errors. Motion p50/p95/max was 16.7/33.2/150 ms with 182 skipped frames in 1,981.

## Local RTX baseline

The full gate is red locally. Both the independent base checkout and the first-pass implementation produced identical messages and numbers in seven failing GPU assertions. The base used its own target directory and the same unmodified tests. These failures were also documented by the [junction work](../seamless-branch-junction-fillets/RESULT.md). No thresholds, presets or existing assertions changed.

| Check | Base and branch |
| --- | --- |
| Oak grazing half-resolution | mean 2.959319, p95 12.75 vs limit 12 |
| Fallen log | 0 left, 350 right pixels |
| Fresh close foliage | 62,438 placements |
| Twelve Mid trees | 15 draws vs limit 14 |
| Lower lobe | 0.82 transmission |
| Oak prefix 0.25 | 0.06312 / 0.04398, ratio 1.435 |
| Thinned crown | 0.0512 vs 0.0395 |

The full workspace run took 611.45 s against the 1,560 s budget. It recorded 1,282 passed, 9 failed and 56 skipped. Seven are the identical baseline failures above. The remaining two were derivative declaration order and the shader inventory reading an edited comment against an earlier compiled source. The rebuilt nine-test comparison passed those two and reproduced only the seven listed above. The historical space_hash example does not exist on this base, so the table above uses the native gallery driver and actual Wasm exports.

The rebuilt 0cf81f557 Forest package also passed. First sapling arrived at 3.83 s, all 256 matured in 25.09 s with 35 uploads during growth and 8 in motion, 824.15 MB settled and zero errors. Motion p50/p95/max was 16.7/16.8/133.4 ms with 121 skipped frames in 1,438.

Studio on the rebuilt first-pass package passed 12 presets, age, three views, two timing sessions and two 601-frame orbits. Oak and spruce wall p95 were 16.8 and 16.7 ms. The optional clockless session again skipped on the software adapter.

The package build, artifact budgets (1,303,900 / 1,338,000 Wasm bytes), 180 no-geometry tests, 651 npm tests in 58 files, typecheck and formatting passed. Only rust-render reported failures locally, as detailed above.

## Revised verification

On 3d3fa7493, 68 focused tests passed, including both guards, a stored collar wire and azimuth test and 512 device probes straddling the former noise lattice. Each checks the two slope terms and depth. The device also checks top-side attenuation and the previous filtering and axis-normal assertions. Native mesh and Wasm digests remained as tabulated.

The incremental gate first ran the previous failures plus the new test. The source inventory, cut-face order and new collar test passed. All seven other failures reproduced the exact base messages and values listed above. The gate therefore stopped its Rust pool at that step and marked the four selected Rust suites incomplete. The separate package build, artifact budgets, 180 no-geometry tests, 651 npm tests in 58 files, typecheck and formatting passed. Wasm remained at 1,303,900 bytes.

The first Forest launch during compilation exceeded the five-second startup limit at 5.20 s. In the next attempt Vite reloaded the page during the tour when npm pretest rebuilt the renderer glue. The following check ran after build activity stopped.

The isolated Forest run passed. The first tree arrived at 2.55 s and all 256 matured in 29.08 s with 10,120 annual steps, 39 growth uploads and 9 in motion. Settled memory was 779.76 MB. Motion p50/p95/max was 16.7/16.7/33.3 ms with 125 skipped frames in 1,724 and zero browser errors. Studio exited 143 during its second orbit, so it was run separately.

The isolated Studio run passed all 12 presets, the age change, three views and both timing and orbit sessions. Over 601 frames each, wall p95 was 16.8 ms for oak and 16.7 ms for spruce. The optional clockless GPU test skipped because its browser offered only software rendering.
