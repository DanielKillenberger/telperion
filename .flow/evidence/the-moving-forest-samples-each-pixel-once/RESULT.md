**Consecutive repeats, 30 December 2026.** After 20 minutes of load
above 12, take the exclusive card lock for three new browser processes.
Load stayed high. These are card timestamps. The desktop remained
active. Graphics clock and temperature went from 1230 MHz and 50.16 °C
to 1965 MHz and 56.78 °C. The desktop compositor showed work at exit.
Only the test browser newly appeared in the graphics process list.
Two samples without executable names matched exiting test processes.

| Run | Load | GPU median / p95 ms | Over 20 ms | Driver / renderer MB | Reversals |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 16.1–17.2 | 17.014 / 18.872 | 3 of 391 | 1619 / 1269 | 81 |
| 2 | 16.8–18.7 | 16.911 / 18.737 | 1 of 391 | 1605 / 1259 | 81 |
| 3 | 18.7–21.7 | 16.931 / 18.804 | 2 of 391 | 1619 / 1269 | 81 |

The middle median was 16.931 ms with a 0.102 ms range. The tail meets
the 5% requirement. The median misses 16.7 by 0.231 ms and the new
headroom goal by 1.431 ms. Peak memory exceeds 1500 MB by 119 MB.
Reversals compare with 6250 at four samples and 12 px and 7325 at
four samples with the current grouping. The host accepted the two
motion comparisons and asked for five separately measurable changes.
Begin with one sample with history, omit leaf depth, derive the ribbon
from its shoot section, split groups at 12 pixels, then hold alternate
near shadows during a slow walk and reduce the mirror. Keep native
resolution, phone settings and one shared renderer. Check a flatter
specimen and another sun angle before judging the ribbon.

Nine output buffers of 29.16 to 49.27 MB retain their high-water
capacities. Eight groups keep tessellation for a narrow view margin
and there is one moving set. A distant tree keeps its source and its
view-dependent geometry, without a separate complete close mesh.
Vertices occupy 44 bytes. Three floats for position, three for normal
including relief and strip bits, two chart coordinates, signed or
encoded radius, a tree word and a limb/sky/age/hinge word. A curve
point occupies 32 bytes including five floats for centre, radius and
arc length, four 23-bit octahedral components for two axes and 5 bits
of sky. The point buffers also hold twig and directory records.

## Shared renderer

Use the same stand and the same offscreen moving replay for each step.
The harness supplies the cached stand, wind time, camera, readback and
timestamps. It replaces no shader or rendering command. Each run has
391 measured frames at 2560 × 1440 with the 75° turn and wind at 0.44.
All single runs during development are provisional. Driver peaks include
the browser. Card times exclude any wait for the card.

| Change | Load | Median / p95 ms | Over 20 ms | Peak MB | Reversals |
| --- | ---: | ---: | ---: | ---: | ---: |
| History, original grouping | 10.9–12.2 | 16.416 / 17.491 | 0 | 1584 | 131 |
| Without leaf depth, original grouping | 17.1–18.1 | 16.874 / 17.651 | 0 | 1540 | 95 |

With the original grouping the leaf depth pass cost 1.246 ms. Without
it, mean vegetation time rose from 5.833 to 7.238 ms. The near shadow
also took 0.293 ms longer. These separate loaded runs show no time
saving at this grouping. Native one- and four-sample comparisons pass
the existing check for shading with and without a preceding leaf draw.
The browser views at the bend and on turning show the same silhouette
and the same bright opening across the water, with small differences in
the foliage. The mean absolute difference was 0.62 display codes at
the bend over four channels, including alpha, and 0.33 on the turn.

With the shoot cross-section and original grouping, load 16.3–21.4,
median 16.054 ms, p95 17.079, no frames above 20 ms, peak 1577 MB,
93 reversals. Vegetation averaged 6.389 ms. The opening and bend held.
At (800,0), 500 × 520 over the backlit spruces, the mean absolute
change was 0.12 codes over four channels. The pale flat shapes remain
in the broadleaf crown to their left at this grouping.

## Section and projected width checks

Compare an 18-year spruce at spray flattening 0 and 1 at 24 m, three
bearings from −0.35 to +0.35 rad, sun 180°/13° then 65°/43°, with
and without the section treatment. Native 800 × 800 one-sample stills.
The flat spray retained the three original planes and was identical
in all six pairs. The round one turned, with mean RGB absolute change
0.244–0.261 backlit and 0.459–0.516 in side light on a 0–255 scale.
The largest mean shift was +0.101. All twelve pairs inspected.

**First reproduction, 30 December.** The unchanged skyline and near count requirements
conflict with the first direct use of a 12 px sphere everywhere in the
woodland. On the oak, skyline count was 931 against 1315 and nearby
2487 against 2508. The low, distant view still grouped, 1091 against
2508. The old rule passed these checks. The new projected-size fixture
with four blades showed counts [1, 1] on the old shader, [1, 0] on
the new one against [1, 4] expected. The trace below explains the zero.
No threshold or equality relaxed. Pending host decision.

### The four blades

The zero was a missed draw. A temporary readback wrote the job level,
node, parent, width, split progress, scale, emission flag and chosen
mesh into unused draw argument words for the four-blade fixture.
The large case submitted one level-two group (id 2, no parent).
Its error in the 4–5.5 split band was 6.577, or 22.31 px. It gave
way as requested. The CPU had stopped on seat spacing and submitted
no children. The smaller group scored 2.016 and stayed.

In the protected trial retain ordinary detail where the old woodland
law did, and ease into 12 px on the low bank between 26 and 34 m.
Before pruning the next level, test the largest possible projected
representative using the existing page reach, scale and near side of
the sphere. Allow 5% for rounding stretch in eighths of a power of
two and scale to half precision. The new test now gives [1, 4].
The original skyline and close-up equality test passes unchanged.
Both repository guards passed. These are trial changes pending a
comparison, with the original mirror and shadow cadence in both draws.

### Protected groups against the original grouping

30 December, 2560 × 1440, original shadow cadence and reflection,
alternating two runs each. The first pair measures. The second pair
records the image and reads curve cursors after every frame. These
are loaded runs with the graphics lock. No timing decision uses the
recording pair. Driver peak covers startup through the turn.

| Grouping | GPU median / p95 ms | Above 20 ms | Driver MB | Renderer MB | CPU load | Bank | Earlier crop |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Original | 16.052 / 17.037 | 0/391 | 1574 | 1283 | 11.4–12.5 | 987 | 93 |
| Protected | 19.190 / 20.251 | 37/391 | 1653 | 1399 | 10.9–11.4 | 975 | 88 |
| Original, recording | 18.502 / 25.907 | 138/391 | 1628 | 1342 | 9.5–12.4 | 987 | 93 |
| Protected, recording | 19.589 / 25.814 | 152/391 | 1717 | 1434 | 11.8–13.8 | 975 | 88 |

Count 8 × 8 blocks whose mean display luma reverses with both steps
over four codes. Whole bank (0,96) 1280 × 864, earlier window (16,152)
1232 × 592. Count the first 301 frames, before the 75° turn. Time all
391. The opening and frame 190 matched the recording readbacks exactly
before encoding in each pair. At native size the finer rule breaks up
the pale plates low on the far bank. Little difference in the turn.
Mean vegetation rose 6.451 → 8.920 ms and selection 1.532 → 2.164 ms.
Median foliage instance count went from 534,548 to 2,172,010.

### How full the nine curve outputs are

Read each output's two cursor words and buffer sizes at frame end.
In both recordings the nine buffers held 344.24 MB of 44-byte
vertices and 75.80 MB of 4-byte indices in total at peak. Separate
per-buffer vertex demand peaks summed to 329.40 and 337.94 MB and
index demand to 68.82 and 70.35 MB. Peak simultaneous requests were
281.57 and 285.53 MB for vertices, 58.03 and 58.60 MB for indices.
The groups retain output across frames. Those differences are not
freely reusable space.

At least one cursor exceeded its then current allocation on 15 and 17
frames respectively, including early growth and the turn. The largest
shortfall on both was 6.61 MB vertices and 1.61 MB indices at frame
313 in standing slot 5. The second run also exceeded the near output
by 0.47 MB at frame 358. These are requests, not a measure of visible
loss. See the existing open buffer growth spec. Do not trim the reserve
on this evidence.

### Alternate near shadows during a short step

On 30 December the host chose the protected grouping after comparing
both banks at full size. The pale facets on the original low crowns
ruled out keeping it. After the budget check, inspect the alternating
dark and bright branch on the upper right at five seconds and the red
limb at the left at two seconds. Both occur in both versions.

Run the same 391-frame test for each change below. At this load the
timings and driver peaks are provisional. Check pass counts as well
as total time. Both repository guards and the one-step map test pass.

| Cumulative change | GPU median / p95 ms | Over 20 ms | Driver / renderer MB | Load | Bank / earlier window |
| --- | ---: | ---: | ---: | ---: | ---: |
| Protected | 19.190 / 20.251 | 37 | 1653 / 1399 | 10.9–11.4 | 975 / 88 |
| Alternate near map | 17.943 / 20.146 | 30 | 1704 / 1383 | 65.9–76.2 | 976 / 90 |

The near map ran 241 times instead of 391. Its mean cost fell from
2.074 to 1.279 ms. The first and fully turned views were identical.
At frames 190 and 301 respectively, 0.009% and 0.007% of pixels
changed by over eight codes in any channel. The water and the
turn still read the same by eye. No extra target.

### Smaller reflection

Keep a 480 × 270 mirror at 1440p in the single-sample woodland.
The main image remains 2560 × 1440. Reduce the outer filter weights
as in the trial to keep highlights. Both guards passed.

| Change | GPU median / p95 ms | Over 20 ms | Driver / renderer MB | Load | Bank / earlier window |
| --- | ---: | ---: | ---: | ---: | ---: |
| Alternate near map and smaller reflection | 17.439 / 19.510 | 2 | 1644 / 1365 | 39.4–41.1 | 1406 / 90 |

Mean reflection time fell from 1.393 to 0.816 ms. Highlights remain
visible. In the water at (400,1120) 304 × 240, the same block measure
gives 6754 reversals against the accepted trial's 6714. This is much
more active than the larger reflection (1595). The wider bank window
includes water too. The turn's full-frame reversal RMS was 9.45 codes
against 9.41 before the smaller reflection. The moving water remains
a trade-off. The fully turned view retained its trunk edges.

### How many identical curve points could be shared?

Trace the bytes of every queue write and buffer copy to a forest
curve point page, removing destroyed buffers. Count distinct 32-byte
rows across the live pages, including twig pairs and directories.
Repeat after the turn. Include only the written prefix of each page.
Compare the bytes themselves. Measurements are in decimal MB.

| Pose | Allocated | Written extent | Unique | Repeats at most |
| --- | ---: | ---: | ---: | ---: |
| Opening after warmup | 88.312 | 88.312 | 86.121 | 2.191 |
| After turn | 96.154 | 94.635 | 92.076 | 2.559 |

The standing points and the detail points have different sampling,
links and limb assignments. Sharing even all repeated rows would
save less than 3 MB before addressing them, below the 10 MB cutoff.
Keep both layouts. The main selected-leaf allocation alone measures
125.96 MB at the opening. Check it alongside projected group demand.

### Expanded leaf records

Probe the dispatch limit and the real buffer allocation together
in the browser before changing the renderer. Compare the driver
peak and median while moving. Retain every selected placement.
The shader works out a record on demand past the cached prefix.
These runs use different CPU loads and allocation histories.

| Record cache MB | GPU median / p95 ms | Above 20 ms | Driver peak / moving MB | Load |
| --- | ---: | ---: | ---: | ---: |
| 95 | 17.439 / 19.510 | 2 | 1644 / 1586 | 39.4–41.1 |
| Off | 18.197 / 20.415 | 45 | 1658 / 1488 | 31.5–33.2 |
| 47.532 | 17.403 / 19.568 | 7 | 1617 / 1542 | 27.6–31.3 |

Without caching, selection saved 0.687 ms but vegetation cost
1.546 ms more. Try half the budget for one-sample forests. The
four-sample path can use the record twice and keeps the full cache.

The first focused run also caught the initial 40% streaming reserve
on a fixed oak (9106 drawn of 12789). The first draw already had
its leaves. Apply that reserve only when a tree streams. The same
capacity test, the cached versus recomputed leaf comparison, the
four-blade count and the unchanged skyline and close equality pass.
Both repository guards pass.

Compiled at 47.5 MB, load 28.5–31.1, the same 391 frames gave
17.618 ms median, 20.018 ms p95 and 21 frames over 20 ms (5.37%).
Peak driver 1573 MB, median during motion 1524 MB, renderer peak
1331 MB. Mean selection 1.776 ms and vegetation 9.354 ms.
The bank and earlier window gave 1406 and 90 reversals. Against
95 MB, the number of pixels changing by over eight codes in any
channel at frames 0, 190, 301, 345 was 0, 0, 12, 0. No difference
visible at the bend or on the turn. All three budget checks are
still open. Next, attribute extra triangles to the trees and the
protected ranges, then check wood shading and depth.

### Main leaf work by tree and range

Count each emitted main-view placement and its selected index count
in the classifier, excluding the mirror. Average 391 matched frames
including the turn. These diagnostic draws do not supply timings.
Attribute a placement by its rest seat after the handoff. First count
the seats within 26 m, then the remaining high seats (elevation sine
at least 0.24), then the intermediate bands, then the low distant seats.
A parent and child can fall across a boundary.

| Triangles per frame | Original | Protected | Difference |
| --- | ---: | ---: | ---: |
| Close | 1513209 | 1511569 | −1640 |
| Skyline | 1364010 | 1364034 | +24 |
| Transition | 561791 | 1320363 | +758572 |
| Distant low | 318933 | 3810461 | +3491529 |
| Total before rounding | 3757943 | 8006427 | +4248484 |

Needle shoots account for 72.4% of the increase. Norway spruce adds
1,967,166 and Scots pine 1,107,024. Pine 83045 (74 years) alone goes
from 1,007,929 to 1,734,465. Other large increases are pine 83069
(+145,919), birch 83043 (+114,500), pine 83051 (+110,058) and spruce
83094 (+109,902). The fully protected ranges are not where the cost
grew. Keep those ranges. Check the projected width of the enlarged
face before any change to wood shading.

### First review

Recreate temporal bindings when depth changes, including recovery
at the same size. Start a fresh sequence after clearing the stand.
Only a live temporal sample may borrow a near shadow. Pass the
mirror plan's texel multiplier to the water even in explicit offset
draws. Updated the sampling descriptions. Both guards and five
focused drawing tests passed, including recovery and history reset.

On the review fixes at load 17.9–20.0 the median was 17.392 ms,
p95 19.581, 6/391 frames over 20 ms. Driver peak 1617 MB, renderer
1331 MB. At the opening, bend, end and turn the images matched the
preceding build exactly.

### Which width should open a group?

30 December. Keep the same close, skyline and four-blade assertions.
Before running the walk, the narrow side as a square diagonal left
one group in the large case. Using the largest box face as an
equivalent square left two, as did the diagonal of a 2:1 rectangle
of equal area. The latter two opened the outer group only. A child
is at least a full split band below its parent. Using the largest
stretch still left two. The physical spans had lost the existing
culling margin, which adds 25% of the radius and 15% of the box
diagonal. Apply the area ratio to the same padded diameter instead.
Cap the ratio at one for blades as wide as the 2:1 fixture or wider.

The relative measure passed all five native tests. The one browser
walk (load 13.0–13.7) gave 16.949 ms median, 19.200 p95, 5/391 over
20 ms and driver/renderer peaks of 1617/1330 MB. Mean reported
triangles fell from 24.34 M after review fixes to 23.62 M. The pine
and spruce held their shapes at native size but both windows had
more reversals above four codes. The pine (0,0) 640 × 496 went
266 → 268, RMS 0.2537 → 0.2538. Spruce (752,0) 528 × 488 went
27 → 30, RMS 0.1918 → 0.1909. The windows include other leaves.
The broadleaf window (0,496) 1280 × 376 went 11 → 9. Whole bank
1406 → 1409, earlier window 90 → 93. These are small changes and
do not establish a visible regression, but neither conifer count
improved. Drop the trial under the host's no-increase rule. Keep
the original protected split.

### Wood colour and depth

At radii up to 25 mm the existing mesh relief weight is exactly zero.
Test the larger of both radii at a joint. In the depth draw an ordinary
small radius with no carving needs no bark chart. The codes of both
dead shoots and collars lie above ordinary radii, so both still decode.
No fragment shading, normals or geometry are simplified. The carved
trunk, depth equality, taper and relief tests passed.

Load 19.9–21.3. Median 17.357 ms, p95 19.676, 10/391 above 20 ms,
driver/renderer peaks 1617/1323 MB. Depth 0.830 → 0.824 ms, combined
vegetation 9.294 → 9.366. No clear saving. Opening, bend and turn
were identical. At the end the mean maximum channel difference
was 0.004 codes, worst 59. Both reversal counts were unchanged.
Drop the shortcut. Keep the shared displacement calculation.

A separate count on the same run summed the finest requested rows
per tree from every main selector job upload. The first request was
89.97 MB. The largest was 98.16 MB, against 125.96 MB allocated.

### Five words per selected leaf

Put the ten existing split bits next to the unchanged mesh morph.
Recover the wind limb from the selected leaf or group's shape,
which the draw already reads. No change to stored trees or vertices.
The reflected wind test follows each selected ID into its bound page
and checks the distinct limbs there. Both guards and ten focused
drawing tests passed, including the first dense close draw and
overflow retry. The opening, bend, end and turn matched the review
fixes pixel for pixel. The full motion block data differs during the
turn. The walk counts were unchanged at 90 and 1406.

At load 20.0–21.4, median 17.630 ms, p95 19.665, 7/391 above 20 ms.
The main selection allocation fell from 125.96 to 104.97 MB.
Driver peak fell 1617 → 1594 MB, renderer 1331 → 1307 MB.
The 0.24 ms rise in median needs a matched check under quiet load.

### Area decision after inspection

The host inspected the three native crops and clarified that the
test is visible flicker. With the reversal strength unchanged to
about 0.001 codes and no discernible coarsening, retain the relative
area rule measured above. Use the two longest box sides of the
coarsest drawn indices. A rotated blade can have a wider box than
its face, in which case the rule keeps more detail. Neither culling
nor the CPU bound is reduced.

With the five-word layout, all four checked poses were pixel-identical
to the accepted area trial. Both guards, the new aspect test and six
drawing checks passed. Load 17.2–19.8, median 17.327 ms, p95 19.626,
7/391 frames above 20 ms. Driver/renderer peaks 1601/1307 MB. The
earlier window gave 93 reversals and the whole bank 1409. Mean
vegetation fell 9.396 → 8.941 ms, selection 1.826 → 1.780 ms.

### First reserve and a denser stand

Use the full per-view bound plus 12.5% once for the single-sample
streaming woodland. Keep 40% for other streamed views. A fixed mesh
retains no extra reserve. Later growth uses the same full bound and
readback high water. Eight focused tests and both guards passed.

Use the first sixteen cached trees, two stands of eight at x = 16
and 36 m plus 1.5 m per tree, y = 1 m, z = 17 and 22 m alternating.
Keep their yaw and omit ferns. Start at the same creek opening.
After five frames change the heading from 210° to 178° in one tick.
Read the main cursor's unclamped request and sum the instance words
of the actual indirect leaf draws after submission. Compare every
frame. In the 40% control, capacity grew from 242,726 to 321,587
leaves. First denser draw 213,377 of 213,377, GPU 6.043 ms and
page submission 3.0 ms. Neither time includes reading the counters.

With 12.5% spare, capacity at the start of the measured turn was
again 242,726 and grew to 321,587. All twelve frames matched the
control's counts, including 213,377 requested and drawn on the
turn. That frame took 8.659 ms on the GPU and 6.7 ms to submit.
The slowest GPU frame was 9.467 ms. This exercises growth, not a
guarantee of the cost of allocation on every device.

On the full path, the main allocation fell from 104.97 to 84.35 MB
and did not grow. Under load 13.4–13.8 the GPU median was 17.498 ms,
p95 19.390, 7 of 391 over 20 ms. Driver peak 1574 MB, renderer
1286 MB. Opening, bend and turned view matched exactly. At frame
301, 20 pixels differed by more than eight codes, greatest channel
difference 30, mean maximum difference 0.0056. No visible change
on inspection. Earlier window 93 reversals, whole bank 1409.
Mean pass costs in ms were vegetation 8.981, selection 1.812,
near shadow 1.291, wood tessellation 1.094, mirror 0.852, depth
0.833, wind 0.687, post 0.788, gaps 0.589. These means do not
sum to a median. Timing awaits a quiet comparison.

### Next candidates for measurement only

**Correction after counting.** The previous estimate of about
102 MB for sharing ribbon data incorrectly attributed all of
3V − I to six-vertex ribbons. A gathered twig uses four vertices
and six indices. Both contribute six to that expression. The
separate counts below supersede that estimate.

Both shadow maps together account for 33.55 MB. At
1440p three four-byte and two two-byte images take 58.98 MB.

For time, measure which outline levels actually use the record
cache. Today the first slots get the space even for a two-triangle
blade. Give priority to records reused by many vertices if the
counts justify it, keeping the draw order and cache size fixed.
Removing all records cost about 0.76 ms in an earlier comparison.
That measures the value of the existing cache, not a prediction
for a different order. Neither proposal has been built.

### Outline by enlarged size, trial withdrawn

In the woodland, compare the usual mesh error against one scaled
by the larger of the individual scale and the drawn scale times
its largest stretch (at least one). Raise the CPU mesh bound by
the corresponding padded cluster reach. Same 12 px group rule,
wind, 391 poses and timing method. Read the second word of each
distinct main foliage cursor after submission. It sums the index
counts divided by three times the drawn instances. Exclude shadows
and mirror. The two guards passed. Timing remains provisional.

| Mesh scale | Mean leaf triangles | GPU median / p95 ms | Over 20 ms | Driver / renderer MB | Load |
| --- | ---: | ---: | ---: | ---: | ---: |
| Individual | 7,082,428 | 17.231 / 19.591 | 6/391 | 1574 / 1286 | 17.9–20.0 |
| Enlarged | 70,286,730 | 38.177 / 41.837 | 370/391 | 1643 / 1305 | 13.1–16.1 |

Mean vegetation time alone rose from 8.908 to 28.704 ms. The
instance counts differed on 54 frames, averaging 3,604 extra per
frame over the walk, so this is not an exact isolation everywhere.
The opening and bend had identical counts in both versions. At the
bend, 1,628,076 instances drew 7,260,510 versus 71,815,214 triangles.
The earlier and whole-bank reversal counts went from 93 and 1409
to 102 and 1406. Inspecting the opening, bend and lower bank at
native size, some edges softened but the bright angular faces
persisted at the bend. Stop at the first comparison as requested.
The 20.946 ms increase exceeds the 0.3 ms limit. Keep the existing
outline selection. The source of the remaining plates is unresolved.

### Strip and cache counts, 30 December 2026

Measure the retained renderer on the same windy 391-frame walk
at 2560 × 1440. Use browser instrumentation only. Exclude these
counter runs from timing. Neither storage nor render order changed.

**Strips.** Extend the probe's draw arguments by four words.
Reset them in scan_blocks_pass. In emit_segment count a nonempty
strip on lane zero before and after the capacity check. Separate
is_twig_job from ordinary RIBBON_VERTS. Read each indirect buffer
once per frame even when depth, colour and near shadow use it.
Group by shared cursor. All nine outputs appeared in every frame.

| Kind | Mean requested strips | Vertex share | Bytes now | Saving per strip |
| --- | ---: | ---: | ---: | ---: |
| Six vertices, twelve indices | 239,031 | 25.42% | 312 | 112 |
| Four vertices, six indices | 459,934 | 32.61% | 200 | 56 |

Store length coordinate, radius, tree and packed limb once per end.
Reuse the index pattern. For each of the nine outputs find its
maximum requested bytes before and after subtracting the savings
on each frame, then sum the maxima. The total falls from 381.14
to 347.11 MB for ordinary ribbons alone, saving **34.03 MB**.
The peak across simultaneous outputs falls by 31.72 MB. Both
kinds together would save 63.65 MB across individual peaks or
61.26 MB simultaneously, before padding and separate ranges.
The first change is below the 60 MB cutoff. Neither was built.

**Leaf cache.** In the main vegetation pass, read each actual
indirect level's index and instance counts with its matching start
and ready limit. Hits equal min(instances, max(ready − start, 0)).
Each frame filled exactly the lesser of capacity and instances.
These are prepared records used by draws, not hardware cache hits
or a count of fragments passing depth. Means per frame follow.

| Mesh level | Blades | Hits | Hit share | Triangles | Triangle share with records |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1,461,031 | 666,784 | 45.64% | 3,376,223 | 51.61% |
| 1 | 36,018 | 21,128 | 58.66% | 688,819 | 24.72% |
| 2 | 16,155 | 1,327 | 8.22% | 2,395,961 | 6.02% |
| 3 | 23,629 | 650 | 2.75% | 579,711 | 4.04% |
| 4 | 196 | 5 | 2.63% | 20,389 | 5.14% |
| All | 1,537,028 | 689,894 | 44.88% | 7,061,103 | 29.48% |

Of 41,512 blades with more than twelve triangles only 1,961 hit.
For four-triangle blades the hit share was 96.12%. At frame 345
all 451,385 blades fit. Offline, group consecutive levels down to
zero by slot. Charging each slot against the same capacity in
descending order of its highest reachable index count, keeping ties
stable and low levels first within each slot, would cover 4.605 M
triangles instead of 2.081 M. Accounting in the original order
reproduced the measured total. Recommend measuring allocation
priority alone while leaving actual draw order untouched. The
triangle share does not predict vertex reuse or the time saved.
No cache change has been made.

### A smaller tessellator output, on paper only

There were 16 frames where submitted indices fell short of requests
in the retained build. Frame 1 requested 6,399,267 vertices, but
some did not fit. Frame 2 drew every requested index and held the
largest actual simultaneous count. For every frame, even the
limited ones, the sum of the lesser of capacity and request in
each vertex buffer never exceeded this count. Exclude the separate
resident wood used by the mirror. Keep indices unchanged.

| Frame 2 | Vertices | At 44 bytes, MB | Saving at 36, MB | Saving at 32, MB | Saving at 28, MB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tubes and remaining wood | 2,589,129 | 113.92 | 20.71 | 31.07 | 41.43 |
| Ribbons | 1,698,846 | 74.75 | 13.59 | 20.39 | 27.18 |
| Gathered twigs | 2,109,752 | 92.83 | 16.88 | 25.32 | 33.76 |
| Total | 6,397,727 | 281.50 | 51.18 | 76.77 | 102.36 |

These are decimal payload MB, not driver savings. A 40-byte vertex
saves 25.59 MB. WebGPU vertex strides are multiples of four bytes.
To save 90 MB with these counts requires 28 bytes or less.

| Field in forest_curve.write_vertex | Current bytes | Possible 36-byte layout |
| --- | ---: | --- |
| Position | 12 | Three floats unchanged |
| Normal and section | 12 | Octahedral 2 × 12 bits and eight section bits in four bytes |
| Along, angle, radius | 12 | Three words with the remaining section bits, as below |
| Tree | 4 | Keep the full index |
| Limb, sky, maturity, hinge | 4 | Already 16 + 8 + 7 + 1 bits |

The normal's low bits carry relief hold (7), valley or strip excess
(7) and the strip coordinate (8). With ordinary bark, retain float
along and signed radius, use a 16-bit periodic angle and use 14 of
the remaining 16 bits plus the normal's spare eight for section
data. Reserve a tag for joints. At a joint, fillet.contact_charts
already packs two 30-bit coordinates, two 12-bit radii and a
five-bit blend. A joint has no strip coordinate, so 89 bits plus
a tag and six more section bits suffice. The joint's 19-bit biased
length steps by 0.488 mm at 30 m. A half float steps by 15.625 mm
there. The radius word also distinguishes dead wood, cuts and
joints, so direct half conversion would destroy its meaning.

With 16 bits per octahedral component, full positions and both
identity words, a 28-byte vertex has only 32 bits left for both
section and charts. Even at 32 bytes it has only 64. The 36-byte
proposal still needs visual proof of quantized normals and angles.
The near shadow uses normal and radius for its offset. Colour and
depth use both surface charts for relief. A mismatch can move a
seam even with exact position bits. The mirror uses wood_arena,
which shares the input layout but is not this tessellator's output.
No separate side table, reduced precision test or renderer change
was authorized below the 90 MB threshold. Stop at the counts.

### Allocation priority trial, withdrawn 30 December 2026

Use the highest reachable level's adjusted index count as the
descending priority for selection dispatch. Resolve ties by bucket
and page. Leave the draw loop untouched. The single-sample woodland
alone sorted temporary CPU references. Reuse the slot word that
duplicates its level count minus one. No new GPU storage. Both guards
passed. Alternate A (current) and B (priority) on the card, separate
browser per run. These are GPU timestamp medians over 391 frames
each on the same 1440p walk and turn with wind, under load.

| Run | Whole ms | Vegetation ms | Selection ms | p95 ms | Over 20 | Driver / renderer MB | Load |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A1 | 17.144 | 9.334 | 1.808 | 19.292 | 6 | 1574 / 1286 | 12.1–12.7 |
| B1 | 17.409 | 9.504 | 1.794 | 19.851 | 13 | 1530 / 1286 | 11.2–12.3 |
| A2 | 17.199 | 9.308 | 1.881 | 19.292 | 3 | 1574 / 1286 | 11.7–12.6 |
| B2 | 17.330 | 9.492 | 1.752 | 19.793 | 9 | 1664 / 1279 | 11.7–13.3 |

Pooled medians A → B in ms were 17.159 → 17.396 whole,
9.321 → 9.499 vegetation and 1.837 → 1.773 selection.
All four gave 93 reversals. In the separate counter replay the
recorded share of triangles rose from 29.48% to 65.26%, but the
hit rate for four-triangle blades fell from 96.12% to 2.97%.
At equal slot counts on 346 consecutive pairs, half the sum of
absolute changes in hits by slot position averaged 3023 → 2992,
maximum 46943 → 34957. This is an indicator of redistribution,
not a test of the identity of each blade. The level lists matched
on 368/391 frames between counter runs. Async differences remain.

Compare every display pixel. The A runs matched at opening and
bend, as did the B runs. A versus B changed 1592 and 2083 pixels
there, 9 and 3 by over eight codes. The turn matched throughout.
At the end A1 and A2 differed by 19957 pixels, A1 versus B by
21993 and A2 versus B by 2037. Both B runs matched. Differences
were sparse on inspection. The two paths compute the leaf in
different shader stages. Exact equality failed independently of
the uncertain end pose. Neither pair gained 0.2 ms. Remove the
trial and retain only this measurement.

### Nine wood outputs and two possible layouts, counts only

Use the same 391 frames as the separate strip counts. Sum the
requested vertex and index bytes of each output's pages on each
frame. Count a buffer's capacity once across pages and repeat draws.
Number the standing groups from zero in creation order after the
near output. Peak frames are zero-based and can include reuse of
wood made earlier. MB are decimal. This is the current curve
output, before the pending changes to cuts and lids.

| Output | Vertex allocation | Index allocation | Allocation | Peak request | Frames at peak | Frames short |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| Near | 38.57 | 12.38 | 50.95 | 25.27 | 213 | 0 |
| G0 | 31.08 | 6.20 | 37.27 | 36.26 | 309–311, 381–384 | 2 |
| G1 | 36.48 | 7.74 | 44.22 | 43.82 | 313–314, 377–379 | 2 |
| G2 | 49.27 | 10.22 | 59.49 | 57.85 | 67–79 | 1 |
| G3 | 37.84 | 7.95 | 45.79 | 45.67 | 374–375 | 2 |
| G4 | 38.40 | 8.13 | 46.52 | 45.18 | 374–375 | 5 |
| G5 | 29.16 | 5.94 | 35.10 | 34.03 | 315–316, 375–376 | 6 |
| G6 | 35.60 | 7.37 | 42.97 | 41.67 | 310–312, 380–382 | 3 |
| G7 | 42.69 | 9.88 | 52.57 | 51.39 | 152–164 | 6 |
| Sum of maxima | 339.09 | 75.80 | 414.89 | 381.14 | | 16 distinct |

**Opening.** After 16 warmup draws of the first pose, the camera
starts to move. The count reads the view, tree and curve data and
wind detail, without a previous depth texture. The standing groups
have their own frustum margin, 0.07 in the woodland. On an all-group
refresh only one gets the margin. The next movement renews groups
without a margin. Requested MB at frames 0, 1, 2, 10, 60 and 313
were 320.47, 339.60, 339.52, 339.05, 333.76 and 331.47. The near
opening genuinely needs the wood. The largest full demand is
281.50 MB vertices plus 58.02 MB indices at frame 2. The largest
allocation is later, at frame 385, when demand is 317.98 MB.

**Sharing.** Pooling eliminates none of a frame's requested bytes.
The sum of separate peaks includes indices. Compare 381.14 to
339.60, a difference of 41.53 MB before reserve. Treating vertex
and index high water separately gives 314.18 + 67.08 versus
281.57 + 58.03, a difference of 41.66 MB. G2 with G4 saves at most
12.79 + 2.90 = 15.70 MB in that model. G0 peaks with G6, and G3
with G4 and G5. Pooling all with 1/32 spare would nominally take
350.21 MB, 64.68 below actual allocations. This latter comparison
also removes other headroom, including near wood, without proof.

A clean group keeps its ranges and indirect arguments. Moving the
range requires copying or remaking it and fixing offsets. A single
vertex binding would need over 256 MiB on this walk. The shader's
scan caps the index range, and emit drops non-fitting segments and
shortens the indirect draw at the first shortfall. A later demand
readback grows the buffer and triggers a rebuild. On frame 1 the
draw omitted 177,026 requested triangles. This is a count, not a
claim that all were visible. No retrospective growth repairs that
frame. A pooled range with delayed feedback has the same problem.
Reject sharing without a same-frame guarantee. Keep the existing
missing-wood issue separate.

**Strip ends.** Proposed payload per strip with fixed indices shared
by instances, one record for each end, leaving tubes alone.

| Kind | Current B | Possible B | Count at frame 2 | Saved MB |
| --- | ---: | ---: | ---: | ---: |
| Ordinary | 312 | 144 | 283,141 | 47.57 |
| Gathered | 200 | 112 | 527,438 | 46.41 |

An ordinary end can use 72 bytes as scalar words. Centre, side and
crest take 36. Drawn width, material radius and along take 12.
Tree and limb with sky take eight. Three angles take 12. A final
word carries three eight-bit strip coordinates, seven bits of excess
and ground clearance. Preserve cut flags separately in the unused
maturity bits of the strip, deriving hold from cut height and final
position. Keep the displaced centre, narrow stroke fraction and
true width distinct. The crest is a third vertex.

A gathered end can take 48 bytes. Centre and side take 24. Its
crest affects only shading and can use four octahedral bytes. Two
signed edge offsets, two angles and the strip codes with excess
take 20. The pair shares 16 bytes for tree, limb with sky, material
radius and length. The gathered and ordinary sides do not have the
same codes. Keeping the gathered crest as three floats instead
raises that strip to 128 bytes and lowers the saving to 85.54 MB.

Subtract these payloads on each frame, before taking the maximum.
The largest complete frame falls from 339.52 to 245.53 MB, saving
93.98 MB. The peak request including short frames falls from 339.60
to 245.60 MB. Separate high waters for tubes and both strip streams
would total about 287.13 MB before reserves, alignment or dispatch
data. No measured driver or speed saving follows from these counts.

Of these proposals try strip ends first, subject to approval.
Colour, depth and near detail shadow would need strip draws with
matching expansion. The resident mirror and wide shadow need none.
Each strip type needs its own fixed index pattern. A shared shader
can read both by word offset. Endpoints are local to a segment.
Even neighbouring spans may have different tangents, so sharing
an address cannot by itself guarantee joins. Check the original
end positions, cuts, wind, coverage handoff, shadow and first-draw
capacity. Additional vertex work, draw order on depth ties and the
precision of the gathered crest all need measurement.

### Which short draws reached the screen

30 December 2026. Baseline 285d95ce5. The 391 draws include 16
short frames, all in the eight standing outputs. The near output
and its tight shadow were complete. There were 720,440 omitted
triangles across the frames, counting repeated losses again.

Replayed the same path with headless Vulkan WebGPU at 2560 × 1440.
Made the vertex and index buffers and their actual bindings larger
in the probe. Checked all eight standing groups' requested counts
on all 391 draws against the original. Kept every pose, wind time
and sample phase. On the short frames only, repeated the original
index limits for both depth and colour. The full control draws the
same pose with room already available. Holding the camera still
for 18 extra draws at each shortage would itself change the selected
wood on three turns, so the comparison freezes the input to that
draw and preserves motion up to it. An extra control substitutes
the last complete mesh of just the short groups, seen through the
new camera. The buffers copied for that comparison are test-only.

Pixels count a change greater than the given number of display
codes in any channel, across the whole image. Raw precedes history.
Held compares the old mesh against the full control. The maximum
is for the short draw after history. An asterisk marks a near mesh
that arrived at a different time during the turn, so those numbers
include that effect. Frame 0, without any cut, matches exactly.

| Frame | Missing triangles by group | Total | Raw >8 | Display >8 | >32 | Max | Held >8 |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | G1 45,744 · G2 34,580 · G3 31,956 · G4 56,876 · G5 7,870 | 177,026 | 159 | 9 | 0 | 12 | 26 |
| 73 | G7 2,988 | 2,988 | 9 | 1 | 0 | 9 | 569 |
| 100 | G7 726 | 726 | 2 | 0 | 0 | 2 | 595 |
| 101 | G7 726 | 726 | 1 | 0 | 0 | 3 | 762 |
| 113 | G7 29,746 | 29,746 | 96 | 1 | 0 | 10 | 930 |
| 126 | G7 13,438 | 13,438 | 15 | 0 | 0 | 6 | 778 |
| 127 | G7 13,438 | 13,438 | 16 | 3 | 0 | 15 | 1106 |
| 191 | G6 1,060 | 1,060 | 1 | 0 | 0 | 4 | 19 |
| 305 | G0 1,170 | 1,170 | 280 | 50* | 1 | 33 | 933 |
| 309 | G0 3,776 | 3,776 | 130 | 51* | 0 | 28 | 398 |
| 310 | G5 864 · G6 5,690 | 6,554 | 63 | 56* | 2 | 40 | 137 |
| 311 | G5 864 · G6 5,690 | 6,554 | 44 | 21* | 0 | 21 | 122 |
| 313 | G1 15,484 · G4 134,088 | 149,572 | 1027 | 1327* | 265 | 132 | 312 |
| 315 | G3 3,824 · G4 79,425 · G5 43,032 | 126,281 | 653 | 543 | 20 | 41 | 367 |
| 316 | G4 79,425 · G5 43,032 | 122,457 | 715 | 624 | 16 | 47 | 287 |
| 317 | G4 48,964 · G5 15,964 | 64,928 | 390 | 318 | 4 | 40 | 904 |

Frame 313 drops a thin sunlit trunk at the left. The raw draw's
near counts match there, though frame 311 in its recent history
does not. Holding each entire last group brings that trunk back
and reduces the pixels over 32 from 265 to 10. But across the 16
frames it raises the number of pixels over 8 in 13 cases. On 127
the difference rises from 3 pixels to 1,106. The camera has moved
since these ribbons were faced and their levels chosen. Holding a
whole group everywhere is a visible trade-off, and a large turn
can also show past its previous view. This was a measurement only.

### Sizing the first picture and the near output

The peak is real. Seven standing groups started without their normal
0.07 view margin. A step renewed all seven. Giving every group that
margin before walking moved the demand peak to frame 0. At frames 0,
1, 2, 10 and 60 the new demand was 339.81, 339.71, 339.63, 339.16
and 333.83 MB. The first short frame was now 72. Thirteen frames
still ran short, all in standing groups. Sizing the opening does
not ensure a complete turn.

The near output serves the eye and, for the detail pages, the tight
shadow. It reserved space for half the active segments plus 500,000
vertices, and at least three million indices in case of a carved
trunk. The first replay had no carving. The measured high waters
were 459,761 vertices and 1,264,485 indices on different frames.
For this test only, with no active carving in the woodland, start
at half the segments or 500,000 vertices, and twice the segments
or 1,500,000 indices, whichever is greater in each case. Leave
the usual 1/32 spare and feedback growth. The near pair fell from
50.95 to 28.88 MB. No near draw was short. All wood allocations
peaked at 393.50 instead of 414.89 MB. The driver peak was
1,619 MB before the walk and 1,577 MB on it. Median 17.08 ms,
0.51% over 20 ms. Load 19–20, provisional.

A rehearsal of the entire route followed by the same 391 draws on
the same renderer had zero short draws in the second walk. It also
brought more detail into the near output. That pair grew to 36.72 MB
for up to 33.43 MB of requests. Combined peak request 347.78 MB,
peak allocation 401.35 MB. Driver peak 1,686 MB before the second
walk, 1,611 MB during it. Median 19.28 ms, 30.69% above 20 ms at
load 19–20. This is evidence for checking every recorded draw against
its demand. A rehearsal alone cannot guarantee subsequent frames.

### A joint rebuilt from the two ends of each gathered span

On 30 December 2026, before the change to back faces, tried the
gathered strips alone on the first-view and near sizing experiment.
At the end of the path, wind off, 2560 × 1440, the browser compute
shader wrote and reloaded the proposed endpoint words inside the
emitting lane. One draw used the original corner and normal. The
other used the reconstructed corner and normal with full crest,
including the round trip for the strip codes and excess. Both
wrote the ordinary expanded vertex and index arrays. The attributes
shared by a span were still available directly. This tests the
joint calculation, not persistent storage, draw order, cost or wind.

Of 1,881,924 emitted gathered vertices, zero positions or normals
changed bits on reconstruction within each run. Two signed 16-bit
octahedral components for the crest changed 1,881,898 normals,
at most 0.00001543 in vector length. Retaining the full crest costs
16 more bytes per span. Prefer that 128-byte variant if pursued.
The estimated saving for both strip kinds then falls to 85.54 MB
of payload before reserves. This is not a measured driver saving.

Of 31,104 complete strips read back near the view, 11,321 end and
start pairs shared tree, limb, level and identical grown position.
All 4,412 in frame within 15 m had matching centres. Each span
faces the camera with its own tangent, so their corners differ.
For a visible-surface check require depth within 6.5 cm in a 3 × 3
window, convex faces at least one pixel long extending to both sides
of the centre, a turn at most 90 degrees and corners within 120
pixels along each axis. This includes 795 bends. A nearby match
in depth does not ensure that every part of a bend is visible.

Largest outside triangle among those bends in both runs, tree 15,
limb 51, level 0, 14.27 m away at (2030.64, 587.03). The outside
corners lie 0.746 px apart. The triangle from the joint to those
corners covers 0.36968 px² and the inside intersection 0.38817 px².
Neither grew. The full display and history depth matched byte for
byte. Between runs, 687 strips on tree 149 outside the picture had
different output addresses and some different sides. The per-lane
comparison above uses the very same source on both paths to avoid
confusing that variation with reconstruction. No strip layout or
shader change retained. Recheck after the winding change.

### Spend sides before dropping a span

The first attempt took eligible tubes in scan order. That included
the nearer branch on 127. Taking tubes below two pixels of radius
first reduced pixels over eight levels apart from 405 to 125 on a
draw that still used strips on 127. Both attempts used the usual
group margins and original stream. Neither clipped a span in the walk.

The two ranks fit in the top bytes of the existing local offsets.
Each 256-span block gets eight more bytes for the two sums. Both
ranks are in segment order. The scan changes only as many plain
eight-sided tubes into the existing rounded strip as it needs to
free ten vertices and 36 indices apiece. Later pages start after the
actual output. Demand feedback still asks for all the sides.

The test with a 300-span helix limited to 3,000 initial vertices
and the usual spare reached only 193 spans before this change.
It now finds all 300 by reading the indexed triangles of that first
draw and finds full detail on the next. Both shader checks and the
generation limit guard passed.

Browser check with emit failures counted at the capacity guard,
at 2560 × 1440 and wind 0.44, without a prior walk. All 391 standing
requests matched the earlier control. No lane hit that guard, and every
page drew exactly its demand minus 36 indices per conversion. Thirteen
frames used strips for tubes, including 18,110 spans on frame 1 and
16,309 on frame 313. Which adjacent frames are affected depends on
feedback arrival. On this run frame 126 used 1,487 and frame 127 had
already grown. The other run above covers delayed feedback on 127.

Against ample room the whole frame differed by over eight display
levels at ten pixels on 127 and 387 on 313, with zero and four over
32. The narrow sunlit trunk is present. Around each of these frames
take four steps either side and subtract the control's frame-to-frame
change from this draw's. Over a 320 × 192 crop on the largest
difference on 127 and on the lost trunk on 313, the worst mean
absolute residual in any step was 0.0147 and 0.0205 codes. At most
22 and 30 pixels in one step differed by over eight in a channel.
No abrupt loss was apparent in the crops. As before, async near
arrivals can contribute to the differences on the turn.

Limit found by also instrumenting startup. The first two submitted
draws before walking exhausted all eligible tubes in standing groups
2, 6 and 7 and still missed 100,964, 3,156 and 34,994 triangles
respectively after simplification. From draw three through the end
of loading the output fit. A view with too few eligible tubes or
an earlier page filling the whole allocation can still truncate.
This is not a universal capacity guarantee. The opening still should
cover startup until a confirmed complete draw. Do not treat the
first submission as ready or count a rehearsed walk as live proof.

### Cost of the fallback and the uncarved near reserve

Three freshly opened 2560 × 1440 browser walks on the same route
with wind. Each used its own build with timestamp queries and
without the diagnostic counters. Load varied, so the differences
are provisional. Times are milliseconds and peaks decimal MB.

| Build | Load | Median | p95 | Over 20 | Wood mean | Renderer | Driver |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before | 9–10 | 16.854 | 19.166 | 7/391 | 1.074 | 1286.04 | 1536.54 |
| Thin tubes first | 15–16 | 16.930 | 19.137 | 1/391 | 1.096 | 1286.12 | 1536.54 |
| Also narrower reserve | 13–15 | 17.206 | 19.284 | 4/391 | 1.103 | 1264.88 | 1565.18 |

A separate instrumented first walk on the third build matched all
391 standing requests again. No missing span, 14 frames with tubes
converted, zero failed emits. No near conversion, peak request
25.85 MB in 28.88 MB. The first two startup submissions were short
in the same three standing outputs as before. Full detail from the
third through all 345 pre-walk submissions. The narrower reserve
reduces renderer allocations, but this driver peak did not fall.
The uncarved near output still grows. Carving retains the larger
reserve. Both guards and three drawing tests passed, including
the shared output, initial shortage and capacity retry tests.

### Opening and rebuilding, 30 December 2026

The landscape holds its camera while existing asynchronous wood
readbacks confirm the latest draw. No extra readback. A rebuild or
changed drawing size restarts the hold. A one-second deadline uses
the first active refresh at or after it and records a performance
measure with the timeout flag. It cannot make a device that has yet
to submit anything present a frame.

The headless WebGPU browser on the test stand at 2560 × 1440
reached the first submission in 10.730 s and confirmed wood in
11.160 s. The extra 430 ms misses the ten-second goal even before
any network allowance. This local run used the placement harness,
cached tree data and no screen readback. A separate pair of
captures at the same camera shows the first available draw and
the released one, 428 ms apart. History and wind advance. The
nearby trees keep the same outlines. Resizing to 1920 × 1080
held the still 283 ms without readback.

On the growing eight-tree landscape the wait after first submission
was 102 ms. Resize and regrow held for 32 and 80 ms. Forcing the
ready flag off on another resize released at 1014 ms and recorded
a timeout. Nine entry tests passed, as did the feedback and retry
checks and both shader and generation guards. No visitor creek
route is included in this comparison.

### Standing strip storage, 30 December 2026

The two sides of a gathered twig take 128 bytes per span instead
of 200. The sides and crest of a rounded strip take 144 instead of
312. The end frames are local to each segment, even where two
tangents differ. Both draws reuse fixed indices. A conventional
tube remains indexed, and the near output shared with the shadow
still carries ordinary vertices. Standing pages now take up to
two more indirect draws each in depth and colour. Their depth
vertices also have to read and reconstruct corners.

| Loaded walk, 391 frames | GPU median / p95 ms | Over 20 ms | Renderer / driver peak MB | Load |
| --- | ---: | ---: | ---: | ---: |
| Before joining | 17.107 / 19.272 | 2 | 1273 / 1522 | 14.9–16.1 |
| Joined | 17.132 / 19.319 | 3 | 1319 / 1624 | 18.5–19.4 |
| Joined, strip ends | 17.489 / 19.804 | 11 | 1219 / 1521 | 27.3–30.0 |

These separate headless WebGPU processes ran with desktop activity.
They do not settle the budget. Mean depth went from 0.84 to 1.25 ms.
The instrumented walk found no clipped spans on 391 frames. It
used coarser spans on 21 frames, including 2761 on frame 313.
Peak output capacity was 321.41 MB against 263.87 MB requested.

Before changing storage, peak gathered output went from 105.50 to
114.18 MB and inputs from 18.16 to 19.06 MB. All outputs together
requested 339.63 then 348.38 MB at peak. Their reserved capacity
peaked at 392.47 then 403.89 MB. These peaks are not simultaneous.
Only 45.28 MB of the 101.38 MB driver increase appears in overall
renderer peaks. The rest includes allocation overhead and transient
usage outside that count. It cannot be assigned to finer twigs.

With identical sampling at rest on frames 0, 190, 301 and 345 the
2048² shadow and 480 × 270 reflection agreed byte for byte. The
mean absolute difference of the worst colour channel per pixel
was 0.00137, 0.00151, 0.00122 and 0.00459 on a scale to 255.
55, 40, 23 and 132 pixels differed by more than eight codes.
Inspected the worst pairs. No visible joint or missing span.
The strip draws change tie order, so colour is not byte-identical.

The ordinary walk starts after a wall-clock wait. Its number of
earlier submissions varies, so the eight-position sample sequence
can start at different offsets. The original comparisons had mean
worst-channel differences of 0.963, 1.646, 1.739 and 1.191. Even
the original layout against itself gave 1.661, 1.646, 1.738 and
1.190. Reset both sequences with one explicit offset before the
same 16 warm draws and set the same clock, wind and turn. The four
moving pairs now give 0.00121, 0.00172, 0.00185 and 0.00515, with
47, 49, 41 and 131 pixels above eight. This isolates phase as the
large difference. Reconstructing the corners and resolving depth
ties in a different draw order can still move individual pixels.

The short-capacity test covers all 300 spans across the scan block
boundary in both layouts before and after growth. Both guard suites,
the busy feedback case and the projected blade test also passed.

A further control moved the same uncompacted walk forward by three
warm draws only. Differences were 0.874, 1.673, 1.406 and 1.293
codes. Matched walks both gave 115 bank reversals over four.
At load 28–32, the matched control measured 17.439 ms and 1686 MB
on the driver, the strip layout 17.392 ms and 1501 MB. The mean
depth times were 0.838 and 1.246 ms. Other work was still active.

### Accounting for entry

Local browser, cached stand, same opening. The earlier 11.160 s
run did not have internal stage marks. A repeat on that build
took 11.194 s, including 1.627 s to the renderer, 8.548 s to set
the scene, 0.622 s to the first submission and 0.397 s more to
the confirmed complete draw. Neither number includes generating
or packing the 153 trees. That happened once ahead of time.

A second replay under load added marks inside setup. The wall
times below include the loopback server, waiting and JS handling.
Placement includes decoding and issuing writes. The queue drains
while the CPU works, so the last wait is only the exposed tail.

| Stage, seconds | Before join | Joined with strip ends |
| --- | ---: | ---: |
| Page through renderer initialization | 1.318 | 2.334 |
| Stand description and placement data | 0.214 | 0.328 |
| Material setup | 0.304 | 0.388 |
| Terrain and ground cover | 2.255 | 2.286 |
| Fetch 153 packed trees, one at a time | 2.105 | 4.347 |
| Place trees and submit writes | 0.386 | 0.566 |
| Prepare eleven live ferns | 4.233 | 4.150 |
| Compact and set light and camera | 0.012 | 0.028 |
| Remaining placement queue wait | 0.293 | 0.190 |
| First non-skipped submission after drain | 1.145 | 1.505 |
| Additional time until confirmed complete | 0.947 | 1.254 |

Entry released at 11.858 and 15.440 s on timeout, before the first
non-skipped submission. Complete draws arrived at 13.212 and
17.375 s. These are loaded diagnostics, not a claim about network
delivery or the quiet build. The local stand and tree files alone
were 273 and 277 MB respectively.

A further WebAssembly run on the joined scene timed the eleven
fern calls internally. Of their 3.699 s, generating the meshes
took 0.911 and preparing retained detail, packing, placing and
issuing writes took 2.747. The balance includes requests, parsing
and call overhead. Total entry was 13.324 s to the deadline,
14.508 s to complete. Proposal only: prepare both the base and
retained close records for the eleven seeds alongside the existing
packed trees. Keep close promotion free of generation and packing,
check exact plant meshes on the walk and count additional transfer
bytes before adopting this change. 3.66 s is the upper bound on
the removed synchronous work, not a measured speedup.

### Pine material, 30 December 2026

The three nearby Scots pines at the bend now use a local bark
colour of (0.26, 0.155, 0.084) instead of (0.48, 0.126, 0.065).
Only the scene values changed. Compared the four settled views
including both edges of the opening. The branch on the right and
the trunk behind the left foliage both lost the red cast. The
first four-view capture had not confirmed asynchronous wood at
the last two stops. Confirmed both in follow-ups and compared the
images byte for byte. Both matched. Two pale flat leaves still
stand out across the oak fork after the tree update, with the same
faces visible before the join. Left foliage unchanged.
