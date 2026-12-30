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

The paired walk with protected groups already has the vertex and
index cursor of each of nine wood outputs on every frame. For
standing uncut wood a ribbon costs six vertices and twelve indices.
Tubes use at least three indices per vertex, including extra rings.
Consequently at least max(0, 3V − I) of the V requested vertices
are on ribbons, where I counts indices. Do not apply this bound to
cut faces. It counts requests, including any beyond capacity.

A ribbon currently uses 6 × 44 + 12 × 4 = 312 bytes. All three
vertices of an end repeat its length coordinate, radius, tree and
packed limb with sky. Storing them once per end saves 64 bytes.
The same twelve indices could serve every instance, saving 48 more.
Keep all position and normal bits. For each frame and slot subtract
112 × max(0, 3V − I) / 6 from the requested 44V + 4I bytes.
Sum the nine individual maxima. This model takes 408.24 to at most
306.49 MB of requested payload. Simultaneous peak goes from 344.13
to at most 254.20 MB. Those are layout estimates. Separate draw
ranges, alignment, reserve and storage reads could consume the
saving or slow the picture. Do not shrink the capacities on this
estimate. Both shadow maps together account for 33.55 MB. At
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
