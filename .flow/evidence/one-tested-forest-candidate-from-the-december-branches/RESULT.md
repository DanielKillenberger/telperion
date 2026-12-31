# December forest integration

The renderer stands on released 81c67123f52b2fa3e057e56ddb2956f576f61369.
Base b223e200fb47a37bfd54ec76b59d65a61e7bf9cd adds specs only. The old
join 68085a93721081d3e50f2d7ddc701c36bfdb1074 mixes growth, cutting,
placing and rendering. Replaying that history would also bring back
pre-release commits from before the squash. The table records the open
heads on 31 Dec 2026. Tests in excluded rows identify what moves with
that work and were not run here.

| PR | Head | Ownership and tests |
|---|---|---|
| #612 | c906f478b3dc9c1c3b834822cf50289243e35f8e | First. Crown attenuation for solo, forest and flower shaders. Keep canopy_terms, then share the sky budget below. |
| #550 | 2c2a7496e6ada9f8e0f2ec295f003c6f43fddd84 | Superseded leaf light. Leave twig projection, inspection and composite out. Prior bare-tree comparison lost cover at 30–45 m. Keep twig_coverage with that investigation. |
| #566 | fa297ce65b3e988f94972d2c8ee10767128406be | Use only the adapted canvas depth saving. Material arrays, bark scratch and segment storage already upstream. Keep caller depth and test both finish programs. |
| #574 | 6d7c01c9a09899e017c4cc65f55d3a4f0ff1eaeb | Use adapted moving resolve and HUD-free timing path. Test motion easing, pauses and return to exact edges. No legacy landscape instrumentation. |
| #616 | 72b827675784428f2ebe6417f1593cd375978cac | Independent. Near caster density follows shadow texel size. CSM test moves the eye. |
| #614 | 871746af7474d95cc562db089dbab5ee1cb639c4 | Second commit. Ease ring corners, retain cached detail and meter leaf arrivals. Relief, slot and foliage selection tests. |
| #617 | 6e89a108ab075402f55ff8b5379d291142023f5f | Third commit, only the delta over #614. Bed culling, curved blades and fern data including final slope fix. Floor projection, stone, wind, reflection and fern regeneration tests. |
| #515 | a597e8034936af1c161d354708076493f679de73 | Separate owner adapts creek after this renderer. Reconcile floor, reflection, pass recording, grass GPU layout, streaming and shader edits there. Repeat creek walk. |
| #589 | 60045129883460adb5d84c61dd774cc0d2c1eca6 | Outside old join. Shade response, shoulder shape and wind lag, forest beech and twig flex tests stay separate. |
| #594 | e95bd9663dc9d98c4bfe8eaa068a6f4ef064794a | Inside join. Joint geometry, seat, pose and curve arena joint tests travel with foliage. Reconcile forest_shoot and relief with #614 before adding. |
| #600 | cc17c933a76fe6ce80abba008dc691192bf38a2e | Inside join. Limb leaf counts, rounding, cut load and pine sun comparisons precede joint placement in the join. Preserve later placing fix bce9d19fd and stub fix fa700be11. |
| #615 | db5024cefcb0c7b8da69351668c5ee498af81c58 | Inside join. Collider subdivision and apart_tests belong before the cut width changes. |
| #618 | d9ff106a6142806d034286426898e6f7c23ffe34 | Inside join via fcbae1899. Saw width, repeat cuts and FFI cut tests include collider work. |
| #607 | 99e4a0784d6ebdbe0b32e7cc058fc8ee9fa6ea6d | Inside join via 565bb83d9 after #615 and #618. Tip strength, growth, presets and diversity tests stay together. |
| #613 | 9f3eca1f84fb2ed96023d8372364a5046e6470dc | Outside join. Topped leader handoff, damage and cut-year tests need separate reconciliation with #607. |

Commit 2864296cc takes #612, then just the renderer and pipeline note from
505b22e0d..9d92e07d2bda6788e1541dc8b521d96a755dbe32, then #616.
All 28 changed renderer files match 9d92e07d2 exactly. That range keeps
691b56a23's horizon and program preparation fixes and the final lower
hemisphere correction. See the original forest-light-memory-and-motion
RESULT at 9d92e07d2 for the rejected controls. Commits 4cba3c0d9 and
58ccb1b1f take #614 and #617 in order. All patches applied cleanly.
No README, growth, selective construction, material, old spec or release
edits. The host assigned the overlap to each owner before application.

## What remains on the old branches

These are comparisons to the heads above. Keep each branch until its owner
disposes of the items here. No branch, spec or PR was retired in this task.

- #550 begins after 7e056653e. Its own commits include twig_light controls,
  transitions, forest_twig, physical-width changes across ribbon, wood,
  chart, collar, curves and HDR, fractional sample and twig_coverage/shoot
  probes. Those diagnostics depend on the rejected composite. Keep the
  branch for that investigation. The superseding leaf probes now cover
  the ground return and two hemispheres. Preserve the original spec
  fine-wood-and-leaves-take-their-true-light and its RESULT for provenance.
- #566 over #550. Master has reserveValleyMaterials, the streamed surface
  allocation test, bark scratch sharing, release_workspace and the abrupt
  turn test. The final canvas choice and caller depth are here. The
  fine-wood finish depends on #550. Distinct app work in c565671ed and
  fa297ce65 holds the opening still, reports IncompleteForest, lists missing
  trees, stops timing and ignores late replies. Keep the silence and
  late-reply test in landscape-tour.test.ts and emptyDraw assertion in
  tests/browser/landscape.mjs with that work. Reconcile the remaining
  competition test and loader against #515. Preserve the spec and RESULT
  the-forest-keeps-its-startup-memory-down until disposition.
- #574 over #566. The elapsed-time ramp and native tests survive. The
  shifted projection reference and backing-image condition depend on
  the omitted diagnostics. scripts/check-forest-motion.py and
  scripts/test_check_forest_motion.py, tests/browser/forest-motion.mjs
  and forest-motion.test.ts are unique analysis tools and checks.
  Keep those together with the-moving-forest-keeps-its-edges and its
  RESULT until a decision on that reference. README belongs to its owner.
- #612 over its merge base with the release. All six source and test files
  taken. Only canopy, foliage and forest_foliage then change for the new
  budget. Archive leaves-take-fill-through-their-crown and its RESULT.
- #614 has all 15 renderer files identical at 4cba3c0d9. #616 has both
  renderer files identical at 2864296cc. #617 over #614 has all 27
  renderer deltas including the binary fixture. Its renderer.rs also
  carries the earlier motion hooks. No unique executable tests left on
  these three heads. Carry forward release notes on transitions, shade
  and vegetation when publishing. Preserve the specs
  trunks-and-crowns-change-without-a-jump-as-you-walk,
  the-near-shadow-holds-still-as-you-walk and
  plants-near-the-eye-are-drawn-from-curves. #617 also owns a distinct
  parked proposal limbs-lie-on-their-curve. Keep that proposal separately.
- The old evidence folders of #550, #566, #574, #612 and #614 include
  FRICTION.md. Their dispositions belong with their original owners.

## Original records

- [fine-wood-and-leaves-take-their-true-light](https://github.com/DanielKillenberger/telperion/blob/2c2a7496e6ada9f8e0f2ec295f003c6f43fddd84/.flow/specs/fine-wood-and-leaves-take-their-true-light.md) · [result](https://github.com/DanielKillenberger/telperion/blob/2c2a7496e6ada9f8e0f2ec295f003c6f43fddd84/.flow/evidence/fine-wood-and-leaves-take-their-true-light/RESULT.md)
- [the-forest-keeps-its-startup-memory-down](https://github.com/DanielKillenberger/telperion/blob/fa297ce65b3e988f94972d2c8ee10767128406be/.flow/specs/the-forest-keeps-its-startup-memory-down.md) · [result](https://github.com/DanielKillenberger/telperion/blob/fa297ce65b3e988f94972d2c8ee10767128406be/.flow/evidence/the-forest-keeps-its-startup-memory-down/RESULT.md)
- [the-moving-forest-keeps-its-edges](https://github.com/DanielKillenberger/telperion/blob/6d7c01c9a09899e017c4cc65f55d3a4f0ff1eaeb/.flow/specs/the-moving-forest-keeps-its-edges.md) · [result](https://github.com/DanielKillenberger/telperion/blob/6d7c01c9a09899e017c4cc65f55d3a4f0ff1eaeb/.flow/evidence/the-moving-forest-keeps-its-edges/RESULT.md)
- [leaves-take-fill-through-their-crown](https://github.com/DanielKillenberger/telperion/blob/c906f478b3dc9c1c3b834822cf50289243e35f8e/.flow/specs/leaves-take-fill-through-their-crown.md) · [result](https://github.com/DanielKillenberger/telperion/blob/c906f478b3dc9c1c3b834822cf50289243e35f8e/.flow/evidence/leaves-take-fill-through-their-crown/RESULT.md)
- [trunks-and-crowns-change-without-a-jump-as-you-walk](https://github.com/DanielKillenberger/telperion/blob/871746af7474d95cc562db089dbab5ee1cb639c4/.flow/specs/trunks-and-crowns-change-without-a-jump-as-you-walk.md)
- [the-near-shadow-holds-still-as-you-walk](https://github.com/DanielKillenberger/telperion/blob/72b827675784428f2ebe6417f1593cd375978cac/.flow/specs/the-near-shadow-holds-still-as-you-walk.md)
- [plants-near-the-eye-are-drawn-from-curves](https://github.com/DanielKillenberger/telperion/blob/6e89a108ab075402f55ff8b5379d291142023f5f/.flow/specs/plants-near-the-eye-are-drawn-from-curves.md)
- [parked/limbs-lie-on-their-curve](https://github.com/DanielKillenberger/telperion/blob/6e89a108ab075402f55ff8b5379d291142023f5f/.flow/specs/parked/limbs-lie-on-their-curve.md)

## Browser observations

At 58ccb1b1f22c6ba1fc035e33781254ea7e4cddff I built the generator
and renderer with scripts/build-wasm.mjs and scripts/build-render.mjs.
The generator module was 1,972,368 bytes and the preset check passed.
The candidate renderer Wasm is 5,758,923 bytes against master's
5,669,851 (+1.57%). The new mirrored_triangles helper has native
callers only and warns as unused on Wasm. This build leaves the tested
#617 file unchanged.

The MergeFoundry page reported no WebGPU adapter. On initial load it
also logged an invalid React hook call. The resulting page displayed
the fallback still. Hardware headless Vulkan chromium on the same Vite
server rendered without that error. The measured tour uses the
benchmark loader. Its frame timings do not describe year-by-year growth.

At 1280×720, density 64, reduced motion, choose Valley View then Creekside
and hold four seconds each. The sheet shows master on the left,
candidate on the right. The distant ridgeline and sparse stand remain
visible through haze. At the creek, fine reeds, pale trunks and lit crowns
are visible with reflections on both builds. The candidate's bank has
more distinct fern fronds. Hero detail was still arriving (4 versus 2
near trees at the valley, 15 versus 6 at the creek). These are visual
checks, unsuitable for attributing pixel differences to lighting alone.
Both sets had zero console, page or HTTP errors.

![Valley above creek with master left and candidate right](comparison.jpg)

The 01:37 CET rehearsal is excluded from timing conclusions because
other GPU work may have overlapped until 01:38:23. It reported 773.1
versus 840.0 MiB peak renderer memory. #617's own Mac comparison
already reported 50–80 MB more for blade points. The intermediate
build isolates that stage here.

## Reserved GPU slot, 01:49–01:54 CET

At 01:49:04 on a GeForce RTX 3080, 0% busy and 5,367 MiB free with
a paused creek page resident. The 2 s samples never fell below 4,566
MiB free. No sign of memory pressure. With CPU builds active (load
average 30–34), the tours did very different amounts of streaming.
They cannot establish a speed or capacity change. Stopped the third
load before the reservation ended.

Using each build's generated renderer and glue in the same Vite page,
run tests/browser/landscape-bench.mjs with BROWSER_URL pointing
there and BENCH_DENSITY=64 on cores 0–3. The 26 s tour uses a
1280×652 canvas in a 1280×720 viewport.

| Build | Load s | Uploads | Skips | FPS | Peak renderer MiB | Errors |
|---|---:|---:|---:|---:|---:|---:|
| b223e200f | 115.56 | 19 | 37 | 58.3 | 571.7 | 0 |
| 4cba3c0d9 | 100.18 | 32 | 123 | 54.9 | 581.0 | 0 |

## Native guards

The generation_limit_guard passed all three checks (one inventory
helper ignored by design). The renderer's compile_size and
every_shader_parses_and_validates filters passed all three checks
(one cold measurement ignored by design). Both ran under profile ci.

## Isolating the extra vegetation memory

With terrain and undergrowth alone, #617 adds **37.82 MiB** at the end
of the same camera sequence. This is the renderer's live byte counter.
It excludes external canvas attachments and browser process memory.
The cost appears mainly at the creek. No page or console errors.

| Build | Terrain | Floor uploaded | Valley | Creek | End (MiB) |
|---|---:|---:|---:|---:|---:|
| b223e200f | 30.32 | 32.26 | 87.98 | 87.98 | 87.98 |
| 4cba3c0d9 | 30.32 | 32.26 | 87.98 | 87.98 | 87.98 |
| 58ccb1b1f | 30.32 | 32.42 | 88.13 | 124.64 | 125.80 |

Reproduce with the release Wasm and glue of each head, a new headless
Vulkan page and a 1280×652 canvas. Use WebForestRenderer.create,
loadLandscapeTerrain(64), setCinemaGrade(true), then draw pose 0.
Call loadLandscapeUndergrowth(64) with no trees queued, draw 0 and
16, then every integer from 0 through 26. Each pose calls setCamera
with the six values from landscapeCameraAt(seconds), then draw ten
times, awaiting requestAnimationFrame after each call. Read gpuBytes()
in MiB after terrain, upload, the first two poses and the sequence.
This isolates allocations from changes in asynchronous tree arrivals.

The release Wasm modules returned identical landscapeSpecsJson(64)
and identical landscapeCameraAt vectors for seconds 0–26. The terrain
source is unchanged. Floor placements differ. There are 47,250 tufts,
11,000 reeds and 1,150 stones in each, with 3,927 fronds before #617
and 3,811 after. Thus the 37.82 MiB includes placement as well as
drawing. The per-build comparison alone does not isolate tessellation.

Native profile ci passed 43 renderer cases and 14 canopy_terms cases
under the all integration target. The library filters were leaf_light,
motion_resolve, moving_canvas, later::tests, render_attachment_only_caller_depth,
a_far_tree_casts, a_nearer_trunk, a_crown_is_judged, slot_tests,
curve_arena::tests::floor, undergrowth::, landscape::stones,
every_blade_leaves, hardly_a_frond and a_tree_that_leaves.
The slot tests use add_tree_streaming directly.

## Fixed inputs, 02:31–02:36 CET on 31 Dec 2026

The candidate held 60 fps on the same walk as master. Curved plants added
**37.82 MiB** on an identical floor without trees. In the full matched
scene the last step from 4cba3c0d9 to 58ccb1b1f cost **38.37 MiB** and
about 0.3 ms more CPU time at the median. This supersedes the provisional
attribution above. It establishes no startup improvement.

I ran headless Chromium with Vulkan on the RTX 3080. Preflight showed
0% GPU use, 7,255 MiB free, no other headless Chromium or Rust compiler,
and one-minute Linux load 1.99. Load at run boundaries ranged from
1.52 to 3.14. CPU affinity was 0–3. Each run used a fresh browser,
1280×652 canvas, golden mood, 64-tree terrain and cinema grade.
Every run drew all 1,560 poses with zero skips, no page or console
errors and 16.8 ms p99 frame interval. The display caps this comparison
at 60 fps. CPU here measures setCamera, setWindTime, draw and JSON
decoding with performance.now(). The byte counter excludes external
canvas attachments.

| Packed floor | Renderer | Peak MiB | CPU p50 ms | CPU p95 ms |
|---|---|---:|---:|---:|
| Candidate | b223e200f | 540.60 | 1.9 | 2.8 |
| Candidate | 58ccb1b1f | 579.54 | 2.3 | 3.3 |
| Candidate | 58ccb1b1f | 579.54 | 2.3 | 3.4 |
| Candidate | b223e200f | 539.80 | 2.0 | 2.8 |
| Master | b223e200f | 542.36 | 1.9 | 2.8 |
| Candidate | 4cba3c0d9 | 541.17 | 2.0 | 2.8 |
| Master | b223e200f | 539.67 | 1.9 | 2.8 |

The first four runs alternate in reverse order for the second pair.
Median peak over the two matched runs was 540.20 versus 579.54 MiB.
Median of their CPU p50s was 1.95 versus 2.30 ms. For each version's
**own shipping placements** compare the two Master-floor rows (median
541.02 MiB) with the same two candidate runs above. The last master
run reported one extra summed near-tree frame (10,913 versus 10,912).
All fixed-floor rows reported exactly 10,912 and a maximum of eleven
simultaneously drawn near trees.

### Reproduction

1. Use the nativeTree function of landscape-tour.ts on the 64 specs
   in order. Save each WebTreeWorker.growPacked result and refineHero
   packets for the twelve closest to the path, in order 1, 6, 2, 0, 4,
   7, 3, 34, 5, 13, 12, 43. These are the nearest by minimum Euclidean
   distance from tree base to camera at 30 Hz. Use the same saved bytes
   across release renderer builds. Reserve the four stand materials,
   setTierPolicy(16, 220, 150, 0.3, 0.08), enableSmoothTransitions,
   setLandscapeFloorBytes and addPackedTree in spec order.
2. Before timing each near tree, aim from (x,y+4,z+8) to (x,y+4,z)
   and submitHeroMeshBytes. Draw until needsHeroRefresh confirms its
   slot and no upload is pending. All twelve confirmed on every run.
   Warm for 180 frames at pose indices (13k mod 1560). Then once per
   animation frame use landscapeCameraAt(i/60), wind time i/60 and draw
   for i from 0 through 1559. No uploads during measurement. The camera
   Float64 bytes had the same SHA-256 prefix 79f1873f81a17dc1 and the
   combined input files 0ac5c59e51f6616a on all fixed-floor runs.
3. For the no-tree isolation above replace loadLandscapeUndergrowth
   with setLandscapeFloorBytes using the very same candidate byte
   array on both builds. Both received SHA-256
   4f762bfeb5c5770368ce31cb17f805a5901f4de02945d988de120e3c2a602b1d.
   Terrain alone was 86.03 MiB on both after warmup. From valley to
   creek to end, 4cba3c0d9 held 87.98 MiB and 58ccb1b1f measured
   88.13, 124.64 and 125.80 MiB. Neither logged errors.

### Growth on the live page

The standard 256-tree npm run test:landscape on the candidate Vite
page timed out at tests/browser/landscape.mjs:123 after 180 s waiting
for readiness. CPU affinity remained 0–3. The harness printed no
progress counters, so this run does not distinguish a stall from slow
growth. The subsequent motion, stopping and cherry checks were not
reached. This remains a failed check.

Separately, a fresh headless Vulkan mobile page (390×844, touch,
landscape.html?density=8, ordinary growth) sampled every two seconds
showed four sprouted trees, then eight, then the mature count rising
from zero to eight in 391 updates. Four near meshes had uploaded by
maturity. As the tour advanced from 13.83 to 17.83 seconds the upload
count rose to eight and visible near trees from four to six. No page
or console errors. This only verifies the smaller case.
