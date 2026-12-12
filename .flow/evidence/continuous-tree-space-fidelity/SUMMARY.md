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

## R1 integration

12 Dec 2026. Stage 0 was rebased onto `fe85eb7592ce92a36e24cfb3e03f1ed5966f804e` (#179). All 16 track commits applied cleanly in order, seven through `b8dfab29b`, one through `a07edd540`, three through `de76f3927` and five through `3a8b79c49`. See the [R1 spec](../../specs/continuous-tree-space-r1.md) for the two integration fixes and review scope.

### One 1,024-tree run

The native RTX 3080 run at `fce34254086ee7836b4f2f721b3926e024d3238e` averaged **11.652625 ms**, 0.322625 ms (2.85%) above [R3's 11.330 ms](../landscape-visual-overhaul/RESULT.md). Peak settled allocations were **1,085.15 MiB**, up 99.46 MiB from R3 and 14.85 MiB under 1,100. This is renderer accounting, excluding driver padding and transient usage. The stand changed from 16,400,564 to 16,063,311 coarse leaves. One sample per pose on different revisions cannot isolate a track's cost or establish sustained frame pacing.

Ran `telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --keyframes .flow/evidence/continuous-tree-space-fidelity/raw/r1-keyframes`. The valley built in 16.3 s. The example settles each 1920×1080 pose for 20 frames and reports the last of three timed draws. GPU phases below are rounded independently. I inspected all eight [keyframes](raw/r1-keyframes/), including native-scale creek crops.

| PNG | R3 ms | R1 ms | Vegetation / selection / shadows / surface ms | Draws | Inspection |
|---|---:|---:|---|---:|---|
| keyframe-0-00.5s.png | 4.151 | 4.311 | 4.31 / 0 / 0 / 0 | 58 | Mountain layers read well. Haze washes out the far stand. |
| keyframe-1-04.0s.png | 6.397 | 8.635 | 6.31 / 0 / 2.33 / 0 | 60 | Light catches the river birches. The ridge conifers are thin and pale. Largest increase, +2.238 ms. |
| keyframe-2-08.0s.png | 9.716 | 10.480 | 7.40 / 0 / 3.08 / 0 | 77 | Bright scattered crowns separate from nearly black spruce on the right. |
| keyframe-3-11.5s.png | 15.575 | 13.841 | 10.95 / 0 / 2.89 / 0 | 109 | The near right bank has better individual branch structure than internal shadow detail. Highest vegetation cost. |
| keyframe-4-14.5s.png | 15.287 | 15.659 | 9.96 / 1.41 / 2.88 / 1.40 | 93 | Left crown breaks into bright and black points against the sky. Similar low boughs repeat across the creek. |
| keyframe-5-17.5s.png | 13.424 | 13.253 | 10.18 / 0 / 3.08 / 0 | 108 | Bright white stems and transmitted green read immediately. The thin crown edges look grainy at 1:1. |
| keyframe-6-20.5s.png | 15.694 | 15.981 | 9.91 / 1.18 / 3.78 / 1.11 | 112 | Slowest. The right hillside collapses into bands of dark green and grey wood. |
| keyframe-7-24.5s.png | 10.396 | 11.061 | 5.14 / 1.02 / 4.02 / 0.89 | 67 | Receding trees regain separation. The hillside between them looks bare and the stones stand out. Highest shadow cost. |

Final `ForestMemory.material_atlas` was **22,369,600 bytes** (21.3333 MiB), four distinct live bark and four distinct live leaf slices. Other allocations in MiB were wood 380.68, foliage 420.96, table 0.71, Hero pool 190.98, terrain 56.61, undergrowth 4.00 and post 9.89. The final and peak totals coincide to two decimals. The counters count referenced tuples separately from allocated capacity.

### Hero inspection

All **40** [Hero stills](raw/r1-hero/) were inspected. Use the Stage 0 headless settings above with six prefixes `oregon-white-oak`, `silver-birch`, `european-beech`, `norway-spruce`, `telperion`, `laurelin` and the six suffixes below. Files are `<prefix>-<suffix>.png`. The extra files are `silver-birch-whole-{8,9,10}.png` (seed suffix) and `date-palm-smoke.png`. All use 768², 4 samples, age 16 and seed 7 unless specified. This diagnoses close-range rendering and young form only.

| Suffix | View and light |
|---|---|
| bark, junction, backlit | Stage 0 settings in the first table. Backlit isolates the foliage element. |
| whole | Whole tree, default camera and scene |
| combined | Whole tree, distance 2.2, elevation −10°, targetHeight 0.42, azimuth 105°, sun azimuth 270°, elevation 25° |
| side | Whole tree, distance 2.6, elevation −5°, targetHeight 0.35, azimuth 105°, sun azimuth 173°, elevation 30° |

- **Oak** has identifiable fissures along the shaded edge, a soft mottled lit face, a convincing bend at the junction and long smooth spans. The large isolated blade shows regular stepped lobes and angular secondary veins. Backlit clusters become almost black where they overlap.
- **Birch** has readable pale bark and transverse marks, but their ends smear. The large hanging curves are distinctive. The thin brown branches look like wires. Seed 8 has more clear trunk than 7 and 9, and 10 a narrower crown. The creek shows repeated low tiers more clearly than the four standalone trees do.
- **Beech** has quiet grey bark and pale lichen. The rounded collars join cleanly. Stacked, almost horizontal leaf fans frame very smooth limbs. Isolated blades transmit an even lime green with a fine vein network.
- **Spruce** shows deep vertical ridges, a sparse crown, straight radial spans and a nearly black isolated needle spray. Side light reveals much more green than the backlit pose.
- **Telperion and Laurelin** share conspicuously similar junctions, lichen and blade anatomy at this seed. Silver highlights versus hanging gold flowers and yellow margins separate them at tree scale. Much of the interior disappears in both close-ups.
- **Palm** renders a recognisable rosette with long arching fronds. The overlapping fine tips are busy. This is a smoke check only.

### R2 recommendations, in order

1. **Recover shaded foliage and reduce crown speckle.** Inspect the accumulated sky, crown and local shade terms in the combined Hero views and at 14.5–20.5 s. Preserve the bright transmitted edges and recover separation on the right bank. Check projected coverage alongside normal variance before increasing glow. Verify motion on the eight-tree approach because a still cannot establish shimmer. Restore the independent blade grain colour response in both passes, including with mottle disabled.
2. **Sharpen bark within the present allocation.** Keep 512². Doubling only the four bark layers to 1024² adds 32 MiB, projecting 1,117.15 MiB with everything else held fixed. Keep the major 36 × 48 cm pattern scale. Try a finer grain frequency and crisper filtered fissure lips and lenticel ends before tightening the whole UV repeat. Move the old bark and lichen reference probes onto the live atlas and check the thin-twig relief discrepancy recorded in the spec.
3. **Profile the creek and shadow updates.** At 20.5 s vegetation and shadows alone cost 13.69 ms, with selection and surfacing together adding 2.29 ms. Measure shadow reuse and repeated visible foliage work on the small scene first. Check 4.0 s separately for the biggest baseline increase. Reclaim arena or Hero pool space before increasing any texture allocation.
4. **Add local character to structural limbs.** Weight eccentric sections, short crooks and silhouette relief by load, age and bend. Keep the thin hanging shoots flexible. Test lower-limb survival across more seeds and ages before broadening pruning. The four birches already vary, so aggressive global pruning has lower priority.

### Verification

The 8 GB four-thread queue ran the requested suites under the ci profile, plus a GPU canopy check. Counts overlap where noted.

| Check | Passed | Failed | Ignored |
|---|---:|---:|---:|
| generation_limit_guard | 2 | 0 | 1 |
| compile_size (in render lib) | 2 | 0 | 1 |
| conformance | 5 | 0 | 1 |
| core lib | 478 | 0 | 35 |
| core lib without default features | 137 | 0 | 4 |
| every_shipped_preset_builds_every_artifact_through_the_pipeline (in core lib) | 1 | 0 | 0 |
| render lib | 232 | 0 | 3 |
| forest | 11 | 0 | 0 |
| forest_continuity | 5 | 0 | 0 |
| canopy_terms | 7 | 0 | 0 |
| Vitest landscape-competition | 3 | 0 | 0 |

The pipeline unit test iterated all eight catalogue rows, Ordinary plus the seven Hero subjects. The minimal core build emitted unused-import warnings. The renderer Wasm build emitted **0 warnings**, and TypeScript reported **0 errors**.

The initial run failed the close oak frustum fixture and the moving eight-tree approach. The [integration seam](../../specs/continuous-tree-space-r1.md#integration-seam) records why. Final approach mean/p95/max were 3.4791/13.2354/15.6117 with maximum jump 0.25837 and three evictions. Prewarm changed **0** shadow pixels. Streaming motion reached four Heroes, then maximum stopped MAD was **0.0000** and jump **0.00000**. All original thresholds remain.

The one landscape run preceded the review fix at `44bcd888b`. That fix changes only standalone organ identification and the transmission test, removing its obsolete helper. The initial 25 Hero stills reproduced byte for byte after it. The six side views were added on the reviewed code. Conformance caught an anatomy word in a new shader comment during review. Correcting the comment kept the guard intact.

Three Main Codex gpt-6.3-astra high reviewers reported four findings across correctness and contracts. Two were fixed, and the coordinator retained the bark probe and blade colour items for R2. A fresh reviewer returned SHIP on `44bcd888b9320ca80976b93ef9d10b72bb730083`.

### Extra live landscape check

The built-in browser had no WebGPU adapter. The first headless Vulkan check reached 256 mature trees but lost its separate Vite server, reporting 26 connection errors. The next managed run was interrupted by SIGTERM before it returned metrics.

The isolated queued `npm run test:landscape` **passed** on the reviewed build, with its own Vite server and headless Chromium Vulkan at 1280×720. The first tree arrived after 799.6 ms. All 256 trees matured in 89.50 s with 10,120 growth steps, 37 compactions and 33.3 ms growth p95. Motion reached six Heroes, 14 uploads and tour time 16.65 s with 16.7/16.8/66.7 ms median/p95/max, 337 skipped frames across 5,528 frames and zero errors. Settled memory was 297.37 MiB. Four uploads and a Hero count change of three followed the stop. This variable section of the tour does not establish pacing for the entire route.
