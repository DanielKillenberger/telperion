# The public valley and the closed wood, 29 Dec 2026

## Ground and reeds

The first proposal let an isolated trunk's contact shadow trigger the
woodland litter shader. The flood debris band also ran up every bank,
including exposed meadows. The revised terrain uses the existing planting
data and spatial index. It discounts the strongest crown and integrates
the remaining projected area weighted by canopy interception and distance
within 12.5 m. The terrain is built once, so this estimates long-term
cover from planting ages. It does not change each year of the animation.
Individual plants still use local shade, including contact at the trunk.

Wet gravel narrows from 1.28 m to 0.42 m on gentle open banks. The terrain
shader uses the same continuous shade input on any supplied terrain. Open
reed beds occupy a wider area, with the same scatter budget spread across
it. Shaded beds retain their gaps. The first trial produced only 119 low
clumps out of 11,000. Giving the fringe its own response to local vigour
passed the original gap, lean and height checks without changing those tests.

## Browser pictures

Release browser builds of the published valley (2d5d6665b) and this change
on d8840a547. Headless Vulkan WebGPU, RTX 3080. Eight logical workers exposed
to the browser, no gifts. The capture hook paused the tour and sought the
same camera times. The default canvas limit remained in effect. On the
2560 × 1440 screen the canvas was 1967 × 1054. The 390 × 844 touch viewport
at triple pixel density drew at 488 × 980. Phone means this viewport on the
same computer. No physical phone was tested.

- At 0, 8 and 16 seconds, the desktop stand of 256 trees reached years
  20, 25, 30 on the release and 20, 24, 30 on the revision. Growth and
  wind continued during capture. The repeated rings and broad brown band
  have gone. The low view retains tall beds on both shores.
- At 12.5 and 16 seconds all eight phone trees were mature. Grass comes
  down to the reeds with a narrow dark wet edge still visible at the water.
- Three 2560 × 1440 draws of the dense stand compared against the prior
  memory build, with the same planting, study loader, camera poses and fixed
  wind. Mean absolute RGB error was 0.0168, 0.0174 and 0.0203 out of 255.
  The banks, canopy and foreground looked unchanged in all three pairs.
  Leaf instance counts matched at each pose. Submitted triangles increased
  by about 53,000 per view including the more distant open reeds.

The following are single visits, with load sampled over the measured portion.
Frame intervals start two seconds after navigation. Card peaks include the
headless browser from startup through 4,400 tree years on desktop or three
seconds after the last year on phone. Samples every 235 ms can miss a peak.

| Visit | Load | Frame median / p95 ms | Over 20 ms | Peak MB |
|---|---:|---:|---:|---:|
| Released desktop | 28–33 | 16.7 / 33.3 | 5.71% | 1311 |
| Revised desktop | 25–26 | 16.7 / 16.8 | 2.96% | 1365 |
| Released touch | 26–27 | 16.7 / 16.8 | 0.55% | 437 |
| Revised touch | 44–51 | 16.7 / 116.6 | 19.21% | 478 |

These visits cannot establish a speed difference. Page pacing and load time
need repeating on a quiet host. The previous proposal's 17.71% desktop
share above 20 ms came from a different growth run and machine load.

## Checks

Generation limit guard, shader size, shader parsing and validation, the grove
transition test, reed gaps and stem variation, and deterministic floor coverage
passed. Rust formatting and whitespace checks passed. The original drawing
gate and CI predate these changes.

## Year 20 GPU times

One uninterrupted turn from 12:06 to 12:09 CET. Four fresh browser processes
on the same desktop view. Grow the same 256 trees to year 20 (4,849 applied
years, 63 mature trees), stop the camera at 0, 8 and 16 seconds, then hold
the frame loop and draw directly. At each pose take 100 readings after
20 warmups. Resolve WebGPU timestamp queries before the next draw. Report
first pass start to last pass end, then the sum excluding gaps. These are
frozen views with cached shadows. They exclude page scheduling, growth,
uploads between frames and the cost of updating shadows during motion.

| Build | Load | GPU median / p95 ms | Sum median / p95 ms | Peak MB |
|---|---:|---:|---:|---:|
| A released | 20.47–25.30 | 3.836 / 4.282 | 3.577 / 3.926 | 1399 |
| B revised | 18.67–20.47 | 4.547 / 5.198 | 4.283 / 4.846 | 1397 |
| A released | 17.11–19.52 | 3.701 / 4.322 | 3.444 / 3.961 | 1367 |
| B revised | 13.24–17.11 | 4.332 / 4.917 | 4.075 / 4.574 | 1386 |

The two controls differed by 0.135 / 0.040 ms, within 0.15 / 0.30 ms.
The desktop stayed on. One additional runtime held 1,207 MB through the
first control and exited during the next start. Even the last pair alone
shows the increase. An earlier control with a second graphics job and
load 44–58 was discarded in full before this block.

All 1,200 draws were below 20 ms. Mean run medians rose by 0.671 ms and
p95 by 0.755 ms. Across the three poses the main vegetation pass, including
terrain, added 0.57–0.58 ms and the mirror about 0.08–0.10 ms. The three
selected leaf counts matched at 75,902, 58,284 and 85,220. Close uploads
can finish at slightly different times, so triangle counts vary a little.
The no-slowdown criterion remains open.

## Cost isolation and final adjustment

The host accepted the eight pairs above, including their new grass and
reed coverage, and requested one value change after the pictures. Wet sand
now loses at most 22.5% of its linear colour to dampness instead of 45%.

In diagnostic draws at the same year and poses, omitting instanced plants
removed most of the extra cost. At the middle view, without plants the
main pass took 1.06 / 1.13 ms on the release / revision and reflection
0.454 / 0.460 ms. These separate diagnostic runs had variable clocks,
especially the release, so they locate the cost but do not decide speed.
Ordinary plants supplied zero edge vectors to a shader that could widen
a fine blade. A probe compiling out just that calculation on the revision
brought the main pass back to 1.69 / 1.72 / 1.98 ms across the three poses.
The mirror came back to 0.33 / 0.56 / 0.54 ms.

Only multisampled woodland grass now uploads edge vectors and requests
the ribbon entry point. All other plants, including the reflected reeds,
call the same placement function with a constant zero edge. The previous
branch was already false for them. This costs one extra lazy pipeline in
scenes with ribbons. The simple layouts lose three zero floats per vertex.

The second locked comparison ran 12:19–12:22 CET using the two final entry
points and the wet-sand adjustment. The same 1,200 readings yielded:

| Build | Load | GPU median / p95 ms | Over 20 ms |
|---|---:|---:|---:|
| A released | 19.59–22.83 | 3.858 / 4.716 | 0% |
| B final | 22.83–31.19 | 3.852 / 4.458 | 0% |
| A released | 28.82–31.22 | 3.852 / 4.503 | 0% |
| B final | 27.63–30.67 | 4.207 / 4.949 | 0% |

The control spread passed, but load exceeded 28. Observed mean run medians
3.855 / 4.030 ms and p95 4.610 / 4.704 ms. To repeat at night.
This block decides no speed claim. The host accepted even the prior cost
within the frame budget. The original measured increase and this repeat
both belong in the review. The two layer and patch checks also passed.
