# Twig brush-flex and whip · 15 Dec 2026

A brush now bends the wood too fine to be a limb, and the leaves on it; released, the twig springs back past rest and settles; a twig lags a limb that moves. [Eight inspected frames](twig-frames.jpg): Bare above, Whole below; rest, peak, rebound, settled.

Machine: RTX 3080, native Vulkan, `VK_LOADER_LAYERS_DISABLE=~implicit~`, under `flock /tmp/telperion-gpu.lock`. Tree: Oregon white oak, default seed, age 20 unless said.

## Frames

Sixteen 1280×800 PNGs, four sheets and `frames.txt` in `/tmp/telperion-gallery/gpu-twig-brush-flex/`, drawn again after the review's fixes. The last render, after the weight's arithmetic changed by a rounding, differs from the sheets I looked at by at most 11 pixels in three rebound frames and by none over 2 % in the close-up sheet. I inspected all sixteen: the eight `twig-*` frames as the close-up sheet above, the eight `stroke-*` frames as their two sheets.

| Sequence | Brush | Peak (step 60) | Rebound | Settled |
|---|---|---|---|---|
| `twig-{bare,whole}` | one 0.6 m sphere on the tip of the oak's longest twig (lever 0.89 m), push 8 down | tip 16.9 cm down, all of it twig flex; 0 limbs bent | step 71: 7.7 cm above rest | step 170: 0 pixels off the rest frame |
| `stroke-{bare,whole}` | Studio's row: 9 spheres of 1.29 m down the eye's ray, push 8 down | tip 26.3 cm down, 15.8 cm of it twig flex; 57 limbs bent | step 71: twig 6.1 cm above its limb, most lag 0.087 rad | step 1060: 0 pixels off the rest frame |

What I looked for and saw: the brushed twig bends from the trunk outward as a curve with no hinge at its foot; its forks and the leaves at its tip travel with it and stay attached; the rebound frame stands above rest; the settled frame is the rest frame. One limit shows in `twig-bare-2-peak`: the forks follow their twig a little flatter than it bends (see Length).

## Numbers

| Claim | Measured | Where |
|---|---|---|
| Dormant is exact | `deform` equals the limb pose bit for bit; all whips zero; after a brush, and one step at no strength after wind, with no reset | `twig_flex_tests`, `ffi_smoke.cpp` |
| Brushed tip, no limb bent | 19.3 cm under a 0.35 m sphere, push 8 | `twig_flex_tests` |
| Far side | under 1 mm beyond 2 m | `twig_flex_tests` |
| Lever length | within 0.5 % drawn in 16 pieces, every touched point | `twig_flex_tests` |
| Real segments on touched runs | 1.7 % mean, 5.8 % worst (16 points touched) | printed once, not asserted beyond a 5 % mean |
| Rebound | overshoots rest; last third of the swing under 10 % of the first; at exact rest within 180 steps | `twig_flex_tests` |
| Struck bough | twigs lag over 1 cm, overshoot past 20 % of the peak, settle | `twig_flex_tests` |
| Roots and own surface | every drawn vertex of the age-40 oak's trunk and roots, and of a straight fluted stem, equals the limb's pose bit for bit under a brush in a gale; without the root rule a root drifts 0.7 mm, without the surface rule a crest 0.19 mm | `twig_flex_tests`, `wind::tests` |
| Strokes | there and back is two slots, a 6 cm way under a 0.3 m brush too; with eight held, a new stroke listed first takes none of the seven still pressing and has the freed slot in the same step | `twig_flex_tests` |
| Edge of single precision | a first step of 1e-40 s, then wind; brushes of 1e19 m centred on the tree and 7e18 m off it, and one of 2e19 m 1.5e19 m off, each take a slot and press within the band asserted about the kernel's weight; two 3e38 m spheres 2e38 m either side take none; every whip, slot and drawn point finite throughout | `twig_flex_tests` |
| Leaf on its twig | within 0.5 mm of where its twig's limb draws the seat, over 100 leaves near the brush | `twig_flex_tests` |
| Device against solver | 3.1 µm held, 4.0 µm ringing, 37 µm in wind 0.9, over 14,073 curve points and leaf seats; asserted under 0.2 mm | `render::wind::tests` |
| Sun's map | a twig-only brush changes the picture and the sun's map against the same brush pressing nothing; both return exactly | `render::wind::tests` |
| C API | age-40 oak: 17.9 cm held flex over 23 sampled vertices, slot freed after 112 frames, exact rest; wind whips all 384 limbs' twigs and one `telperion_wind_step` at no strength stills them | `ffi_smoke.cpp` section 6b |
| Wind | lag at most 0.048 rad at strength 0.85; twig flex at most 1.0 cm on limbs swaying 1.9 m | probe, not kept |

## Live

Studio in a browser, `/tree/oregon-white-oak` at age 40, at `09661c008`: `npm run dev`, then `raw/live-brush.mjs` dragging the brush from (625, 205) to (625, 290) in a 1280×900 page, Whole and Bare, twice over, with 50 s to settle. MergeFoundry's session browser has `navigator.gpu` but `requestAdapter()` returned null there, so the run used headless Chromium on Vulkan as `tests/browser/landscape.mjs` does; its adapter reported `nvidia` and the console stayed clean. Pixels that differ at all, of 1,152,000:

| Compared | Whole | Bare |
|---|---:|---:|
| Two stills 6 s apart before the brush | 0 in the canvas | 0 in the canvas |
| Rest against held | 122,925 (10.7 %) | 94,803 (8.2 %) |
| Settled against settled after the same brush again | 0 | 0 |
| Rest against settled | 25,310 (2.2 %) | 28,590 (2.5 %) |

The second brush returns the picture to exactly where the first left it. An earlier run at `a8c25014d` that waited 20 s still had 9,151 and 7,241 pixels moving: the age-40 limbs take longer than that to come to rest. The last row compares the page's first picture with a later one: the difference lies on the ground shadow and the shaded lower boughs, as the sun's first map does on the base (Found on the way), and on the brush's own buttons. I looked at the rest and held stills of both views side by side and at the settled still and that difference: the bough and its twigs bend under the brush's halo, the leaves stay on them, and they return.

## Cost

`cargo test --profile ci -p telperion-render --lib -- wind::cost --ignored --nocapture`, on this branch and on the base `aa615be53` in its own worktree and target directory, alternating, two rounds. Age-40 oak, 1920×1080, the solver stepped every frame so the sun's map is drawn again; median of 240 frames; frame is the sum of the four timed passes.

| State | Base ms | Branch ms | Difference |
|---|---:|---:|---:|
| Whole, wind 0.85 | 4.042, 4.045 | 4.033, 4.003 | −0.03 |
| Whole, wind and brush | 4.040, 4.056 | 4.029, 4.032 | −0.02 |
| Bare, wind 0.85 | 3.420, 3.405 | 3.410, 3.422 | +0.00 |
| Bare, wind and brush | 3.390, 3.382 | 3.398, 3.385 | +0.01 |
| Whole, calm | 2.557, 2.559 | 2.549, 2.538 | −0.01 |

No difference outside the ±0.03 ms the two rounds spread by; the target was at most +0.10 ms. The machine was shared (load average 8 to 10), so the absolute numbers are this session's.

CPU: the C++ harness's solver step with its 5-row pack on the age-40 oak, three runs each: base 0.090, 0.104, 0.096 ms; branch 0.104, 0.101, 0.109 ms. About +0.01 ms, inside the runs' spread.

Lazy leaf map on Laurelin (176k placements): 43 ms against 17 ms, measured before the cantilever change, which did not touch it; its 80 ms budget test is unchanged and passes.

## Length

A twig's lever keeps its length. A real sub-twig whose neighbouring points stand on different lever lines does not, because the shader knows a point and its limb's chord and nothing of the sub-twig between them: 1.7 % mean, 5.8 % worst on the touched runs. It shows as forks bending a little less than their parent twig. Removing it needs the sub-twig's own pivot per vertex.

Two things were tried and replaced after looking at frames: a rigid turn about the foot (a hinge with a kink; mean stretch 3.0 %), and the limb contact's kernel `(1 - d/r)²` (steepest at the brush's middle; forks under it sheared off their twig).

## On the oak of 15 Dec 2026

Merged with the oak's new crown (#241) and its organic twigs (#240), the age-20 oak is 4.8 by 6.6 by 3.1 m and four tests failed. None was the flex's arithmetic, which is unchanged; each was the test's aim.

- **Brush rows missed the tree.** Two tests laid eight and ten strokes 4.9 and 5.9 m along z at a fixed height; the box is now 3.1 m deep, so 5 and 7 took slots. The strokes now stand up the middle of the tree's own box (`stacked`), and the rows at its mid-height.
- **The push was not unit.** The furthest tip now rides a limb whose chord it stands past the end of, so chord cross lever is 0.76 long, and "along the push" compared the tip's travel with a short vector. `tip_and_brush` makes it unit, as its doc said.
- **Few leaves by the furthest tip.** Of 146 leaves within a metre of it, 8 ride its spray and the rest sit 0.64 m and more off; under the second brush's 0.8 m, 10 moved past a centimetre. That brush is now 1.2 m, wider than the leaves looked at: 108 of 146 flex, each within 0.5 mm of its twig.
- **Segment stretch follows the tree, not the code.** On #241's oak alone the furthest tip hung 1.14 m off its limb on a chain of four straight two-point runs, each a quarter metre standing across the lever lines: 9.3 % mean over those four segments, past the 5 % the test holds. On today's oak the same tip is a 0.81 m twig of 16 points with 13 side shoots: 57 points touched, the tip moved 16.7 cm, 4.0 % mean (0.7 % on the twig itself, up to 20 % on a 4 cm side shoot lying along the push at the brush's edge). The 5 % bound is unchanged.

**For the host, not changed here.** The tip's limb is a two-point run 1.4 cm long, a limb of depth 3, where the rig ranks the runs of one depth by their subtree's reach times the root of their radius; its chord is floored to 8 cm and points away from the 0.81 m twig it bears. 281 of the oak's 384 limbs have a chord under 10 cm. Such a limb's twigs are whole sub-branches, which is where the stretch above comes from. The rig's choice of limbs (`wind/rig.rs`, on `master` before this spec) is outside this spec.

### The leaf map on Laurelin

#240 took Laurelin's curve from 191,044 to 413,935 points and its florets from 25,549 to 43,227, so the map holds 412,303 samples and answers 193,538 seats. Its 80 ms budget test measured 49 to 67 ms on the desk (48 to 59 ms before #240) and 124 and 91 ms on CI's runner, which runs it beside three other tests: failed twice.

`wind/grid.rs` now builds with one array of cells in place of three, takes a cell by a cast in place of `floor`, and does not scan again the shells it has scanned. The answers are the same sample for sample (`the_lazy_map_names_the_limb_of_the_sample_nearest_each_seat` holds every oak leaf and 1,331 far seats against a search of all samples). The budget test: 32 to 39 ms over seven runs, median 33 (grid build 11 to 6 ms warm). The budget is unchanged.

Tried and left out: keeping only a run's samples 4 cm apart. Laurelin's points already stand further apart (412,303 to 411,363 samples, no time gained), and on the oak and the pine it moved leaves to another limb (8 of 24,599 on the age-40 oak, 174 of 33,137 on the pine). A coarser grid is slower (2, 1, 0.5 and 0.25 cells a sample), and a finer one is past the 128 cap.

## Found on the way

- **The sun's first map differs from every later one.** With plain wind for one frame and no contact, the rest picture afterwards differs from the one before by 681 of 76,800 pixels and 59,763 of 4,194,304 sun-map texels, on this branch and on the base alike (`sun::wind_only_change` lets a redraw reuse the camera's wood). It is the cold-to-settled difference `studio-limb-contact-poke` left unverified. Not changed here.
- **A forest test fails on the base** (Gate, below). Reported to the host; its file and the forest's draw path are outside this spec.
- **Not proven here:** Unreal draws no twig flex yet; a forest hero gets the whip and no brush flex.

## Gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` at `09661c008`, the head both reviewers passed: 1,234 passed, 1 failed, 62 skipped in 283 s of test run; package, node (557 tests) and the core without geometry (169 tests) passed. The one failure is not this branch's: `telperion-render::forest batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low` asks for at most 14 draw calls and gets 15, and fails the same way on the untouched base `aa615be53` in its own worktree and target directory. GitHub's Tests run on that commit is green, so CI does not run it. The same run at `6c85a7f35`, before review, gave 1,230 passed and that one failure.

## Review

Seven rounds on `gpt-6.3-astra` (Main Codex), every `Flow-Review` line in the commits. Rounds 1 to 4 were the review, three lenses then one, ending SHIP at `f9684be1c`. Round 5 was a security pass I added on that head because the branch adds three `unsafe extern "C"` functions: it found no pointer, buffer or index defect and two numeric ones (a denormal first step, a stroke whose span overflows single precision). Rounds 6 and 7 put the fixes to both reviewers; both ended SHIP at `09661c008`. Declined and accepted: K-S3, I-S4, and the wider part of X-S2 (Decision Context, "A brush at the edge of single precision").

## Reproduce

```
telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-core --lib wind
flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ \
  cargo test --profile ci -p telperion-render --lib -- wind::tests
flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ TWIG_FRAMES=<dir> \
  cargo test --profile ci -p telperion-render --lib -- wind::frames --ignored --nocapture
```

This branch changes no grown tree, so it carries no `space_hash` lines.
