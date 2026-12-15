# Twig brush-flex and whip · 15 Dec 2026

A brush now bends the wood too fine to be a limb, and the leaves on it; released, the twig springs back past rest and settles; a twig lags a limb that moves. [Eight inspected frames](twig-frames.jpg): Bare above, Whole below; rest, peak, rebound, settled.

Machine: RTX 3080, native Vulkan, `VK_LOADER_LAYERS_DISABLE=~implicit~`, under `flock /tmp/telperion-gpu.lock`. Tree: Oregon white oak, default seed, age 20 unless said.

## Frames

Sixteen 1280×800 PNGs, four sheets and `frames.txt` in `/tmp/telperion-gallery/gpu-twig-brush-flex/`. I inspected all sixteen: the eight `twig-*` frames as the close-up sheet above, the eight `stroke-*` frames as their two sheets.

| Sequence | Brush | Peak (step 60) | Rebound | Settled |
|---|---|---|---|---|
| `twig-{bare,whole}` | one 0.6 m sphere on the tip of the oak's longest twig (lever 0.89 m), push 8 down | tip 17.0 cm down, all of it twig flex; 0 limbs bent | step 71: 7.7 cm above rest | step 170: 0 pixels off the rest frame |
| `stroke-{bare,whole}` | Studio's row: 9 spheres of 1.29 m down the eye's ray, push 8 down | tip 26.3 cm down, 15.8 cm of it twig flex; 57 limbs bent | step 71: twig 6.1 cm above its limb, most lag 0.087 rad | step 1060: 0 pixels off the rest frame |

What I looked for and saw: the brushed twig bends from the trunk outward as a curve with no hinge at its foot; its forks and the leaves at its tip travel with it and stay attached; the rebound frame stands above rest; the settled frame is the rest frame. One limit shows in `twig-bare-2-peak`: the forks follow their twig a little flatter than it bends (see Length).

## Numbers

| Claim | Measured | Where |
|---|---|---|
| Dormant is exact | `deform` equals the limb pose bit for bit; all whips zero; after wind and after a brush too | `twig_flex_tests` |
| Brushed tip, no limb bent | 19.3 cm under a 0.35 m sphere, push 8 | `twig_flex_tests` |
| Far side | under 1 mm beyond 2 m | `twig_flex_tests` |
| Lever length | within 0.5 % drawn in 16 pieces, every touched point | `twig_flex_tests` |
| Real segments on touched runs | 1.7 % mean, 5.8 % worst (16 points touched) | printed once, not asserted beyond a 5 % mean |
| Rebound | overshoots rest; last third of the swing under 10 % of the first; at exact rest within 180 steps | `twig_flex_tests` |
| Struck bough | twigs lag over 1 cm, overshoot past 20 % of the peak, settle | `twig_flex_tests` |
| Roots and own surface | every drawn vertex of the age-40 oak's trunk and roots, and of a straight fluted stem, equals the limb's pose bit for bit under a brush in a gale; without the root rule a root drifts 0.7 mm, without the surface rule a crest 0.19 mm | `twig_flex_tests`, `wind::tests` |
| Strokes | there and back is two slots; with eight held, a new stroke listed first takes none of them and gets the freed one a step later | `twig_flex_tests` |
| Leaf on its twig | within 0.5 mm of where its twig's limb draws the seat, over 100 leaves near the brush | `twig_flex_tests` |
| Device against solver | 3.1 µm held, 4.0 µm ringing, 37 µm in wind 0.9, over 14,073 curve points and leaf seats; asserted under 0.2 mm | `render::wind::tests` |
| Sun's map | a twig-only brush changes the picture and the sun's map against the same brush pressing nothing; both return exactly | `render::wind::tests` |
| C API | age-40 oak: 17.9 cm held flex over 23 sampled vertices, slot freed after 112 frames, exact rest | `ffi_smoke.cpp` section 6b |
| Wind | lag at most 0.048 rad at strength 0.85; twig flex at most 1.0 cm on limbs swaying 1.9 m | probe, not kept |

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

## Found on the way

- **The sun's first map differs from every later one.** With plain wind for one frame and no contact, the rest picture afterwards differs from the one before by 681 of 76,800 pixels and 59,763 of 4,194,304 sun-map texels, on this branch and on the base alike (`sun::wind_only_change` lets a redraw reuse the camera's wood). It is the cold-to-settled difference `studio-limb-contact-poke` left unverified. Not changed here.
- **A forest test fails on the base** (Gate, below). Reported to the host; its file and the forest's draw path are outside this spec.
- **Not proven here:** Unreal draws no twig flex yet; a forest hero gets the whip and no brush flex.

## Gate

`telperion-heavy 8 --threads 4 -- python3 scripts/gate.py --full` at `6c85a7f35`, before the review fixes: 1,230 passed, 1 failed, 62 skipped in 568 s; package, node and the core without geometry passed. The one failure is not this branch's: `telperion-render::forest batched_forest_enforces_max_heroes_reports_memory_and_keeps_draws_low` asks for at most 14 draw calls and gets 15, and fails the same way on the untouched base `aa615be53` in its own worktree and target directory. GitHub's Tests run on that commit is green, so CI does not run it.

## Reproduce

```
telperion-heavy 8 --threads 4 -- cargo test --profile ci -p telperion-core --lib wind
flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ \
  cargo test --profile ci -p telperion-render --lib -- wind::tests
flock /tmp/telperion-gpu.lock env VK_LOADER_LAYERS_DISABLE=~implicit~ TWIG_FRAMES=<dir> \
  cargo test --profile ci -p telperion-render --lib -- wind::frames --ignored --nocapture
```

This branch changes no grown tree, so it carries no `space_hash` lines.
