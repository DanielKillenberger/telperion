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

## R2 integration

12 Dec 2026. [Acceptance and scope](../../specs/continuous-tree-space-r2.md). Main Codex gpt-6.3-astra high integrated five commits over R1 `0ea84543f`. The foliage, bark and wood tracks touched 34 distinct source and test files, with no overlap.

### What changed

- The leaf bake separates signed pigment grain from mottling. Both standalone Hero and batched Mid now show grain under uniform lighting with mottle disabled. The same filtered grain varies roughness, with gloss applied in the draw. Local shade retains light reflected by surrounding leaves. Projected width and normal variance attenuate fine glints and tilt.
- Bark keeps the 36 × 48 cm repeat and 512² layers. Sharper ridges and tapered lenticels fade with footprint, and the same indirect light reaches shaded wood in both paths. A 1 cm twig at 4 cm ridge scale now has zero relief. Six live GPU checks replace the obsolete field probes, with lichen tested against the production layers and lenticels and curls in `smooth_means`.
- Branch bends move the corresponding child attachment. The grown stem and bark drive the section supplied to both curve executors. Ring radius attenuates fine furrows. Surface generation retains the existing curve layout.

### Operational friction

The parallel R2 jobs competed for 8 GB queue slots. Foliage waited two 30-second cycles on its initial trial and one on each subsequent admission it recorded. Wood reported about three minutes total and replaced contended timing pairs. The bark track shared the queue, with no separate delay duration available. Batch related checks, stagger GPU measurements and keep sources still while conformance reads them. The integrations need no change to repository scheduling. A cold competition run spent about 110 seconds in setup and 120 ms on the tests. The full gate can reuse the built helpers.

Central integration waited four minutes for the 40-view Hero batch while the Rust and TypeScript suites occupied the queue. It took another 30 seconds to admit the browser batch. The intermediate browser check was interrupted during setup after roughly 40 seconds. A further queue wait of one minute preceded the reduced-curve regression run. The final build ran its checks in one batch to avoid repeated admission. All durations above are local scheduling or build costs.

### Matched Hero views

Inspected all 40 [R2 PNGs](raw/r2-hero/) with the same filenames, cameras, lighting, seeds and age as [R1](raw/r1-hero/). The oak and beech bare junctions and the birch trunk also have [Stage 0](raw/baseline/) views. Growth changed between Stage 0 and R1, so those branches cannot be compared point for point.

- The most visible gain is in the overlapping leaves of oak and beech. Green blades now separate where R1 collapsed into black. The broad leaves still look rather flat in the densest fans. Oak's foreground crook and the swelling at beech's fork stand out more. The lit oak bark retains a soft patch between fissures.
- Birch lenticels taper cleanly. The white trunk loses some side-to-side modelling under the brighter bounce. Its dangling shoots still read as wires. The extra seeds retain clear variation in the height of the first dense branches.
- Spruce resolves some green between the dark needles. The backlit trunk is close to silhouette and many long limbs remain smooth. The palm smoke view retains the radial fronds and a busy lower edge.
- Telperion shows a dotted trunk through the silver foliage but retains very dark overlapping leaves. Laurelin's gold rims separate the leaves clearly, occasionally reading as outlines. Their lichen fields and forks look very similar.

### Narrow verification

Each row gives passed / failed / ignored. Subsets are identified to avoid double counting.

| Check | R1 | R2 |
|---|---|---|
| Generation limit guard | 2 / 0 / 1 | 2 / 0 / 1 |
| Compile size (renderer subset) | 2 / 0 / 1 | 2 / 0 / 1 |
| Conformance | 5 / 0 / 1 | 5 / 0 / 1 |
| Core, including all eight presets | 478 / 0 / 35 | 487 / 0 / 35 |
| Core without default features | 137 / 0 / 4 | 137 / 0 / 4 |
| Renderer | 232 / 0 / 3 | 241 / 0 / 3 |
| Live bark probes (renderer subset) | — | 7 / 0 / 0 |
| Forest | 11 / 0 / 0 | 11 / 0 / 0 |
| Forest continuity | 5 / 0 / 0 | 5 / 0 / 0 |
| Canopy terms | 7 / 0 / 0 | 7 / 0 / 0 |
| CPU and device curve comparison | — | 5 / 0 / 0 |
| Bark distance, smooth means, grain | — | 1, 1, 2 passed with no failures or ignores |
| Vitest landscape competition | 3 / 0 / 0 | 3 / 0 / 0 |

The R2 renderer Wasm build emitted zero warnings. TypeScript reported zero errors. The minimal core configuration retained its R1 unused import warnings. A new test re-export was restricted to its geometry consumers and the minimal suite passed again. Both revisions had zero prewarm pixel changes, 0.0000 maximum stopped MAD and 0.00000 stopped jump. The approach mean/p95/max changed from 3.4791/13.2354/15.6117 to 3.2728/12.1702/14.0702 and peak jump from 0.25837 to 0.25021 with three evictions in each run.

### Independent review and regressions

The first three reviewers identified overlapping gaps in the atlas probes, wood validation and geometry, stage metadata and sky lighting. The test shaders now validate before device selection. A device refusal fails a check. Tests read disabled ridges from the live atlas. With zero sunlight, varying the shadow lookup changed RGB before the sky term was separated. Invalid depth could be concealed by derived furrows. An untwisted taper could lose a crest of 1.087 mm. All three cases failed before the fixes and passed afterwards.

The second review found two more geometry cases. A horizontal limb tapering from 29 to 10 mm lost 0.864 mm on the narrow axis. The reference kept 62 vertices on an unlobed bend where the device emitted 50. Both tests failed on the first fix and passed once both plans accounted for the gravity ellipse and used effective depth for cubic tightening. The generation guard flagged the ellipse transition endpoint. The inventory records its role in the error estimate. It places no limit on ring radius.

The third review reproduced a four-ring reservation for a reduced curve needing twenty and a 0.2936 px polygon deviation at a 0.25 px allowance. The fixes cover all reachable reduction levels during allocation and account for projected load when choosing polygon sides. The level traversal visits fewer than twice as many full stretches as the original level, plus partial ends. Buffer demand is calculated on submission. Both new cases passed among eight plan tests. No thresholds changed.

The fourth review found a shaped cell whose polygon grew from 24 sides to 48 even though its profile bypassed the gravity ellipse. The correction excludes these cells in both plans. The regression checks 24 sides on screen and 384 in the strict 7 µm coarse plan. The ninth plan test and the five device comparisons passed. The fifth independent static review by Main Codex gpt-6.3-astra high returned **SHIP** on `943923a77fcd2c73cf1cc3cce17db212854b7bc8`. All S1–S10 are resolved. The proof-only closeout under .flow skips separate code review per AGENTS.md.

### Single matched valley capture

**Timing passed. Memory missed.** The one 1,024-tree RTX 3080 run at `943923a77` averaged **11.518375 ms** over eight 1920 × 1080 poses, 0.134250 ms below R1 and 0.188375 ms above R3. Peak settled allocation was **1,198.61 MiB**, up 113.46 MiB over R1 and 98.61 MiB above the 1,100 MiB threshold. One sample per pose cannot establish a sustained speedup or frame pacing.

The command was `telperion-heavy 8 --threads 4 -- cargo run --profile ci -p telperion-render --example forest_flythrough -- --keyframes .flow/evidence/continuous-tree-space-fidelity/raw/r2-keyframes`. It built the same 16,063,311 coarse leaves in 18.4 s versus 16.3 s. All eight poses have identical H/M/F/C counts to R1. The camera, moods, 20-frame settling and last of three GPU readings match R1.

| [PNG](raw/r2-keyframes/) | R1 ms | R2 ms | Vegetation / selection / shadows / surface ms | Draws | R2 inspection |
|---|---:|---:|---|---:|---|
| keyframe-0-00.5s.png | 4.311 | 4.286 | 4.28 / 0 / 0 / 0 | 58 | Strong mountain depth. Low contrast washes away the far stand. |
| keyframe-1-04.0s.png | 8.635 | 6.642 | 4.85 / 0 / 1.79 / 0 | 60 | Silver trunks stand clear of the river. Thin conifers still blend into the mist. |
| keyframe-2-08.0s.png | 10.480 | 10.490 | 7.46 / 0 / 3.03 / 0 | 77 | Distinct pale crowns and dark spruce. The right hill has areas of near black. |
| keyframe-3-11.5s.png | 13.841 | 13.459 | 10.70 / 0 / 2.76 / 0 | 109 | The right bank resolves more side branches. Dense ground cover stays dark. Highest vegetation cost. |
| keyframe-4-14.5s.png | 15.659 | 17.100 | 10.38 / 1.58 / 2.91 / 2.23 | 94 | Slowest, over a 16.67 ms frame. Surface cost rose from 1.40 ms. Left crown has fewer black points but still looks stippled. |
| keyframe-5-17.5s.png | 13.253 | 13.357 | 10.22 / 0 / 3.14 / 0 | 109 | Best backlighting. The white stem nearly clips. Several low birch branches repeat at the same angle. |
| keyframe-6-20.5s.png | 15.981 | 15.871 | 9.57 / 1.26 / 3.75 / 1.28 | 113 | More legible right-hand branches at native scale, but leaves still merge into flat green bands. |
| keyframe-7-24.5s.png | 11.061 | 10.942 | 4.97 / 1.03 / 3.88 / 1.07 | 67 | Strong ridge silhouettes. Gaps on the right slope are conspicuous. |

I inspected all eight frames and compared native-scale R1 and R2 crops at 14.5 and 20.5 s. The largest visual gain is on shaded foliage. The R2 lighting preserves distinct branches and reduces dark stippling. Fine-crown breakup remains visible and stills cannot establish temporal shimmer.

The **22,369,600-byte** material atlas remained unchanged at four live bark and four live leaf layers. In MiB the wood bucket rose from 380.68 to 489.49, foliage from 420.96 to 420.97, Hero pool from 190.98 to 191.61 and terrain including reflection from 56.61 to 60.60. GPU table, undergrowth and post remained at 0.71, 4.00 and 9.89. Totals use allocated bytes before driver padding. Wood includes curves, shadows and uniforms. The breakdown cannot identify a single responsible buffer. Prioritize separating occupied and allocated bytes for those buffers on small stands and profiling the 14.5 s surface pass before changing the material resolution.

### Live browser

The built-in browser could not supply WebGPU. The isolated queued `npm run test:landscape` passed in headless Chromium Vulkan at 1280 × 720 with **zero errors**. The earlier terminal session ended during the Wasm build, 18 seconds into its live step. Running the check in its own queued user service preserved the full result. Both R1 and R2 reached 256 mature trees after 10,120 steps and 37 compactions.

| Metric | R1 | R2 |
|---|---:|---:|
| First tree, ms | 799.6 | 1,157.6 |
| Maturity, s | 89.50 | 91.3112 |
| Growth p95, ms | 33.3 | 33.3 |
| Moving median / p95 / max, ms | 16.7 / 16.8 / 66.7 | 16.7 / 16.8 / 33.4 |
| Sampled tour time, s | 16.65 | 17.83 |
| Heroes / uploads in motion | 6 / 14 | 6 / 15 |
| Skipped / total frames | 337 / 5,528 | 358 / 5,564 |
| Settled memory, MiB | 297.37 | 319.68 |
| Errors | 0 | 0 |

Both saw four uploads and a Hero count delta of three after stopping. This moving window varies between runs. Compare stopped MAD using the separate deterministic streaming test.

## R3 integration

[Follow-up spec](../../specs/continuous-tree-space-r3.md) · 12 Dec 2026 · native RTX 3080 · [Hero](raw/r3-hero/) · [Valley](raw/r3-keyframes/) · [Browser](raw/r3-browser/)

### Close shoots

At 160 pixels per metre, the 1.5 mm shoot starts at a projected radius of 0.24 px. The regression counts missing rows and checks that no row touches more than two columns. The eight-tree case submits the refined mesh through the streaming API. The full-weight perspective stroke uses the same forward depth and screen-plane correction in both renderers. The readback checks physical material radius separately at 10% and 30% detail weight.

| Reproduction | Standalone missing / 145 | Eight streamed trees missing / 1,160 |
|---|---:|---:|
| R2 with a 0.75 mm tip | 10 | 1,051 |
| First coverage adjustment with a 0.30 mm tip | 17 | 191 |
| Before depth correction, wide lens with a 0.75 mm tip | unmeasured | 170 |
| Final, both tips, centered and wide lens, each test | 0 | 0 |

On the matched 128-tree stand the nearest eight trees at 14.5 s and nearest ten at 17.5 s reached full detail. Keep 380 px and the 16 slots. The detail packer retains both endpoints of every valid run and the test reads the twig endpoints back from packed points. The 2 mm simplification bounds chord and radius error together. The straight three-point repro still joins its endpoints when reduced to a single segment. This checks raster continuity and retention, without proving that every authored leaf touches its parent surface.

### Occupancy diagnosis before the valley capture

Use the native flight poses on the eight closest placements to the 14.5 s camera, then the first 128 placements from the same valley. Temporary instrumentation summed live spans before reading buffer allocations, and sampled transient demand after settling. The following amounts are bytes, excluding driver padding. Each live static and resident total equals its allocated total on these settled stands.

| Stand and measurement | R1 | R2 | R3 |
|---|---:|---:|---:|
| 8 static wood | 608,180 | 815,476 | 815,476 |
| 8 resident curves | 608,896 | 700,880 | 590,168 |
| 8 total MiB | 126.50 | 126.87 | 124.10 |
| 128 static vertices and indices | 16,276,272 | 23,918,232 | 23,918,232 |
| 128 resident curves | 15,897,520 | 19,066,000 | 16,060,504 |
| 128 wide shadow wood | 7,033,736 | 10,377,236 | 3,200 |
| 128 near shadow wood | 2,724,600 | 4,010,968 | 1,544 |
| 128 peak vertex demand / allocation | 23,719,608 / 62,035,908 | 28,631,724 / 62,677,560 | 49,965,784 / 62,677,560 |
| 128 peak index demand / allocation | 4,658,784 / 10,779,264 | 5,614,068 / 10,895,904 | 9,505,824 / 10,895,904 |
| 128 transient including scratch | 121,161,472 | 123,117,340 | 123,117,288 |
| 128 wood including 176 uniform bytes | 163,093,776 | 180,489,952 | 163,100,944 |
| 128 total MiB | 515.63 | 533.93 | 495.39 |
| 128 mean GPU ms | 6.199625 | 6.194500 | 6.035250 |

R2 emitted more real vertices and indices. CPU sizing alone measured 51,666,340 vertex and 27,274,824 index bytes across the R1 valley's static meshes. The R2 values rose to 77,282,524 and 41,045,688 bytes. The standalone reduction-level demand bound does not allocate the forest buffers. Keep the precision fix. Instead reuse the local indices for both cascades and the mirror, store the tree once per job, derive the adjacent endpoint and apply output growth headroom only once. In isolation, sharing indices and compacting segments matched all 16 small-stand PNGs byte for byte before the final coverage adjustments. The 128-tree Hero pool fell from 183.32 to 164.88 MiB and terrain including reflection from 31.50 to 27.99 MiB. Reflected draws now count each indexed command.

### Browser and review

The built-in browser lacked a WebGPU adapter. The queued Vulkan run of `npm run test:landscape` used the live server at localhost port 5179 with the same SHA-256 as the rebuilt renderer Wasm, `3e6eecf237ca92b788e09a34ab0c83a1176f6da5a6024d6e65d2afdff7a0eb0e`. The renderer build emitted zero warnings, TypeScript had zero errors and all three landscape competition tests passed.

On 256 trees, the R2 reproduction logged zero uploads and zero Heroes before the last year. The R3 run showed its first Hero at step 4,292, a maximum of 11 and 71 uploads during growth. The [growth still](raw/r3-browser/landscape-growing.png) shows H 1 at 42%, year 18/68, with a fine branch network on the left bank. Younger, unfinished trees still use coarse wood. There were 10,120 steps and 37 compactions. First tree 1,211.4 ms, maturity 88.7304 s, growth p95 33.4 ms and peak allocation 488.95 MiB.

The motion check now starts at Creekside to remove dependence on the time the last tree finished. It measured 10 Heroes, four *additional* uploads and 16.7 / 16.7 / 16.8 ms median / p95 / max. No page or console errors. Across growth and motion, 468 of 5,411 frames were skipped. Settled allocation was 360.77 MiB at 21.80 s. The browser still finished four uploads and changed its Hero count by three during the stopped interval. The deterministic streaming test separately reported 0.0000 maximum stopped MAD, 0.00000 maximum jump and zero prewarm shadow pixels changed. The R2 motion sample at 17.83 s covered a different stretch, so its memory and upload counts are not directly comparable.

Three independent Main Codex review rounds covered the complete R3 diff from `b8192114d`. The last reviewed code at `101a96b41b77438f134f73de9b6ec65fcc493700` received SHIP after the projection, material, reflection statistics, documentation and generation inventory fixes. Only tracked evidence and spec closeout follow that review, exempt under the repository's evidence-only rule.

### Narrow checks and Hero inspection

All commands ran under `telperion-heavy 8 --threads 4 --` with Cargo's ci profile. Every suite below had zero failures. The core minimal build still prints its existing unused import warnings. Filtered checks overlap the library totals.

| Suite | Passed | Ignored |
|---|---:|---:|
| Generation limit guard | 2 | 1 |
| Compile size | 2 | 1 |
| Conformance | 5 | 1 |
| Core library | 487 | 35 |
| Core library without default features | 137 | 4 |
| Render library | 241 | 3 |
| Tessellation plan | 9 | 0 |
| Curve | 5 | 0 |
| Twig coverage | 2 | 0 |
| Forest | 11 | 0 |
| Forest continuity | 5 | 0 |
| Canopy terms | 7 | 0 |
| Bark distance | 1 | 0 |
| Grain | 2 | 0 |
| Smooth means | 1 | 0 |

The 40 Hero stills repeat R2's age, seeds, lighting, size and cameras. I reviewed the contact sheet, enlarged the oak and birch views and compared the bare birch junction at 1:1. The lower left drooping arcs now remain legible against the green horizon. The foliage views reveal a connected network through the birch leaves, with darker shoots under the oak clusters. The birch's blunt limb ends and wiry outlines remain visible. Its lower skirt is still narrow. The pale close trunk and shaded oak bark retain the R2 treatment.

### One 1,024-tree flight at 1920 × 1080

**Pre-fix capture.** This measurement predates free-look, earlier Hero arrival and the renderer gate fixes. The single authorized R3 run used the unchanged eight poses, native ci example and default moods. All eight tier counts match R2. GPU mean **12.575750 ms** missed the 12.0 ms requirement by **0.575750 ms**. Peak settled allocation **1,098.06 MiB** passed by **1.94 MiB**. R2 measured 11.518375 ms and 1,198.61 MiB. The atlas stayed at **22,369,600 bytes**, four live bark and four live leaf slices.

| [PNG](raw/r3-keyframes/) | R2 ms | R3 ms | R3 vegetation / selection / shadows / surface ms | Inspection |
|---|---:|---:|---|---|
| keyframe-0-00.5s.png | 4.286 | 4.955 | 4.95 / 0 / 0 / 0 | Hazy crown layers remain distinct at the ridge. |
| keyframe-1-04.0s.png | 6.642 | 6.702 | 4.96 / 0 / 1.75 / 0 | Fine treetops against the light, low contrast in the distance. |
| keyframe-2-08.0s.png | 10.490 | 11.393 | 8.09 / 0 / 3.30 / 0 | Bright birch line stands out against dark ground. |
| keyframe-3-11.5s.png | 13.459 | 15.159 | 11.88 / 0 / 3.28 / 0 | Dark bank and foreground evergreen overlap. Highest vegetation time. |
| keyframe-4-14.5s.png | 17.100 | 17.867 | 11.41 / 1.41 / 3.24 / 1.81 | Slowest frame. The native right crop now shows shoots between separated oak leaf sprays. Shaded wood still merges into the crown. |
| keyframe-5-17.5s.png | 13.357 | 14.904 | 11.50 / 0 / 3.41 / 0 | Native left crop shows a much more connected birch. The drooping tips can look like angular wire against sky. |
| keyframe-6-20.5s.png | 15.871 | 17.514 | 10.66 / 1.22 / 4.23 / 1.40 | Second frame above 16.67 ms. Highest shadow time. Very dark hillside. |
| keyframe-7-24.5s.png | 10.942 | 12.112 | 5.82 / 1.00 / 4.14 / 1.15 | Creek and canopy read clearly again in the wider view. |

The 100.55 MiB decrease comprises wood 489.49 → 419.34 MiB, Hero pool 191.61 → 171.85 MiB and terrain including mirror 60.60 → 49.97 MiB, subject to rounding. Foliage held at 420.97 MiB. Mean component times from rounded pass measurements show vegetation +0.855 ms and shadows +0.261 ms, with selection and surface slightly cheaper. One sample per pose cannot identify a particular bottleneck. The clearest next experiment is to measure the cost of expanding fine near-camera ribbons outside the visible frustum and profile their draw and shadow work separately on the small stands. Preserve prewarm, close-up coverage and the unchanged tier policy. This experiment and a further large capture require a separate decision.

### Operational friction

The R1 comparison waited 90 seconds behind live QA and compiled in a separate target. Native verification queued for about three minutes behind browser work, and Vitest's native helper setup took about 104 seconds. Group checks into a single admitted service and reuse only that checkout's outputs. The built-in browser lacked a hardware adapter, so live telemetry used the scripted Vulkan harness. These are local scheduling and setup issues. No repository scheduling change.

## Landscape free-look

The operator accepted the R3 timing miss for shipment. GPU and Far-tree work remain separate. The [camera follow-up](../../specs/landscape-free-look.md) changes TypeScript and its tests only. The original R3 capture remains the native proof.

On 12 Dec 2026 the embedded browser lacked WebGPU, so headless Chromium with Vulkan drove the served landscape on port 5179. The network Wasm and local build matched. In a paused 64-tree Creekside view we observed the renderer's real camera calls. Dragging 90 px right and 38 px up moved the eye 17.4341 m on the base. On `89608bef4` it moved 7.3 × 10⁻¹⁵ m while retaining a 24.5415 m view distance. A −100 px wheel event translated the eye 1 m with no measurable turn. Opposite right and Shift pans returned exactly. W flew along the view. A steep downward dolly reached 1.5 m terrain clearance and turning there did not shift the eye. No browser errors or failed requests. The new desktop hint fits at 1280×900. At 390×844 and 375×812 the existing compact layout fits with the desktop hint hidden.

- Vitest passed 8 camera and 3 competition checks. TypeScript passed. Both pre-gate Rust guards passed 2 with 1 ignored measurement each. Review returned SHIP in round 2 after regressions proved the Grove floor and tour turn fixes.
- `npm run test:landscape` passed on 256 trees. First visible tree 1,069.8 ms, maturity 90.954 s, 10,120 steps, first Hero at step 4,134, 68 uploads and up to 10 visible Heroes during growth. Growth p95 33.4 ms. Moving p50/p95 16.7/16.8 ms, maximum 50 ms. Settled 349.41 MiB. Zero errors.
- Local queue waits included a 30-second reproduction admission and about one minute for the guards behind Vulkan QA. Keep GPU work serialized. No product change needed.

## Earlier Hero arrival and renderer gate

The [approach change](../../specs/landscape-early-twigs.md) keeps 16 slots and moves the landscape prewarm request, first detail and full detail from 190/209/475 to 110/121/275 normalized pixels. The 0.8 s predicted query still runs. The 25–65 px/m coverage ramp is for detailed shoots. Coarse forest work retains 45–105 px/m. The perspective CPU path and standalone Hero use the same earlier footprint. Eight streamed shoots at 65 px/m went from 70/400 missing scanlines to zero, at most two columns wide. The 160 px/m close views still passed. Prewarm shadow changes were zero, maximum stopped MAD 0.0000.

The [gate follow-up](../../specs/fidelity-render-gate.md) resolves the four failures in the first full gate on `b82c63cc5` (1,305 passed, 4 failed, 53 skipped).

| Contract | Before | Result |
|---|---|---|
| Bark relief | A geometry input changed the mesh | With both geometric furrow strengths zero, both meshes hash to 9947438540253957983. A 20 mm ridge on the lower stem resolves the shading signal at 160×160. |
| Birch resolution mean / p95 | 4.7861 / 17.25, then 4.8434 / 17.50 after the earlier stroke | 4.0385 / 14.75 under 4.05 / 17. Identical redraw. |
| Local cover | Upper face 0.64 vs underside 0.49 rounded, below required difference | A quadratic response admits oblique sky with partial cover. Both face differences exceed 0.15 and both underside ratios stay under 0.8. |
| 6% crown prefix | Oak ratio 1.506 | Oak 1.496, beech 1.320 and spruce 0.861. Filter the atlas using the physical leaf footprint. Keep counts, area scale and shadow policy. |

Attenuating all bark detail together reduced depth and weathering below their visibility limits. Instead, attenuate unresolved slopes separately and share the WGSL sampler source across draws. Depth and weathering differences are 0.2434 and 0.4191 code values against a minimum of 0.2. Surface relief, canopy, LOD, conformance, forest, curve and guard checks passed in one targeted run (87 passed, 4 ignored measurements). Fifteen focused Vitest tests passed, including two that failed on the original pool.

Independent review exposed two handoff faults. A queued prediction could wait indefinitely and block every closer mesh. Give it at most the 0.8 s prediction interval before allowing the closest ready request through. At 121 px, zero-blend Hero promotion jumped from 5.4835% to 8% of the crown. The Hero glide now starts on the same distance curve as Far and Mid. Both regressions failed first and now pass.

On an RTX 3080, scripted Vulkan Chromium at 1280×900 grew 64 trees with the tour paused, then jumped to Creekside at 16 s. The old view showed 2, 4 and 8 Heroes around 0.2, 0.5 and 1 s. The revised view showed 7, 8 and 15, reaching 16 at the 2 s sample. The opening views already had 1 and 5 respectively. The shortest observed interval between submissions fell from about 133 to 48.0 ms. These are individual observations with variable growth timing. The [Creekside view](raw/motionfinal.png) shows fine shoots along the left bank. Small isolated marks persist in distant crowns and the hillside stays dark.

In the 256-tree motion window, letting all ready uploads bypass a pending prediction produced 38 uploads and 66.6 ms moving p95. An indefinite hold gave 16.8 ms but could starve a close tree. Bounding the wait alone yielded 25 uploads and 50 ms. Keep one decode per frame at most, at least 45 ms apart. During motion, use the last decode and draw cost to pace submissions toward a tenth of main-thread time. Workers finish the active request, then serve mature refinements before queued annual work on the same worker.

The final Vulkan browser test on port 5179 recorded first visible tree at 1686.8 ms, maturity at 105.783 s, 10,120 annual steps, 37 compactions, first Hero at step 2,999 and 128 uploads with up to 16 Heroes during growth. See the [growth view](raw/motion-final/landscape-growing.png). Growth p95 was 50.0 ms. Creekside motion had 9 more uploads, p50/p95/max 16.7/16.8/100 ms, 401.67 MiB settled and zero browser errors. The stopped interval saw 13 more uploads and a Hero count change of 10. Long individual frames remain possible. The served Wasm matched the local build byte for byte. TypeScript and the warning-free render build passed.

The queued checks waited one minute for admission, native helper setup took about 110 seconds and formatting waited two minutes behind browser QA. Batch dependent checks together. No repository scheduling change.

Main Codex gpt-6.3-astra high returned SHIP in round 2 on `48e887a76` for the two follow-ups together.
