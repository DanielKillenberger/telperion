# Botanical fruit maturation · local verification

The reference is eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d. All named
presets and the internal Ordinary baseline used seed 1 at their default
ages. The comparison was repeated after the skin shader and clearance changes.
For each checkout append [digest.rs](digest.rs) temporarily to the
renderer’s forest/wire.rs, run the ignored fruit_dormant_bytes test
with --nocapture, and compare the DIGEST lines. Each SHA-256 covers
the exact encoded TMW1 mesh (including curve, element levels, placement
words, bounds and optional organ). It excludes additive catalogue
metadata. Both comparisons matched every row. The later old-wood overlap is gated on a live wood bud.
The additional ground rest correction affects only developing fruit.

| Preset | Years | Bytes | SHA-256 |
| --- | ---: | ---: | --- |
| ordinary | 40 | 5939524 | `8a455575b4e24f151c12340ae6c3717467c96d38ffa170afb0e9ba8138bad15f` |
| oregon-white-oak | 40 | 3997964 | `75c4eaf10a6eb3bca6e0e842b2887c7d9b0403b48c099cbc0d5bee25d15a50c2` |
| norway-spruce | 40 | 18559314 | `043136799a60d11941e6513f4c4657878f3ab0aafa86bf84241d50f7dd7b0784` |
| scots-pine | 76 | 32557176 | `6fc230b8e22cb79e7d8c761be57697fdf714be966cb68d96aa791b36305e4fa7` |
| japanese-maple | 48 | 12947304 | `ae06970a3a8cc36115293198291ef524938448e727e57f793ee06a1f4d8cb5a0` |
| european-beech | 40 | 19763673 | `cdddb9c8dc8059173c9817492a1490f43b3164a23f17c0a378975b631a37cac2` |
| silver-birch | 40 | 10775288 | `0a0625f50e37a4b816a6be6ce17ad464c8723209c55a002137b7a92fe29c2e83` |
| weeping-willow | 51 | 11673938 | `507898277e8c6b0473ae9ee6d4c4a731ed43b7f931d7c68236998e8a7ea20aa6` |
| date-palm | 40 | 1038846 | `da3e54af89a3079092a3d3964dfc95a5a63f620cc917d8a436b620cc4436975b` |
| yoshino-cherry | 40 | 6773817 | `0bc9c5adaf09fb18a5bd5ff965f73c1cbb05ec5e650b1e8365166c825edbd967` |
| telperion | 82 | 60139661 | `7e8c445c85e72ca60558690d553d471a0310eeb5d7b6744f2827e78e9097e76c` |
| laurelin | 80 | 79316757 | `38563254ba7ffc05cb6b6d76b12ebc4549117ea99214c28f17ad7061a31894da` |

## Reproduction

Use independent worktrees and target directories. Run each build and
measurement with `telperion-heavy 8 --threads 2 --`. Build both native
binaries with `cargo build --profile ci -p telperion-render --example headless`.
Run [proof.py](proof.py) with the absolute base binary path in the candidate
checkout. The five studies vary the flower and skin parameters on the same
Yoshino structure. They exercise reproductive morphology only. The controls
use the same camera, lineage, structure and render settings at each stage.
The second seed uses the same age and a different lineage.

Run [timing.py](timing.py) with that same path on an idle RTX. Warm once,
then compare the median of ten total p50s per build (vegetation, selection and wood surfacing)
in five ABBA blocks. The dormant workload is the untouched Yoshino
preset at seed 1. Measure the five enabled workloads separately.
Run [live.mjs](live.mjs) with the Vite origin after building core, renderer
and Studio exporter Wasm. It loads a fruiting Studio recipe, then supplies
eight trees via addTreeStreaming and asynchronous detail submissions
during camera and wind motion. The site’s Landscape density choices
start at 64, so the eight-tree test uses the public Forest renderer directly.

## Development and parity

The growth curve and sag law retained the proposed response scale of
a 2 cm sphere on a 0.03 m lever. The tests check the closed surface
and its winding, mixed petal and skin at set, green, ripe and shed
phases, axis and pedicel sag, and clearance of connected stalks. With
terminal flowering disabled, the old-wood test compares every woody
node with recruitment off, reprojects seats on swept bark, verifies
half competence keeps seat identity, checks field counts, repeats
seed 1 exactly and compares with seed 7.

The streaming test round-trips all instance words through Studio and
Forest packets, rejects truncation and checks promotion to a developing
GPU buffer. The CPU decoder and shader use the same packed scale and
pigment bytes. Hero and promoted Forest share the shader. These checks
cover the inputs exactly. There is no independent GPU vertex or pigment
readback. The live views and close-ups check the resulting image.

## Review findings

The original ground routine lifted low racemes away from their stalks.
The initial close-ups also showed gaps between berries and bark. Round one
changed placement to follow the swept surface and use one ground-clearance
share for the connected cluster. The host approved correcting an existing
Forest detail defect that gave flower draws green leaf colours and no rachis.
This intentionally corrects Forest bloom pixels, while the Hero control
and shipped meshes must match. Legacy FFI and GLB do not carry development.

## RTX 3080 stills

Measured at 1024 × 1024, 4 samples per pixel, whole tree, seed 1.
The pairs compare the base flowering request to its ripe counterpart.
Numbers in each pair run from before to after. A floret count here
includes rachis instances. Trunk fixtures start with an empty organ
stream, so their first organ uses the existing organ draws. No new
render pass was added.

| Study | Organ placements | Drawn triangles | Calls |
| --- | ---: | ---: | ---: |
| Apple | 474 → 352 | 545,193 → 699,901 | 28 → 26 |
| Citrus | 217 → 203 | 479,533 → 583,089 | 28 → 26 |
| Rowan | 3,552 → 3,552 | 1,332,793 → 3,208,249 | 28 → 26 |
| Cannonball | 0 → 169 | 656,957 → 784,853 | 15 → 26 |
| Jabuticaba | 0 → 251 | 592,461 → 789,245 | 15 → 26 |
| Yoshino control | 3,852 → 3,852 | 1,578,473 → 1,578,473 | 28 → 28 |

Visual inspection covered 46 PNGs under ignored `raw/`, including the
green stage and seed 7 whole views. Red blush and highlights appear on
the Apple study, yellow-orange mottling on Citrus, dense small berries
on Rowan, and darker textured hanging fruit on Cannonball. Jabuticaba's
dark glossy skin seats against bark. The first contact pass still left
a gap at the root flare. Broadening the proximal contact closed the gap
in the matched crop. Matching camera settings can still yield different
framing when the fruiting envelope changes. The three Yoshino image
pairs (whole, close and seed 7 whole) compared byte-identical with cmp.

## Package

The initial release build without relocation compression crossed the binding ceiling at
1,349,601 bytes. A probe eliminating link padding measured 1,304,226
after dropping custom sections. The final package built at 1,304,581
bytes against 1,338,000. The Three.js adapter measured 15,925 against
16,000 with only three and telperion as external imports. Its WebGPU
caller supplies the optional TSL module, including on a cloned tree.
The package and local artifact ceiling checks passed.

The Node distribution test passed all 33 preset/seed builds, the
out-of-memory recovery case, motion, Three.js and Field. Run [cost.mjs](cost.mjs)
after `npm run build` and [proof.py](proof.py). These are candidate Wasm
measurements with and without fruit using each study's before/after
parameter patch. Bytes sum the public organ typed arrays. Build time in
milliseconds includes surface and foliage plus transfer, median of three
after one warm-up. Other jobs shared the CPU. These samples describe
the active workload and cannot establish a CPU speed-up.

| Study | Organ bytes | Build ms |
| --- | ---: | ---: |
| Apple | 12,684 → 26,900 | 30.16 → 32.15 |
| Citrus | 9,600 → 24,516 | 28.39 → 16.09 |
| Rowan | 49,620 → 78,100 | 26.79 → 18.68 |
| Cannonball | 0 → 23,972 | 26.82 → 27.58 |
| Jabuticaba | 0 → 25,284 | 24.51 → 26.92 |

## GPU measurements

The three immediately preceding GPU utilization readings were 4%, 11%,
12% before warming. Two earlier prechecks observed busy hardware and took
no timings. The first five idle ABBA blocks used the original upload path.
The 10 samples per binary, in ms, are each the run's total p50.

- Base 2.1571, 2.1568, 2.1612, 2.1581, 2.1586, 2.1642, 2.1609, 2.1581, 2.1594, 2.1588.
- Initial candidate 2.1565, 2.1624, 2.1599, 2.1606, 2.1596, 2.1571, 2.1558, 2.1588, 2.1606, 2.1568.

Median 2.1587 → 2.1592 ms, **+0.02316%**. This missed the literal
≤0% target by 0.0005 ms. The ranges spanned 0.0074 and 0.0066 ms.
The host asked for a single 20-block confirmation, retaining all first
samples. Run the same command with `--confirm` after the binary path.
It uses distinct report names, then computes the aggregate over all 25
blocks. Raw reports and stills stay in `raw/`.

| Active study | Before p50 ms | After p50 ms |
| --- | ---: | ---: |
| Apple | 1.490 | 1.601 |
| Citrus | 1.489 | 1.619 |
| Rowan | 1.698 | 1.677 |
| Cannonball | 1.564 | 1.500 |
| Jabuticaba | 1.541 | 1.576 |

Active values are single timing sessions, including view-dependent
wood surfacing, with the same camera settings as the whole-tree stills.

### Dormant Hero audit

The first timing build still put fruit colour into an unused leaf colour
slot on ordinary flowers. The final change gates that write on the actual
development stream. Comparing each function body against eaac34859 gives
identical `build_uniforms` and `organ` packing. In Hero the two buffers
are distinct, so the same scene and organ writes run once each. Empty
development keeps the ordinary sky bytes padded to four with 255, or
no upload if empty. The placement, level and element inputs are covered
by the mesh digests. This is a source and data comparison, not a GPU bus
trace. The promoted Forest colour correction described above is intentional.

The ordinary foliage source, after removing FRUIT-tagged lines and
whitespace, hashes to the same SHA-256 as base,
`a6922058bfb13ed5a9cee79ed226a0332a9d896047d65f406142f69752b5324b`.
The material math retains its exact base prefix and appends two helpers.
The ordinary entry points call neither helper. [spirv.rs](spirv.rs)
compares both complete ordinary foliage modules after Naga removes unused
functions. Compile it in the queue using rustc edition 2021, the CI
renderer's Naga rlib with spv-out and wgsl-in, and
`-L dependency=target/ci/deps`. Compare both emitted files with sha256sum.

## Review and local validation

Main Claude Fable 5.2 returned NEEDS_WORK in rounds 1–4, then SHIP at
73369b4a and again at 957c7459 after the uniform audit and shared
zero-drop clearance fix. Round 1 contracts S7 was declined. Those digest
examples describe the original scaffold, which does not change when old
wood flowers. Dedicated tests cover reproductive output separately.

Seven focused core tests, both guards, shader parsing and validation,
the generated Unreal material mirror drift test and the asynchronous
renderer streaming test passed. The first live run on the NVIDIA Ampere
WebGPU adapter built 3,690 Studio foliage placements in 142 ms. Eight
streaming submissions transitioned from zero to eight Hero trees under
camera motion and wind. All 78 frames after submission drew promoted
trees. No page or console errors. The cockpit browser reported no WebGPU
adapter, so these measurements use headless Chromium with Vulkan enabled.

The first full gate used 8 GB and two threads. Nextest ran 1,301 cases
in 434.6 s. It passed 1,292, failed 9, skipped 57. Core without geometry
passed 180 tests with 4 ignored. Two issues belonged to the branch.
The preset sweep needed all nine held rows in its exact set. A field
named ordinary in the render pipeline collided with the internal Ordinary
preset id. The field became standard. Both original assertions remain.

Round 7 on b72837039 returned **SHIP** after these two changes. No new
findings. Both targeted tests passed alone and in the recorded failure
set. Both guards again passed (2 each, 1 ignored each). The full gate
reran the nine failures first, as designed, and stopped the Rust pool
after two passed and seven failed. The blanket Rust suite labels on
gate failure do not indicate new failures in other suites. The separate
180 core tests without geometry, package ceilings, TypeScript and
665 Vitest cases in 60 files passed again.

### Instruction comparison

The 4× path uses the default single_sample=false. Specializing that
override and omitting debug instructions produced identical 113,136-byte
SPIR-V on base and b72837039 with SHA-256
`c34074c9d4d8a08568aea260d2e8ef2f6ba456c1b09f5d251da8ba271b97039c`.
This is an offline Naga comparison of the ordinary lit foliage programs.

### Local renderer failures on both commits

In the independent, clean eaac34859 checkout, run
`cargo nextest run --no-fail-fast --cargo-profile ci --profile gate -p telperion-render`
with `-E 'test(/name|name|…/)'` for the seven names below, inside the
same two-thread queue. All seven failed in 5.221 s. The sorted assertion
messages match b72837039 exactly. No assertions or limits were changed.

| Name | Base and candidate |
| --- | --- |
| grazing_trunks_agree_with_a_box_reduction_at_half_resolution | Oak p95 12.75, spruce 4.50 |
| the_log_is_drawn_lying_where_the_fall_put_it | 0 left, 350 right |
| fresh_close_view_sizes_output_without_frame_zero_clipping | 62,438 demand vs 64k threshold |
| batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low | 15 vs ≤14 calls |
| a_lobe_s_face_keeps_its_light_and_its_underside_falls_into_shade | 0.82 lower lobe |
| crown_coverage_is_preserved_across_prefixes | Oak 0.06320 vs full 0.04407, ratio 1.434 |
| a_crown_of_small_leaves_draws_fewer_and_covers_the_same | 0.0512 vs 0.0395 |

The final live check built the Studio case in 151 ms, promoted eight
trees, and drew all 78 frames of the motion check. The Sculpt panel
shows old wood flowering, fruit set and season advance together at
1280 × 900, 390 × 844 and 375 × 812. On phones it opens via Show.
The first mobile captures used the collapsed panel. The check now
opens it explicitly. No console or page errors.

### Confirmation and aggregate timing

The 20 confirmation blocks measured **2.17090 → 2.17075 ms (−0.00691%)**.
The 25-block aggregate measured **2.1706 → 2.1704 ms (−0.00921%)**.
This meets the signed ≤0% criterion. The difference is within observed
variation and provides no evidence of a speedup. The base range was
2.1412–3.7478 ms and the candidate range 2.1409–2.1742 ms. All valid
reports, including the slow outliers, count.

The idle prechecks for confirmation and both resumes were 0/0/0,
0/0/7 and 7/8/7 percent. During the run the renderer rejected two
measurements as contended, candidate pair20-2 and base pair23-3,
where p95/median was 2.9 and 2.2 respectively. Both original reports
are archived under raw. Use `--confirm --resume` after an interruption
to keep all valid readings and complete only missing or contended
slots. Blocks 21 and 24 thus straddle a pause. This is a shared RTX
3080, driver 620.85.02, Vulkan, 8 conditioning, 8 warmup and 120
measured frames per report. Every run drew 5,858,629 triangles and
34,224 instances in 28 calls. Every one of the 100 dormant PNGs has
SHA-256 `3248d6ce327fd87a1bae20031c44881ad0806029ef3ffab18955e646c36d339d`.

The confirmation samples, total p50 in ms in execution order, are below.

| Block | Base | Candidate | Candidate | Base |
| ---: | ---: | ---: | ---: | ---: |
| 6 | 3.7478 | 2.1719 | 2.1701 | 2.1709 |
| 7 | 2.1716 | 2.1716 | 2.1722 | 2.1714 |
| 8 | 2.1706 | 2.1709 | 2.1709 | 2.1711 |
| 9 | 2.1711 | 2.1714 | 2.1709 | 2.1699 |
| 10 | 2.1714 | 2.1714 | 2.1706 | 2.1701 |
| 11 | 2.1701 | 2.1693 | 2.1706 | 2.1709 |
| 12 | 2.1706 | 2.1709 | 2.1706 | 2.1709 |
| 13 | 2.1719 | 2.1704 | 2.1706 | 2.1724 |
| 14 | 2.1709 | 2.1701 | 2.1704 | 2.1706 |
| 15 | 2.1719 | 2.1734 | 2.1737 | 2.1732 |
| 16 | 2.1732 | 2.1729 | 2.1696 | 2.1727 |
| 17 | 2.1729 | 2.1722 | 2.1732 | 2.1732 |
| 18 | 2.1742 | 2.1711 | 2.1716 | 2.1732 |
| 19 | 2.1704 | 2.1734 | 2.1742 | 2.1727 |
| 20 | 2.1742 | 2.1716 | 2.1701 | 2.1706 |
| 21 | 2.1696 | 2.1742 | 2.1409 | 2.1412 |
| 22 | 2.1455 | 2.1440 | 2.1430 | 2.1460 |
| 23 | 2.7351 | 2.1484 | 2.1427 | 2.1473 |
| 24 | 2.1448 | 2.1499 | 2.1478 | 2.1578 |
| 25 | 2.1586 | 2.1599 | 2.1545 | 2.1540 |

## V1 · Immature sessile fruit at the trunk flare

Independent visual review s-1426 found a gap in the green Jabuticaba
view at 4bf6e5f32. At x=442, y=865 through 869, all five RGB values
matched the bare background exactly. The middle pixel was (103,102,74)
in both images. The ripe image at that site was (11,11,15).

The new test on 49428f81b straddles a 12-sided reference flare's chord
with the two packed poles. Before the correction, it reported
`advance 0.25: pole 0.1466362327337265 outside chord 0.14488887394336025`.
The test models a representative facet. The renderer adapts its actual
tessellation to the view. The original depth was proportional to current
fruit radius, so the immature ovary could lose contact with the facet
while the ripe ovary covered it.

The first correction passed at 0.25 and 0.55, including all five
reported pixels. A further capture at 0.14 showed an even smaller
berry still standing off the trunk. A new 0.14 test on 9ca999112
reported `pole 0.14626409113407135 outside chord 0.14488887394336025`.
The current axial half-length was smaller than the clearance to the
facet. A sessile fruit now emerges from a seat 40% of its nominal mature
axial half-length deep. The seat fades in continuously below the
existing drawable scale. Use the greater of this and the original
overlap, still bounded by the supporting wood radius. The original
overlap retains its existing current axial half-length bound.
The correction fades to zero at one current radius of stalk length.
Zero growth leaves the original seat exactly. The test also measures
the distance from the unchanged long-stalk seat to its loaded floret.
The focused `cargo test --profile ci -p telperion-core --lib --features json fruit_`
run passed 8/8, including
`sessile_fruit_meets_the_flare_chord_while_green_and_ripe ... ok`.

Re-ran `proof.py <base-headless> jabuticaba yoshino` and checked the
original 1024 × 1024 images at native resolution. No bare background
remains in the five sampled pixels on either stage. From each file,
`magick INPUT -crop 1x5+442+865 +repage -depth 8 txt:-` gives

| y | Before fruit | Green after V1 | Ripe after V1 |
| ---: | --- | --- | --- |
| 865 | 120,120,87 | 53,92,40 | 19,16,32 |
| 866 | 119,118,86 | 56,94,40 | 14,10,23 |
| 867 | 103,102,74 | 47,82,28 | 14,13,19 |
| 868 | 102,102,74 | 46,80,24 | 14,14,18 |
| 869 | 87,87,64 | 40,67,25 | 20,21,22 |

The matched 322 × 306 crops in `raw/contact-detail.jpg` start at
(335,679), green above ripe and the original vetoed version on the left.
The full-height detail crops use 322 × 910 at (335,75). The green and
ripe whole and close views and the seed 7 whole view were refreshed.
The two final close PNGs have SHA-256

- Green `8852636f90930d1ade838bfa830ce01c35425d575b0b8e0c11e7e620465c1833`
- Ripe `40764f7a40ffa4428089511d1a9f19c35dddf970e709c3046ef37df185331913`

For a wider sweep repeat the green close recipe, changing only
seasonAdvance to 0.10, 0.12, 0.14, 0.16, 0.18, 0.20, 0.22, 0.24,
0.26, 0.30, 0.35, 0.45, 0.65, 0.70, 0.73 and 0.75. The crop in
`raw/v1-steps.png` is 86 × 98 starting at (395,828), enlarged 2.5×.
All 16 show the emerging, swelling or shedding berry meeting the bark
at the reported site. The native scan at y=867 also had no intervening
background pixel between the berry and the trunk in all 16 captures.

At c8f9b39b7 the full digest list again matched eaac34859, 11/11 plus
Ordinary. All three re-rendered Yoshino pairs were byte-identical.
The 113,136-byte SPIR-V matched the original digest above. Both local
guards passed (two cases each), as did formatting, the package ceiling
check and the five Wasm development checks. The rebuilt binding measured
1,304,804 bytes under the unchanged 1,338,000-byte ceiling. The earlier
25-block timing and full local gate are pre-V1 measurements. V1 changes
no shader, draw path or dormant generator branch. Per the host, review
of this delta and visual round two are handled independently.

## Realism round two

The follow-up to cae05616a addresses the independent code and visual
findings on [the first realism study](REALISM.md). The host owns both
rechecks. The reviewed base remains unchanged for comparison.

- The Hero and promoted Forest paths pass the unit-scale ovary load
  in the existing organ block's unused back-colour alpha. The vertex
  shader multiplies it by developed scale cubed and the lever length.
  The same moment response as the grower shapes the bow and button.
  Both vanish at zero load or length. An upward projection perpendicular
  to the stalk defines the arch and fades smoothly on a vertical axis.
- A diagnostic at x=579 on the first citrus showed a sharp fall only
  in the normal-light channel at y=626. The two shadow channels remained
  stable. The new cuticle uses the analytic gradient of compact cubic
  glands. Even the largest radius plus the maximum jitter is below one
  cell, giving zero height and slope at the neighbourhood boundary for
  any discarded centre. The projection fades at grazing angles and
  near collinearity, with a bounded slope and guarded normalization.
- Cavity occlusion reaches the central vertex at each pole. The organ
  mask has an explicit flag in the unused leaf roughness channel.
- The fig recipe retains its 50 mm nominal diameter. Axial expansion
  moves from 1.74 to 1.46, roughness from 0.36 to 0.84 and the linear
  pigment to (0.065, 0.044, 0.063). Very rough fruit loses more direct
  gloss as its surface scatters the highlight.

At native resolution in the central citrus patch (x=330–700 and
y=340–670 inclusive), count a run once when at least three consecutive
pixels have red at least 20 levels below both vertical neighbours.
Use the raw 8-bit red channel from `magick INPUT -depth 8 rgb:-`.
The seed 1 rind, seed 7 rind and seed 7 basin went from 77, 40 and 1
runs in `raw/realism/before-r2/` to zero each in `raw/realism/final/`.
Native inspection of all three also showed the horizontal scratches
gone. Seed 1 red values at x=574–582 illustrate the change.

| Row | Review capture | Round two |
| --- | --- | --- |
| 625 | 217 214 213 211 209 207 205 202 200 | 209 210 207 205 201 190 189 196 201 |
| 626 | 119 117 116 114 113 112 112 111 111 | 212 211 206 204 195 185 188 198 202 |
| 627 | 200 200 198 198 198 198 199 204 209 | 211 208 205 203 194 188 192 201 203 |

The RTX 3080 regenerated all 46 views at 1024² and all nine sheets
using [the same capture protocol](REALISM.md#how-to-repeat). Both
native fig neck images show the broader attachment, muted plum skin
and soft highlight without the previous white stripe. The branch
views preserve these cues under the leaves. See `fruit-studies.jpg`,
`citrus-proofs.jpg`, `fig-proofs.jpg` and `apple-clay.jpg` in
`raw/realism/`. For the two supplementary coverage images run the
seed 7 apple recipe with the view string
`mask,135,.93,.137,0,49;mask-calyx,45,-.64,.142,0,88`. The 120×120
crops at (510,292) and (455,550) respectively had minimum and maximum
255 across all RGB channels. See `raw/realism/mask-check.jpg`.

The [prior 25-block ABBA run](REALISM.md#dormant-rtx-timing) remains
the timing record. The first five blocks measured −0.01159%. The pooled
median over all 25 rose from 2.16090 to 2.16375 ms, +2.85 µs (+0.13189%),
missing the nominal ≤0% target. The median within-block difference was
−0.10 µs. All 100 PNGs were identical, with 28 draws each. The host
accepted this result given identical executable code and clock drift,
and requested no further timing run.

The focused run passed 33 bloom tests, both guards, eight shader
tests and the HLSL mirror comparison. The topology check covers
zero, near-zero and maximum expansion at both axial and floral
extremes. A compute probe exercises 64 progressively degenerate
frames and stalk samples. The package build and artifact budgets
passed at 1,308,228 bytes for Wasm, below the 1,338,000 ceiling.
The NVIDIA Ampere Chromium run showed 16,065 foliage instances in
Studio. All eight streamed trees reached Hero in Forest, with 63
sampled frames at promoted detail, 120,274 foliage instances and
131 draws at the end. No shader or page errors. See the refreshed
`raw/realism/live.jpg`.

The first shader byte comparison found that the gland helper's
integer vector types shifted dormant SPIR-V identifiers even after
compaction. The existing FRUIT source filter now strips that helper
before parsing. The final edit changes only comments on the active path.
The repeated [SPIR-V comparison](spirv.rs) on 8db947290 against
eaac34859 matched all 113,136 bytes. Both files have SHA-256
`c34074c9d4d8a08568aea260d2e8ef2f6ba456c1b09f5d251da8ba271b97039c`.
The HLSL comparison also passed again. The earlier seven inherited
local GPU failures remain documented above. The host deferred the
catalogue rebase until after the independent reviews.

## Catalogue integration

The host reported SHIP from s-1472 and VISUAL_QA PASS from s-1473 on
e1c39e698. The subsequent [catalogue sync](../../specs/botanical-fruit-catalogue-sync.md)
rebased that work onto 03cec2999. This replaces the original temporary
wire assignment. The two canopy rows retain ranks 406 and 407. The five
bloom rows now occupy 408–412 and the four material rows occupy 413–416.
Bloom validation ranks remain 21–25 and Material ranks 115–118.

The combined material source equals the new base followed by the
reviewed fruit additions, byte for byte. Separating FRUIT-tagged
foliage lines from the rest and ignoring whitespace gave the same
fruit code as e1c39e698 and the same ordinary stage as 03cec2999.
Forest uses the new base's optional buffer API for its single organ
write. The linker script has no diff against the new base. The host
requested integration checks only, so the RTX images, timings and
independent verdicts above remain those of the reviewed versions.

The first combined package build with the unmodified 03cec2999 linker
measured 1,351,172 bytes for Wasm, exceeding the 1,338,000-byte ceiling
by 13,172 bytes. The previous 1,308,228-byte measurement was against
the earlier catalogue. The other artifacts stayed under their ceilings.

The host approved comparing compiler levels for the final package
binding. This is the sole remaining change in the build script. Native
targets, renderer, linker flags and budgets are unchanged. For each
row run the package build under `telperion-heavy 8 --threads 2 --`
with the stated final-crate optimization level, keeping the stripped
module in `raw/sync/` under the names used by [wasm-sync.mjs](wasm-sync.mjs).
The probe uses the repository's quality 11 Brotli measurement.

| Final crate | Wasm bytes | Brotli bytes | Budget headroom |
| --- | ---: | ---: | ---: |
| Default | 1,351,172 | 399,991 | −13,172 |
| 2 | 1,348,631 | 399,700 | −10,631 |
| s, selected | 1,334,506 | 398,291 | 3,494 |

Only level s passed the ceiling. The four-file growth path measured
1,352,227 bytes raw and 404,627 Brotli. Future changes have limited
headroom. The probe compared SHA-256 across all three builds for
foliage, structure, organs, development and motion, including the
raw rest pose and limb links. Every shipped preset matched (11/11)
and a fruiting Yoshino matched with a nonempty development stream.
The regenerated preset file adds exactly nine defaults in each of
twelve families including Ordinary, with no deletion or other change.
Four catalogue digests moved with the combined family, walk, override
and refusal text. The regenerated pins passed all eight identity tests.

Six timed builds per module and case followed the digest pass, rotating
the three modules' order across runs. The medians include JS transfer.
The short check showed no large slowdown. It cannot resolve small
differences from machine noise.

| Case | Default ms | Level 2 ms | Level s ms | s vs default |
| --- | ---: | ---: | ---: | ---: |
| European beech | 243.41 | 243.65 | 245.66 | +0.92% |
| Date palm | 61.75 | 61.33 | 61.57 | −0.29% |
| Fruiting Yoshino | 78.68 | 78.98 | 79.55 | +1.11% |

Against 03cec2999 with its petal shader, the [same SPIR-V protocol](spirv.rs)
gave 118,032 bytes on each side and matching SHA-256
`c5c1062f40f3c232a2269a8d7520fcf78b7248ca6ceecd760033c1e94c84ee44`.
See `raw/sync/` for these binaries and the comparison log. The original
SPIR-V pair at the top of `raw/` still compares against eaac34859.

Local verification under the two-thread 8 GB queue passed formatting,
both guards, two reference checks, eight identity checks, 46 core
bloom, fruit and catalogue checks, the shader suite, fruit streaming
and generated HLSL parity. The selected package passed the build,
artifact ceilings, all 669 npm tests in 60 files and all 33 dist
cases, including additional refusal recovery, motion, Three and
field checks. TypeScript checking passed. CI checks the separate
per-PR growth share and the remote suites.
