# Twig parity · Phase 1 · 17 Dec 2026

At eaac34859fa7c1b10d593ec9c22a5c5f1f67d63d both cameras already surface live curves. The clearest difference is a closed flat disk in Hero versus a tube with no ordinary end face in Forest. Fine forks miss structural contact blending in both. A blanket increase in tessellation would keep both defects.

## What the RTX showed

NVIDIA GeForce RTX 3080, Vulkan 620.85.02. All builds and GPU jobs used `telperion-heavy 8 --threads 2 --`, ci profile. Unchanged production sources. No 1,024-tree captures. Inspected both contact sheets and individual beech and oak details. Files below are local to this worktree under `.flow/evidence/gpu-twig-quality-parity/raw/`.

- `terminal/{preset}-{socket,tip}-{bare,leaf,forest}.png` (36). First two states use Renderer. Third uses one tree in ForestRenderer at the same pose, Hero tier confirmed in all 12. See `terminal/sheet.jpg` in bare, leaf, Forest order. Especially `terminal/oregon-white-oak-tip-{leaf,forest}.png` — Hero curves through the right elbow, Forest facets it and shows a black opening at centre. Compare the straight-sided, almost uniform shaft with the textured bearer. The oak socket has an abrupt boundary. Beech and spruce have rod-like, square ends. Birch and willow retain slender silhouettes. Telperion bare shows an especially distinct bright cap. Leaves obscure several views including the Telperion socket, so those frames establish occlusion only.
- `{preset}-{socket,tip}-{bare,leaf}.png` (24) and `sheet.jpg` include internal run ends. Inspect `european-beech-tip-bare.png` for a bright flat face, `silver-birch-socket-bare.png` for abrupt material change and `weeping-willow-tip-bare.png` for the intersecting joint. The oak and birch bare tip overview had transient scales 2 and 8. Use the settled terminal set for comparisons (scale 1, zero overruns).
- Reproduce with `bash raw/terminal/probe.sh` from the repository using the full script path under the queue after building the three examples. The raw probe links to the unchanged libraries. Use all six ids below as arguments. Seed 101, age 8 years, mesh::drawn, default scene, figure off, 960×640, FOV 38°, near .002 m, far 120 m. Pose recipe for a terminal run with first/last centres p,q and d = normalized(p.x,0,p.z) uses target p with eye p + .23d and target q with eye q + .14 normalized(d + .5 normalized(q−p)). Freeze the base poses from terminal/probe.log for B. Terminal here means no child run in the packed hierarchy, without a claim about biological bud fate.

|Preset|Fine runs / all|Fine points|All fillets|Terminal first point|End radius mm|
|---|---:|---:|---:|---:|---:|
|oregon-white-oak|181 / 189|690|0|342|2.46|
|european-beech|663 / 677|3035|1|1135|2.12|
|silver-birch|272 / 280|1436|0|1146|0.78|
|telperion|488 / 614|2143|15|2543|4.29|
|norway-spruce|546 / 554|1422|0|1136|1.08|
|weeping-willow|104 / 111|602|0|197|0.93|

Fine = largest run radius below Forest's 14 mm cutoff. **0 of 2,254** fine runs carried a fillet. This classification includes small structural axes. The original NodeKind is absent on CurveRun.

## GPU measurements

Native 1920×1080. Build `cargo build --profile ci -p telperion-render --example frames --example forest_grove --example headless`. Three sequential repetitions of `SEED=11 target/ci/examples/frames oregon-white-oak full whole close` (age 40, 4× MSAA, valid, scale 1, no overrun) and `target/ci/examples/forest_grove --no-stills` (stock eight presets/seeds/placements, 314,850 leaves, reported GPU 262.34 MiB including 39.95 wood). Use GPU total_p50_ms, excluding the frames CPU fence metric. Hero uses 8 conditioning + 8 warmup + 120 measured, Forest 16 + 60. Raw default1…3.json, grove1…3.log, base.log. Shared desktop, no exclusivity claim. These are diagnostic baselines, never a speedup claim.

|View|GPU p50 median [min–max] ms|Median p95 ms|Curve p50 ms|Frame draws|Fine vertices / all wood|Fine triangles|
|---|---:|---:|---:|---:|---:|---:|
|Hero whole|2.5723 [2.5708–2.5910]|2.6053|.9948|15|89,523 / 116,976|89,682|
|Hero close|4.0067 [4.0033–4.0305]|4.3046|1.8158|15|104,027 / 179,164|171,416|
|Grove establishing tiered|2.817 [2.807–2.825]|2.831|cached|26|478,761 / 643,700|318,288|
|Grove establishing wind|3.157 [3.127–3.159]|3.176|cached|26|478,761 / 643,700|318,288|
|Grove wide tiered|1.031 [1.020–1.038]|1.039|cached|22|44,970 / 144,852|29,596|
|Grove close oak|2.844 [2.834–2.875]|2.886|cached|26|145,758 / 257,361|98,056|
|Grove close birch|4.054 [4.042–4.054]|4.075|cached|24|640,565 / 809,038|428,582|
|Grove close spruce|7.286 [7.246–7.540]|7.838|cached|21|377,399 / 499,528|251,338|

Counts come from separate post-frame GPU readbacks. Hero uses curve_mesh (count.log, eight settle draws, figure off), Forest an isolated diagnostic wrapper over unchanged modules reading each active slot's indirect arguments, output indices and 44-byte vertices (observe.sh, obs.log). Verified index counts equal demand. Zero twig-only draws or dispatches. Both depth and colour traverse the same targets. Forest nonempty slots respectively 5/5/5/3/4/2. Hero fine tube/ribbon triangles respectively 2,574/87,108 whole and 138,804/32,612 close. Counted **emitted material radius <14 mm** after chart decoding, triangles with all three vertices below threshold. This counts narrow ends of large runs and tapered ribbons too. It is an exact radius census, not a lineage census. The mature oak carried 7,491 fine runs of 7,552 with 27,891 fine points and zero fine fillets. Expanding every one into 520 words would add 15,581,280 bytes before padding and refinement.

A moving-camera check (raw pan.rs, pan.log, unchanged renderer, same warmup then add .01 m to camera x per measured frame for 60 frames) forces fresh compute. One run, GPU total / surfacing p50 in ms was 3.571/.672 establishing, 3.899/.674 wind, 1.670/.437 wide, 3.519/.419 oak, 4.984/.641 birch and 8.065/.377 spruce. Stationary grove surfacing reports 0.000. See forest/curve_arena.rs:475–491 and forest/passes/record.rs:16–32. Exact exclusive twig milliseconds are unobservable on this base. Shared dispatches execute mixed work, Session timestamps pass boundaries (timing.rs:141–193). Subtracting two different trees cannot give an exact time.

## Source audit

Line numbers at the pinned commit. C = crates/telperion-core/src/pipeline, R = crates/telperion-render/src, S = R/shaders. These are source findings, with visible effects above.

- C/grow/twigs.rs:107–210,394–493,665–804,980–1127 expands keyed carried cohorts from sagged bearers, with eased corners, flare, fork taper, radius floor and coarse collapse. C/grow/twig_steer.rs:55–124,172–299,336–478 controls turning, spacing and droop. A bud changes direction (twigs.rs:321–359). It supplies no terminal skin. C/surface/paths.rs:67–110 pins carried edges and separates incompatible straight tangents. Preserve these seats. Unpinning them can separate leaves from wood.
- C/surface/samples.rs:175–218,257–368 eases girth and sinks the child cap, with fork swell. Local relief starts at 11 mm, shoulders.rs:87–89,225–311 weights structural tissue from 35 mm. C/surface/curve.rs:233–318 ranks runs and resolves parents. curve/fillet.rs:11–23,203–262 excludes r ≤25 mm and fades by child/parent ratio. Hence small runs meet by overlap without the parent chart, shared contact normal or return skirt. S/fillet.wgsl:20–88, cambium.wgsl:2–50, collar.wgsl:5–50 implement contact, sites and buttresses. They cannot reconstruct absent contact data.
- C/surface/build.rs:23–34,80–99 and C/../pipeline.rs:357 use a 0.2 mm polygon error floor for the CPU export with three sides minimum. C/surface/encode.rs:10–60 folds normals and coordinates. C/../mesh.rs:19–45,87–90 distinguishes build from drawn. C/surface/curve/pack.rs:20–54,78–110 packs 32-byte points with 5 sky bits, transported frame, along and radius, 16-word clusters. CPU screen reference curve/tessellate/plan.rs:63–189,437–550 and curve/tessellate.rs:241–361,472–487 mirrors Hero. CPU export and adaptive reference are distinct consumers.
- R/wood.rs:60–69, R/curve.rs:25–55,221–230,439–474,527 and curve/draw.rs:184–211,299–300 upload one limb word per cluster, budget camera and sun, dispatch eleven stages and draw tubes and ribbons indirectly. S/curve.wgsl:1–66 and curve_walk.wgsl:227–346,416–455,472–562 use half-pixel error, retained-point ladder and Hermite centres with **linear radius** and separately interpolated slope. Ribbons below 1 px radius use three vertices per station and four triangles per span. S/curve_emit.wgsl:133–188,218–225,262–318 closes tube stretches with flat fans including internal transitions. A CAP_END bit alone cannot identify a biological tip.
- R/forest/hero_pool.rs:156–175 packs promoted geometry. forest/curve_arena/pack.rs:20–32,266–326,338–411,423–475 retains base runs ≥14 mm when present, simplifies at 4 mm or min(2 mm, half minimum radius) for fine detail. Two words per segment. sites.rs:116–174 inserts samples at sites and fillets. S/forest_curve.wgsl:75–106,337–437,579–628,871–911,975–1038 fades detail, culls below .18 px subject to ribbon weight, emits six vertices and four triangles for a ribbon below 1.15 px or two 8–24 sided rings and a zipper. Central slopes soften normals, but the centreline remains a chord. Only felling generates a fan. S/ribbon.wgsl:5–28 covers subpixel strokes. R/forest/passes/record.rs:206–222,274–291 draws active pages. StaticWood is not this path.
- R/shaders.rs:85–105,128–180 assembles both variants. S/wood.wgsl:199–205,222–258,291–353 and forest_wood.wgsl:20–44,339–403,424–486 already blend shoot colour by radius. Age influences roughness but the shoot colour weight does not independently drive gloss. S/bark.wgsl:91–205 gates shallow normals, grain and pigment with smoothstep(4,13 mm,r), zero below 4 mm. Displacement rejects r ≤ max(ridge,25 mm) at :225. telperion-materials/src/shaders/material_math.wgsl:63–74,347–376 gates ridges and parallax separately. Mature fissures on tiny wood would be disproportionate. Hero includes plates.wgsl and smooth.wgsl:35–125 for parameterized lenticels. Their groove is scaled down on fine radii. Forest lacks this analytic row and mixes to pigment-only below 1.5 px, fully by .55 px. S/chart.wgsl:1–11 and bark_storage.wgsl share chart decoding and tissue shading. S/wind.wgsl:80–145 bends limbs and fine wood, shadow.wgsl:15–26 reads Hero impulses. forest_shadow.wgsl:28–34,51–77 omits contact slots, fades the near overlay and handles cuts. Keep motion, culling and caster tests in scope.

## Development checkpoint after approval, 17 Dec 2026

The standalone CPU fixture at 355ea4471 failed on the original geometry with “missing rounded tip” and passed with the new plan. The first Hero GPU implementation passed `the_device_surfaces_the_wood_the_cpu_reference_does`. Recheck after the lane changes. The first matching WIP captures are in `raw/B` against `raw/terminal`, including separate Forest bare shots with the same geometry, leaves cleared and the flower mesh removed. These predate the Forest scheduling experiments. The Telperion terminal crops show the end normal turning in both renderers. These checks are preliminary.

Development probes only, GPU ms on the RTX 3080. The locked comparison still requires five runs of each frozen binary in order. Attempts below use the audit examples. Each JSON or log contains the per-view p50 and p95.

| Trial | Change | Observation |
|---|---|---|
| raw/try1 | First geometry | Hero whole and close 2.703 and 4.245, above baseline |
| raw/try2 | Parallel Hero trial | Disjoint timestamps after an incorrect shader edit, rejected |
| raw/try3 | Four lanes per Hero ring, rank angular edges directly | 2.389 and 3.658, retain for validation |
| raw/try4 | Filtered shoot skin, spare material words, skip dormant displacement | 2.373 and 3.647, Forest stationary oak 2.948, further work needed |
| raw/ft5 | Light wood after foliage against existing wood depth | Stationary oak 2.842 to 2.838, birch 4.032 to 3.973, wide 1.033 to 1.040 |
| raw/ft6 | Two lanes per Forest segment | Moving establishing surfacing 0.671 to 0.399, wide 0.437 to 0.223. Stationary wide 1.026 to 1.035 and spruce 7.251 to 7.303 |
| raw/ft7 | Share wood and leaf shadow taps and mask invalid samples | Stationary establishing 2.825 to 2.733, wide 1.025 to 1.028, birch 4.023 to 4.092. High tails, e.g. establishing B p95 4.181. Trial pending a clean comparison |

### Fixed CPU export decision for host

The adaptive CPU reference and GPU share the curve. The separate fixed CPU export sweeps one ring per node plus two fan centres, with node contacts indexed against that layout (C/surface/rings.rs:231–253,526–530,575–590 and C/surface/build.rs:384–472). Its five arrays need 21 bytes per vertex plus 2 bytes per index (C/surface.rs:129–150). The age-40 oak seed 11 census (`raw/footprint.rs`, `raw/footprint.log`) found 7,552 runs, 7,516 shoot links and 5,363 free tips. Existing static buffers total 9,676,644 bytes. Each additional ring adds a six-index strip per side. Even with only three sides, **one** extra ring per free tip would therefore add 530,937 bytes before chunk splits, and another per exit would add 744,084. At a 12-side ceiling those figures are 1,425,534 and 2,228,160 bytes. This cost is independent of the Forest link table (30,208 bytes of entries, plus header if absent) and does not apply to the GPU upload. No extra rings have been inserted into that fixed export. Host approved retaining the fixed export’s contact and size contract on 17 Dec 2026. Adaptive CPU parity uses Curve::tessellate.

### Review and measurements in progress

In trial ft9 the shared bark sample and unchanged wide shadow taps measured stationary wide at 1.030 → 1.023 ms, oak 2.839 → 2.738, birch 4.262 → 3.838, spruce 7.282 → 7.010. Moving establishing surfacing measured 0.671 → 0.401 ms. One development pair only, before the review changes. The later candidate must still pass the formal protocol.

At 13f2ebf51, the three resolved-shoot CPU fixtures passed, including 24 meridians of a loaded, furrowed, helical bearer. The Hero GPU/CPU comparison, exact sweep and leaf contacts, half-pixel reference, cut faces, Forest blend, packed wire round trips, shader validation and asynchronous neighbor update passed. The generation limit guard reported unclassified numerical and sampling checks, recorded in the inventory for recheck. The detail census measured 46,048 extra bytes before the review changes.

The first review caught a wire compatibility error which round trips within one build would miss. A v7 packed tree needs the old site-only tail. Only the private promotion upload can consume shoot metadata. Other fixes separate continuing axes from exits, test thin free ends of thick leaders, return a closed face at fine run boundaries and include tangent deviation in simplification. The local parent profile covers gravity and the helical furrow law. A fine socket has no individual healed wound or vascular site table.

## Reviewed fixes and candidate 0a724fc74

Real sockets start at bearer spans, never an extension beyond a continuing end. Fine terminal status is independent of a run's largest radius. The Hermite bound applies to the same private detail segments as the shader, including a continuation with neither an exit nor a bud. At this revision four shoot-link tests including the upload census passed, as did both packed-wire round trips, both guards and the Forest GPU profile/closed-bud readback. The latter follows the existing explicit grow response before reading back. An earlier version of this test read an empty first allocation and failed. The four resolved-shoot fixtures, surface/leaf contacts, cut, shader, CPU/Hero comparison, half-pixel, async streaming and promotion tests passed during development. See raw/{narrow2,next,closure,sheets}.log.

### Paired images

All 96 PNGs are 1024×1024 under raw/{A1024,B1024}/{preset}-{socket,tip}-{bare,leaf,forestbare,forest}.png. First two suffixes are Hero, last two are Forest. A is eaac34859, B is 291538bc5. Same seed, age and pose law as above, 12 matching camera records, all 24 Hero targets per build at scale 1 without overflow and 12 leafed Forest checks per build at Hero tier. Raw square.rs links against each checkout's own ci build. The four sheets show socket A and B, then tip A and B. Rows are beech, oak, birch, Telperion, spruce and willow.

In the bare views the oak Forest end loses the dark opening, its bend and nearby hook now tracing the same shape as Hero. Telperion shows a rounded highlight in both paths. Beech's formerly planar end now rolls into shadow. Birch and willow retain their thin silhouettes. The willow socket remains dark where several stems overlap. The base tree's close, nearly parallel oak and willow shoots still cross. This change leaves their growth paths in place. Dense spruce sprays mask the smaller changes. Foliage covers the Telperion socket and willow tip in the leafed pairs, so these show occlusion only. Separate lighting and leaf detail in the two consumers prevent pixel equality.

### Cost of the resolved wood

The mature oak private detail upload grows from 30,991 to 32,459 32-byte entries and 21,714 to 22,238 eight-byte segments. The total increase is **51,168 bytes**, including the directory, links and retained points. Public v7 uses the original site directory. The initial eight-tree allocation reported by forest_grove grows from 262.34 to 262.64 MiB. The final fine census below at 291538bc5 uses the same <14 mm emitted material radius and separate post-frame readbacks as the baseline. No new draws.

|View|B vertices, fine / total|B fine triangles|A and B draws|
|---|---:|---:|---:|
|Hero whole|89,523 / 117,156|89,682|15|
|Hero close|113,825 / 189,310|191,012|15|
|Grove establishing, also wind|497,682 / 667,054|330,956|26|
|Grove wide|54,927 / 156,214|36,232|22|
|Grove close oak|156,350 / 273,571|107,880|26|
|Grove close birch|674,338 / 853,265|455,532|24|
|Grove close spruce|399,937 / 534,172|267,242|21|

### Motion and stability

Birch seed 203 and oak 407 at age eight, bare, 512², Hero and Forest. Repeat the socket camera and sight almost directly along the terminal axis (unit axis plus 0.02 times outward, normalized). Move the eye upward in twelve subpixel steps of distance/4,096, keeping the target fixed. On returning to the start **all eight candidate and eight baseline images matched their initial RGBA bytes exactly**. The largest single-step mean absolute difference across the central 192² RGB samples was 1.3054/255 in B and 1.3143/255 in A. B peaks for socket and tip in Hero then Forest were 1.3054/.1421 and 1.2775/.1161 for birch, .9107/.5519 and .8868/.5467 for oak. These are motion checks on these paths, not a universal bound on shimmer. See raw/motion{A,B}.log.

### Formal GPU comparison

The preliminary preflight with another browser active never entered measurement. Reject raw/abba2 despite all 14 medians being lower. It started at 17:15:00 CET after utilization readings of 1/1/4/5/5%, but pmon logged another headless render at up to 86% SM from 17:15:19 onward. The affected first stationary wide sample read 2.230 ms. Repeat all 30 executable invocations.

Reject raw/abba3 too. The final five utilization readings before 17:18:29 were 0/2/0/2/5%, but chrome-headless used 15% SM at 17:19:45 and a second process used 26% at 17:20:37. The last wide B sample had a 3.164 ms p95. There were other headless renders during the pan. Keep no partial results.

Block raw/abba4 stopped on the first A close. The frames example reported contention (p95 2.5 times the median) after five 0% idle readings. The GPU process list included moving_roots as the sample ended. Discarded.

Reject raw/abba5. Concurrent moving_roots reached 49% SM and chrome-headless reached 18%. Stationary wide B had p95 4.481 ms and stationary spruce A reached p95 24.551 ms. The scratch shell also exited with an error after its last run because I updated the idle guard while the file was open.

**Pre-fix block raw/abba6** on 17 Dec 2026, 17:26:02–17:28:34 CET. Unchanged base eaac34859 and candidate 0a724fc74, with only the evidence commit c231d7d2e added to the checkout. Compare checksums under raw/abba6/sha256. Before starting, 12 consecutive one-second readings of 1, 1, 1, 3, 4, 2, 4, 3, 6, 6, 4 and 4% GPU use. No other render or headless worker recorded SM use by nvidia-smi pmon in this block. This was a shared desktop. Hyprland, an existing Chrome process (12 samples, peak 14%) and MergeFoundry (three samples, peak 2%) appeared alongside the examples. GPU clock 210–1965 MHz including idle. Run order ABBA ABBA AB separately for frames, forest_grove and the moving version. Same profiles, view definitions and sample counts as the baseline. Tier counts, draws and foliage instance counts matched for every view in all repetitions. Every Hero view had valid timestamps, 4× MSAA, scale 1 and zero camera or sun overrun.

Each cell shows the median of five per-run GPU frame p50 values and the full range in milliseconds. The percentage uses B/A minus one. p95 and individual pass columns are medians too. Draw is Hero draw or Forest vegetation. All 14 medians meet ≤0%. The stationary wide ranges overlap. No general speed claim follows from this small margin. Hero close spends slightly more in draw and recovers that cost in surfacing. Median fresh/warm Hero builds were 370.7/100.1 ms in A and 381.3/100.2 ms in B. Eight-tree build and upload for still runs took 1.55/1.49 s A/B and for moving runs 1.59/1.68 s.

At 0a724fc74 all 14 medians were at or below base, from −0.864% to −13.866%. This was before correcting sapling collars.

### Live harness

On 17 Dec the MergeFoundry browser returned null for requestAdapter on Studio and /grove.html. The standalone headless runner raw/live.mjs used Chromium at 1280×900 with Vulkan, unsafe WebGPU enabled and no desktop windows. CDP reported NVIDIA GeForce RTX 3080 via Vulkan 1.4.357, WebGPU vendor nvidia, architecture ampere and no fallback. Studio loaded the European beech with 66,616 foliage instances and its 128×90 canvas sample changed from −1263899815 to 974919638 after orbit and zoom. The eight-tree Grove went from wide (0 Hero, sample 1945119496) to two Hero trees twice, with sample 2051741200 both times. With wind set to zero, drag, W, release and wait. The stopped and 60-frames-later sample matched at 721868936 with two Hero, six Mid and a cached shadow. No console or page exceptions, HTTP errors or failed requests recorded. The page-level screenshots omitted the WebGPU canvas. Canvas hashes and counts came directly from the canvas on the running page.

### Sapling correction at 291538bc5

Review round 2 found that a young trunk at or below 25 mm could use the smooth shoot emitter even inside a buttress. Count and emit could then use different projected radii. The new RTX test failed on the old packing with “root rib lost”. It passed when the affected spans kept the profiled path. The device checks now also read the actual vertex count, check the indirect index count against demand and verify every emitted index and vertex in the detail fixtures. The two groups of five shoot-link and relief tests and both guards passed (raw/r2.log).

Keep fillet support on nonterminal spans that taper below the shoot threshold. The final segment retains the cap where a short fillet reaches that far. Comparing the private page with 70b6aad66 for all 16 trees changed flag words on 76–342 spans in each grove tree, one span in the eight-year beech and 115 in Telperion. Both additional motion seed uploads are unchanged. See raw/equiv.log. No public packing, shader or Hero change in this round. Re-rendered all 48 candidate images. The only PNG byte changes were the two bare Telperion Forest images. Compared pose records and rechecked scale, overrun and promotion. The census above uses the final readback (raw/obsC.log). Rejected the new raw/abba10 attempt when concurrent peel_timing and peel_active workloads reached 78% and 81% SM.

### Sapling test contract

In [the first CI run](https://github.com/DanielKillenberger/telperion/actions/runs/50106755247) at 9789b9137, the render suite passed 539 of 540 with 38 skipped. The local full gate reproduced growing_sapling_keeps_fine_branches_after_trunk_crosses_cutoff at tests.rs:1634. This fixture expected equal public full-wood and private Hero detail bytes despite the deliberately private link directory. All four geometry records matched. The new expectation checks the original four public records, both segments, a valid empty wire tail and exact equality after applying just the two expected private records and the directory and shoot bits for the trunk. No production or threshold change.

### Streamed detail must stay dormant before promotion

The full local gate on 9789b9137 ran 1,301 nextest cases in 937.309 seconds. 1,292 passed, nine failed and 58 were skipped. Besides the seven previously reported GPU cases and the sapling expectation above, eight_tree_shadow_is_identical_when_detail_arrives_before_promotion detected 238 changed pixels in an eight-tree Mid view after a detail page arrived. The new detail surface made selecting the staged geometry visible even when fine wood was at zero blend. The arena now keeps the base curve on a streamed non-Hero at zero blend. A Hero or a retiring tree with a positive blend can still draw the detail page. Re-running the same test on Vulkan recorded **zero changed pixels** and delta (0.0, 0.0), including the existing cached and rebuilt shadow checks. See raw/prewarm-abba13.log. No change to non-streamed recipe selection.

The first direct Chromium readback of the updated profile path returned identical PNG bytes on the two visits to Hero and on the two stationary frames (raw/grove-{close-0,close-1,stop,still}-canvas.png). Unlike the page screenshot, the canvas readback includes the wood. Discarded raw/abba12 before completion because the ongoing local GPU suite appeared in its telemetry. New measurements must follow that suite.
