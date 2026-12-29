# Fine wood and leaf light

29 December 2026. Stack on 7e056653e. The decision concerns the shared
renderer. No changes to the stand, simulation, group selection or camera.

## Coverage

The four-sample test with two black samples of quarter coverage on white
read 188 before the change and passed at 240 ± 2 after. The scene is
linear HDR. A negative alpha records the area of a pixel covered
by the wood, minus one. Intersect the real strip with the pixel along
the dominant screen axis. Divide its area among the samples covered by
the wider strip, capped by the available samples. The existing composite mixes the two graded colours
before the hardware resolve. Opaque samples keep their old path. Shadows keep the
raster footprint. A gathered strip left beside a fully promoted shoot
on a wide lens is a duplicate, so both draws lose that sliver. No additional target, buffer, sorting or surface draw.

Only the excess from the minimum screen width is discounted. A group of
twigs still stands for the full area of the shoots it represents. During
promotion, apply the share of the whole stroke to its parts. The
fraction uses the seven bits of the normal that hold the root valley
on a tube. Four further bits in each of two components carry a ribbon
coordinate. Zero marks a tube. A cut face still reads its own seven bits.

The scene contains only the nearest surface at each sample. A covered
sample therefore needs an estimate. Prefer an uncovered sample at or
behind it in the same pixel. When the whole pixel is covered, look up to
one pixel away. If all candidates are nearer or themselves widened wood,
retain the wood. The reconstruction cannot see through a pile of twigs.

### Rejected and retained trials

Use a live 2560 × 1440 view, four samples, crop (1190,300) to 320 × 326.
Move the creek camera from 0.95 by 0.00065 of the path per frame. Use
16 poses per series with the air still, then with strength 0.44 and
wind time 1 + frame / 30 seconds. At each pose remove the minimum in
the reference and average 16 four-sample draws in linear display light.
Shift the projection by each pair drawn from ±1/8 and ±3/8 pixels.
Brightness is 0.21 R + 0.72 G + 0.07 B on the 8-bit display. For flicker
take the mean absolute frame difference of the signed error against the
reference. This subtracts the motion in the finer view.

| Original leaf light, successive trials | Bias, calm | Wind | Flicker, calm | Wind |
| --- | ---: | ---: | ---: | ---: |
| Uncorrected | −6.74% | −6.57% | 8.31 | 9.41 |
| Same pixel only | −4.12% | −4.03% | 9.22 | 10.09 |
| Include neighbours | −2.46% | −2.42% | 6.72 | 7.38 |
| Also reduce half-width to 0.295 pixels | −1.03% | −1.03% | 5.61 | 6.11 |

Same-pixel reconstruction left dark dots and increased flicker. Reducing
the supporting geometry also changes the shadow footprint and loses the
near stroke's two-sample core. Keep the original geometry. These trials
used separate launches. Use matched draws with the finished light below
to judge the result.

In the final comparison each lighting rule has its own physical control.
Hold the wind solver still while swapping the draws and jittering the
projection. All 32 repeats at the same pose matched byte for byte.

| Hanging spray | Bias, calm | Wind | Flicker, calm | Wind |
| --- | ---: | ---: | ---: | ---: |
| Original | −6.641% | −6.476% | 8.302 | 9.383 |
| New light alone | −6.581% | −6.410% | 8.177 | 9.263 |
| New light and coverage | −0.789% | −0.747% | 5.584 | 6.104 |

At crossings there is only one depth per sample. Two twigs in a pixel
can share a count. At a diagonal the dominant axis approximates the
area. Bloom reads the scene before the correction. The corrected light
does not change the depth seen by an overlay.

## Leaf light

The first trial looked at opening and end with each of the shade terms
on the same corrected wood. Over the end beech (250,100,705,576) the
mean was 79.3 today, 69.7 with the study's sky shade, 69.0 extending
the near term, 70.0 with both terms gentler, 71.6 with sky and green
scatter. At the opening (0,350,780,400) the same means were 61.1, 50.7,
50.2, 51.1 and 52.6. Both terms largely darkened the same boughs.
The local contact response already multiplies open light and reflection.
Drop the second distance-dependent multiplier. Keep direct light and
the existing transmitted beam. At a split the anchored leaf interpolates
the recorded sky of parent and child. All levels use the same response.
The material's crown shade at zero leaves light open.

With the final width the end beech averaged 72.6 and had no values
below 8 of 255. In the crowns to the right (1720,50,560,515) the fifth
percentile went from 23.0 on the base and 16.9 in the original shade
study to 25.0. The share below 8 was 0.407%, 0.655% and 0.349% in that
order. The opening averaged 52.9. The large faces within some distant
crowns are still visible. This change leaves grouping alone.

## Taper and distance

The old continuity assertion asked for a sum of colour differences
over 20 in a single pixel. The original 64-sample control removed the
minimum in the ribbon shader, leaving every other calculation in place.
No row was blank. These are the counts it called gaps.

| Room and tip | 8 m, 65 px/m | 2 m, 160 px/m | 0.4 m, 160 px/m |
| --- | ---: | ---: | ---: |
| Studio 0.75 mm | — | 0/145 | 0/145 |
| Studio 0.30 mm | — | 20/145 | 17/145 |
| Eight streamed, 0.75 mm | 169/400 | 2/1160 | 8/1160 |
| Eight streamed, 0.30 mm | — | 145/1160 | 111/1160 |

Keep the Studio cutoff on the thicker shoot. Clay still draws the full
support so keep the cutoff on both tapers there. In the side-light test
the physical control gave 0.95–1.07 and 0.78–1.16 in Studio, 0.93–1.10
and 0.80–1.22 in the forest. Keep that test unchanged. A one-sample
target keeps its old output and has no four-sample continuity guarantee.
Neither the valley nor the creek selects a one-sample path by phone size.

The wide lens exposed a second effect. In metres a twig can narrow at
the edge as its screen width stays constant. The grouped width used to
stay at least the twig radius even when the close strip was narrower.
Removing the screen minimum in the reference then left more of that
duplicate. Holding the group selection fixed cut the worst row error on
the thinnest outer shoots from 0.136 to 0.018. One thicker shoot still
had errors up to 0.206. The gathered strip has to give up the last of
its width as the tree's own twig takes its place.

The corrected handoff retains the width of a gathered group until the
close strip comes in. When the near width is smaller than the radius it
interpolates down to that width at full detail. The same geometry is
used for shadow casting, with the original shadow sampler. Shadow maps
do not have the camera's four colour samples.

The row test uses two 16-position lattices (strides 5 and 7 in the
second dimension) with four hardware samples each. Each row integrates
the light missing from five pixels relative to the sky five pixels to
either side. Use linear RGB, averaged over channels. Allow the largest
row discrepancy between the two controls in that view, plus four sRGB
codes at white (0.036 in linear light, one code at both ends of the
contrast measurement for each of at most two occupied pixels). A blank
row fails independently. Keep the old two-pixel width ceiling on the
lit page as well. Compare each row's largest change on a slow pan
with the larger jump for that same row in the two controls, no margin.

| Worst row error | 8 m | 2 m | 0.4 m |
| --- | ---: | ---: | ---: |
| Studio 0.75 mm | — | 0.0183 | 0.0159 |
| Studio 0.30 mm | — | 0.0156 | 0.0152 |
| Eight streamed 0.75 mm | 0.0180 | 0.0203 | 0.0168 |
| Eight streamed 0.30 mm | — | 0.0197 | 0.0191 |

All static rows present. In the 0.75 mm streamed test the control
spreads were 0.0413, 0.0328 and 0.0243. The new side-light ratios in
Studio were 0.96–1.02 and 0.80–1.22, in the forest 0.94–1.05 and
0.84–1.22. Both Studio tapers also passed the old cutoff in clay.

Three isolated changes to the drawn shader each failed the same Studio
row test. Forcing full opacity as before gave a maximum error of 0.3318.
Scaling by the width ratio with no neighbour lookup gave 0.2741. Both
failed against 0.0230 + 0.036. Removing tips below a fifth of the stroke
left 30 blank rows and an error of 0.0679.

### Motion on the tapered shoots

Pan one pixel over 12 frames, advancing wind by 1/30 second per frame.
Follow each of eight shoots along 145 rows at 160 pixels per metre.
Use a 2 m view in calm and light air. In a gust at 2 m the last tip
went out of frame. For that gust keep the image scale from 12 m with
the camera aimed 18 cm further right. The geometry fits the view there.
No blank rows, no row wider than two pixels at the old threshold, no
row outside the two controls' spread plus the stated light margin.

| Wind | Worst row error | Largest excess jump |
| --- | ---: | ---: |
| 0 | 0.0235 | 0 |
| 0.10 | 0.0286 | 0 |
| 0.44 | 0.0421 | 0.00456 |

The strict jump check failed in the gust. Two exploratory 2 m breezes
while tracking the tip also exceeded the reference, by 0.00870 at 0.05
and 0.00172 at 0.02. All three are smaller than one code at white.
These values are integrated linear differences, not 8-bit code counts.

### The same display for both controls

After joining c0f3929ff, capture the same eight shoots again. Each
control now averages sixteen four-sample images pixel by pixel, in
linear RGB. Encode that mean once with the sRGB transfer function
and round to the nearest 8-bit code, ties to even. The input images
are already 8-bit sRGB, just like the live view. The old test tracked
each jittered image separately and averaged row readings. The middle
column below uses the same pixels as the new test without the final
encoding. Values show the largest positive jump excess in 1,160 rows.

| Wind | Old | Average pixels | Display |
| --- | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 |
| 0.02 | 0.001720 | 0 | 0 |
| 0.05 | 0.008696 | 0 | 0 |
| 0.10 | 0 | 0 | 0 |
| 0.44 | 0.004560 | 0.000680 | 0.000451 |

One channel rounded from code 254.5 to white changes at most 0.004455
in linear light. With the sky held fixed, two occupied pixels in each
of two frames give an upper bound of 0.01782 for the jump error. The
original 0.00456 lies inside it. That bound alone does not identify
the cause. Only 0.000229 of the reduction came from the last rounding.

Replaying the recorded shader mutations through the new Rust readout,
opaque wood failed at 0.32857 and the dotted trial at 0.27089, both
against 0.05937. Missing tips failed on 30 blank rows at 2 m and 32 at
0.4 m, with errors of 0.06924 and 0.06906. A one-pixel change from
154 to 152 against a constant control trips the jump assertion at
0.0091545. The new unit test expects that specific rejection.

The remaining gust failure was shoot three, row 24, poses 4 to 5.
Instrumenting the four samples in the composite showed four hits in
column 175 becoming two there and two in column 176. Area went from
0.429565 to 0.429199, wood light from 0.0274 to 0.0276. The change in
the same five pixels was 0.000429 before display and 0.004485 after.
Recentring each image separately changed which sky pixels were read
and added 0.029052 to the measured jump. The live jump of 0.033537
exceeded the controls' maximum of 0.033085. In an offline diagnostic,
using one common window for each pair across all three draws left no
positive excess in any of the five pans. The strict test still fails
with independent windows.

### Final test with a common window

For each pair of frames take the midpoint, rounded down, of the leftmost
and rightmost centres among those six readings. Keep the same five pixels
and the same two sky taps there for both frames and both controls. Each
centre must fit within one pixel of that midpoint so that even a shoot
split over two pixels fits. A centre at the edge of its tracking lane
fails too. The individual brightness, presence and width checks still
use the original five pixels about each centre. The allowed excess is
still zero. The change is confined to measurement.

Replaying the same samples through the Rust test gave these results.
The last column is the smallest distance to the jump limit over all
rows, computed independently from the pixel bands.

| Wind | First test | Display only | Common window | Least headroom |
| --- | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 | 0.005339 |
| 0.02 | 0.001720 | 0 | 0 | 0.007236 |
| 0.05 | 0.008696 | 0 | 0 | 0.007265 |
| 0.10 | 0 | 0 | 0 | 0.003487 |
| 0.44 | 0.004560 | 0.000451 | 0 | 0.005357 |

On the traced row the maximum jump over the pan was 0.005775 in
the live view and 0.008665 and 0.024726 in the controls. The same
three shader mutations still failed at 0.32857, 0.27089 and 30 blank
rows on the first failing pose. The planted jump failed at 0.00915
in the middle and 0.00919 split across a pixel boundary while the
tracked centre changed columns. A three-column displacement failed
the window check. No row was skipped.

The native rerun of all six `forest::twig_light` tests on the joined
branch passed in 54.85 seconds. That includes the three scheduled pans
(0, 0.10 and 0.44). The two exploratory winds use the captured bands
above. The generation limit, shader size, validation and CPU stroke
checks passed as well.

### Coverage after the first review

The physical draws still remove only the stroke minimum. They share
the live material and lighting. Keep both jitter patterns, the five
pixels, the display resolve and all limits. Require positive integrated
loss on every expected row of each draw, even if all three agree.
Before the assertion a completely blank band and a band missing the
same row in every draw both passed. Now the check finds three and one
blank rows respectively. The two planted jumps still fail at 0.00915
and 0.00919.

Worst absolute difference in row loss from the two controls' mean.
The bound is their greatest disagreement plus 0.036. A single blank
row also fails. Before the fix the first failure stopped each case.

| Case | Before | After | Bound after |
| --- | ---: | ---: | ---: |
| Taper through minimum, Studio | 0.2032 | 0.0455 | 0.0676 |
| Same, forest | — | 0.0449 | 0.0656 |
| Dead shoot, Studio | 0.2744 | 0.0107 | 0.0515 |
| Same, forest | — | 0.0096 | 0.0531 |
| One shoot shared between levels at 13 pixels | 0.1093 | 0.0219 | 0.0680 |

The taper retains the strip coordinate at its full-width end. During
a handoff each part carries its place across the whole stroke. Dead
wood initially had two blank rows. Returning the coverage from the
full bark path alone left ten. The large material radius made a point
on that unresolved surface stand for its whole round, even in the
control. Use physical radius for resolving sides and material radius
for bark age. All five draws above now have zero blanks. Two floats
pass from vertex to fragment. Vertex sizes and allocations are unchanged.

All 11 focused tests and the four-sample composite test passed. The
three scheduled pans at 0, 0.10 and 0.44 gave zero excess jump on
the corrected shader. Generation, shader validation, size and the
stroke comparison against the CPU also passed.

The opening and end at 2560 × 1440 held the same appearance, including
the hanging spray in front of the sun. Respectively 0.018% and 0.039%
of pixels changed by more than ten codes in any channel. Both poses
repeated exactly. On the same moving spray as above the mean bias
became −0.758% in still air and −0.717% in wind. Flicker was 5.579
and 6.095. Discarded one calm run whose repeat reused the reference
geometry. After refreshing the geometry on each switch the live
pixels repeated exactly at all 32 poses.

### Known gap from the second review, contracts S3

The two levels need not keep the same shoots. In `Shoots::kept` the
longest shoot and its ancestors survive in each box. Two finer boxes
can have separate shoots where the larger box keeps only one. At the
midpoint a shoot present only at the finer level has half the drawn
width. The correction above gives it coordinates across a whole shoot
as if the other half were there. For a stroke fully inside one pixel
with two hits and physical width 0.2 pixels, the calculation credits
0.2 instead of 0.1.

**Reproduction on ae2bcfbac.** Use the existing Mid handoff fixture
in `twig_light/transitions.rs`. After setting the trunk foot to 4.6,
copy run 1 and its three points into run 2 starting at point 5.
Add 0.066 m to their x coordinates and 0, 0.001 and 0.002 m to y.
Keep the band on run 1. The 0.043967 m boxes kept both shoots.
The 0.087934 m boxes kept only run 2. At 13 pixels per larger box
the shorter shoot had no blanks but failed the unchanged physical
test. Worst row error 0.1058, permitted 0.0211 + 0.036 = 0.0571.
This separate diagnostic leaves the paired regression intact.

**Visible share.** Replay the same 16 creek poses in each wind.
For each drawn strip in a transition, look for its packed endpoints
and limb in the adjoining level of the same tree. Count even a
differently simplified segment as unmatched. This overestimates
shoots missing altogether. Label ribbons, transitioning ribbons and
unmatched ones separately in a diagnostic draw. Retain depth, the
four sample hits and the composite's coverage weights. Sum the
resolved labels in linear light. Counts below are mean pixel areas
at 2560 × 1440, including the transitions that need no widening.

| Air | All ribbons | In transition | Unmatched | Share of transition | Share of all |
| --- | ---: | ---: | ---: | ---: | ---: |
| Still | 103,318 | 757 | 389 | 51.42% | 0.377% |
| Wind | 104,368 | 770 | 415 | 53.91% | 0.398% |

**Matched motion.** Use the original live and physical draws,
not the diagnostic colours. For each draw take the largest absolute
step in mean display brightness of the 320 × 326 spray. The excess
over its physical reference fell from 0.0642 to 0.0426 codes in still
air and from 0.1073 to 0.0270 in wind. These are whole-crop display
steps, separate from the zero-excess linear row test on isolated shoots.
Brightness bias was −0.758% and −0.717%. Flicker fell from 8.302 and
9.383 to 5.579 and 6.095.

No unmatched coverage reached this crop in still air. In wind one
sample reached (1209, 623) at the last pose. Even replacing that
entire pixel by the opposite display extreme could change the mean
by only 255 / 104320 = 0.00245 codes. The last step was 0.2273,
well below the 0.6473 maximum ending at pose 11 (counting from zero).
Thus the one sample in this replay could add zero to that maximum.

A second wind replay counted only widened wood for which the
composite found a background and applied the weight. Of 35,546
pixel equivalents, 200 were in transition and 99.8 unmatched.
None of those unmatched weights reached even the larger 960 × 720
crop. The labels describe replays of the same poses, not a pixel
identity claim across launches. The wind replay's live spray differed
by 0.12 to 0.15 codes per channel on average from the earlier launch.
The brightness and motion figures above use only the original pairs
within one wind state. The diagnostic colours do not enter them.

On 29 Dec 2026 the host chose to leave this known error if the creek
held its brightness and motion limits. It did. Decline S3 and keep
the composite unchanged. A different stand can expose the error,
as the isolated draw did. No change to the row windows or limits.

## Continuity on the joined forest

On 29 December 2026 the 120-step eight-tree approach failed at
760494c7d. A repeat logged each tree's tier, prefix, promotion and
wind blend, the eviction count and the two pictures at the largest
mean absolute luma change. All limits and camera samples stayed fixed.

| Revision | Mean | p95 | Maximum | Largest share over 20 codes | Evictions |
| --- | ---: | ---: | ---: | ---: | ---: |
| 68e5661f4 | 2.9270 | 11.1722 | 15.3944 | 0.24531 | 3 |
| 49ad5fff0 | 2.9270 | 11.1722 | 15.3944 | 0.24531 | 3 |
| 760494c7d | 3.2318 | 13.0289 | 17.4902 | 0.25613 | 3 |
| Single sky weight | 2.8546 | 10.8744 | 15.0413 | 0.24118 | 3 |

The largest change came from frames 112 to 113 (counting from zero).
The camera advanced 1.34 m. No tree changed tier and the eviction
count held at two. Norway spruce 104 on the right was already fully
promoted in both pictures. Its wind blend moved from 0.54 to 0.56.
The rightmost 101 of 320 columns contributed 11.028 of the 15.394
codes without the light change and 12.635 of 17.490 with it. That
region accounts for 77% of the increase. The dark needles moved across
bright sky and ground. The test measures that contrast as well as pops.

The distant comparisons also failed on brightness. For example the
spruce at 50 m covered 1.009 times the reference area on both heads.
All three species passed on 49ad5fff0. The 117-second turn ended during
the pine draw, which completed on its own turn.

The first correction confined sky access to open diffuse and reflected
light. It left the separate ground and neighbour terms alone, but the
diffuse cube itself still contained both sky and ground.
The approach passed at 2.8989 mean, 11.1248 p95, 15.2850 maximum,
0.24260 maximum share and three evictions. Beech passed at 1.08
(100 m ahead near ×2) and pine at 0.89 (50 m ahead far ×2).
Spruce at 50 m ahead far ×2 still failed at 0.74593 against the full
tree and 0.78188 against the enlarged view. At least one must reach
0.80. Physical width alone with the old leaf light passed at 0.76 and
0.80 respectively. Replacing the previous ambient and specular
weights still left the diffuse sky multiplied by exposure and the
enlarged-view ratio at 0.79076.

In both Studio and the forest the open diffuse cube then took one
coloured weight in place of the previous grey overhead and ambient
factors. It keeps the material's own darkening and Studio's lobe
shade. The existing reflection, transmission, ground and neighbour
terms keep their own paths. Geometric crowns with no recorded sky
and flowers use the original light. This touches no geometry.

All four tests passed on the correction. Selected brightness ratios
below are to the full tree, with the enlarged reference after the slash
where the full tree missed the limit. Either may satisfy the test.
The sun is ahead in these views.

| Species, distance and draw | 49ad5fff0 | 760494c7d | Single sky weight |
| --- | ---: | ---: | ---: |
| European beech 100 m near ×2 | 1.08 | 1.11 / 1.26 | 1.07 |
| Norway spruce 50 m near ×1 | 0.83 | 0.70 / 0.66 | 0.79 / 0.83 |
| Norway spruce 50 m far ×2 | 0.80 | 0.66 / 0.62 | 0.77 / 0.81 |
| Scots pine 50 m far ×2 | 0.93 | 0.80 / 0.82 | 0.90 |

The spruce still differs from the full tree. Its pass depends on the
independently enlarged view. The approach limit remains 15.6630.
The generation guard, shader validation and compile size checks passed.

The two 2560 × 1440 creek views compare the matched-walk head
e7e465b9f with the corrected light on top of 760494c7d. Both use
the plain leaves. At the opening, the left crop rose from 54.1 to
63.1. At the end the beech rose from 75.4 to 83.8, its fifth
percentile from 32.8 to 39.7. Neither beech crop at the end had a
pixel below 8. On the right 0.098% were below 8 in both end views.
There is no new hole in the opposite crown, but the shadow above its
fork looks flatter. These pictures and the timings precede the next
join with master. The timing also predates the sky correction.

The four results repeated after joining master at f92a45908
(forked shoots and the complete outline of lobed leaves). On
e451b2e44 the approach had the same mean, p95, maximum and evictions.
The initial join failed to compile where the forest floor followed
the former margin API. The stack now uses the full outline there.
The litter thickness and falloff test passed. The selection vocabulary
test failed on a comment about local mass. It passed after rewording
the comment, with the same test and shader calculations.

### The opening below and beside a leaf

A leaf's recorded sky averages nine or thirteen upward rays. The
mature density grid stays on the CPU. Both draws know the resting
position and crown ellipsoid. Measure how far the ray to the ground
and each of four horizontal rays must go inside that ellipsoid.
The material sets the loss per crown radius. A second trial uses the
leaf's recorded opening as a local estimate of how much low sky and
nearby foliage the surrounding spray screens. Apply that extra factor
to the sides only. The two trials keep direct light, transmitted sun,
sky, reflection and the material settings fixed.

The browser trials used the same packed stand as the sky correction,
before the join. The control repeated byte for byte at both poses.
The two image columns give the fifth percentile and mean of display luma.

| Light | Opening, left bank | End, opposite beech | Approach maximum | Spruce 50 m far ×2 |
| --- | ---: | ---: | ---: | ---: |
| Earlier shade | 33.86 / 54.12 | 32.80 / 75.39 | 17.4902 | 0.66 / 0.62 |
| Single sky weight | 35.44 / 63.15 | 39.72 / 83.84 | 15.0413 | 0.77 / 0.81 |
| Chords | 35.37 / 59.25 | 38.76 / 79.83 | 16.1229 | 0.73 / 0.75 |
| Chords and local side opening | 35.14 / 57.02 | 37.38 / 77.72 | 16.7842 | 0.68 / 0.69 |

The last two columns are separate drawing tests. Spruce is the ratio
to the full and enlarged references with the sun ahead. The earlier
shade used 760494c7d. The other three runs used the joined stand on
e451b2e44. Both directional trials stored two five-bit shares in
spare bits in the leaf record. Both passed the distant beech test.
Both failed the approach (maximum below 15.6630 required) and the
spruce (one ratio at least 0.80 required). The pine with the sun
behind at 50 m far ×2 also failed both trials at 0.894 / 0.874
and 0.887 / 0.861 respectively. No limit moved.

**Known gap, 29 December 2026.** The host preferred the chord picture
at the opening. It left the boughs readable beneath lit sprays. The
local side term did not help enough to keep. Neither trial held the
distance and motion limits. Keep the single sky weight. It leaves
shallower hollows above the fork across the river. The remaining
question is how to measure the leaves around a point consistently for
individual leaves and groups. The host deferred that work until after
the page ships. Neither directional trial is in the renderer.

### Separating ground in the diffuse cube (S4)

On 29f1a6cde the diffuse cube still passed its ground return through
the new sky weight. The downward leaf probe fixes ground RGB at
(0.3, 0.2, 0.1) and overhead at 0.5. At sky openings zero and one
the green channel after the original exposure and ambient should be
0.048 and 0.100. Applying the weight to the whole cube gave 0.030
and 0.200. The upward control must still respond to the opening.

With the sun at 13° elevation and 202° azimuth, subtracting a bake
with ground green zero from one with the default ground isolated its
contribution in all 384 diffuse texels. Divide by ground green radiance
(0.101425) and compare to (1 − normal.y) / 2 at each texel centre.
The absolute error in that fraction was 0.00579 mean, 0.01131 at p95
and 0.01370 worst. This includes the first rough level, finite taps,
cutoff and half precision. It measures texel centres, before filtering.

Studio and the forest now share the bake's ground radiance calculation.
Only the positive remainder of the diffuse cube takes the change in
sky weight. The whole result still passes through the original exposure
and ambient in `leaf_open_light`. There is no extra sample or pass.

The leaf probe now passes both openings. The generation guard, compile
size and shader validation passed. All four drawing checks passed with
the same thresholds. Approach mean 2.8574, p95 10.8879, maximum 15.0501
(limit 15.6630), maximum share 0.24132, three evictions. Beech 100 m
ahead near ×2 scored 1.07 and pine 50 m ahead far ×2 scored 0.90.
Spruce 50 m ahead near ×1 was 0.79 / 0.83 and far ×2 was 0.77 / 0.81.
Both still need the enlarged reference to reach 0.80.

At the end of the creek the opposite beech (250, 100, 705 × 576)
measured 39.72 at the fifth percentile and 83.73 mean on the display
scale. No pixel there fell below 8. The pale shapes in the shaft and
above the fork are still visible.

## Cost

### Matched walks after the ground correction, 29 December 2026

A is 774ddfa54 and B is c5c9ec752. The later 84b978574 changed only
a comment. Each pass used a fresh headless browser, the same packed
stand, four samples and the same 2560 × 1440 path. The page moved
for six seconds. GPU timestamps covered a separate replay of 180 poses.
All four passes began with fewer than 12 busy threads over two seconds.

| Measurement | A1 | B1 | A2 | B2 |
| --- | ---: | ---: | ---: | ---: |
| Busy threads at start | 6 | 4 | 5 | 7 |
| Peak one-minute system load | 16.97 | 13.73 | 5.12 | 4.19 |
| Page median / p95 (ms) | 16.7 / 16.8 | 16.7 / 16.8 | 16.7 / 16.7 | 16.7 / 16.7 |
| Page intervals over 20 ms, of 361 | 1 (0.28%) | 6 (1.66%) | 3 (0.83%) | 2 (0.55%) |
| GPU median / p95 (ms) | 15.210 / 17.880 | 15.539 / 16.279 | 15.193 / 16.021 | 15.380 / 16.011 |
| Renderer peak (MB) | 1651.45 | 1651.16 | 1448.32 | 1453.35 |
| Driver peak before walk (MB) | 2129.57 | 2097.79 | 2362.81 | 2308.29 |
| Driver walk peak (MB) | 2089.07 | 2133.31 | 2050.99 | 1898.49 |
| Driver at rest, median (MB) | 2089.07 | 2087.37 | 1893.25 | 1898.49 |

GPU medians rose 0.329 and 0.187 ms. Both pairs meet the speed
targets. The browser GPU process exceeded 1500 decimal MB on every
pass. The driver samples every 50 ms. Three peaks preceded the walk,
but B1 peaked during it. Renderer peaks changed by −0.29 and +5.03 MB,
much less than the difference between the two runs of either version.
The shared shaders added no buffers or textures.

### Earlier matched walks on 29 December 2026

Both walks with the new light met the 16.7 ms page median and 5% limit
above 20 ms. The median GPU cost rose by 0.368 and 0.307 ms in the two
pairs, about 0.34 ms on average. We saw no increase in renderer memory
or repeatable increase in driver memory. The separate 1.5 GB target for
the whole forest remains open when counting the browser's driver usage.

The host ran A B A B on the RTX 3080. A used 68e5661f4 and B used
e7e465b9f. Both already included #533. Each launch loaded the same
153 packed trees in the same order and added 34 ferns. Headless WebGPU
drew four samples at native 2560 × 1440 in still air. The page intervals
cover a six-second walk. GPU timestamps cover the first through last
pass at 180 evenly spaced poses on a separate traversal in the same
launch. All four runs finished with no close trees waiting to load.

| Measurement | A1 | B1 | A2 | B2 |
| --- | ---: | ---: | ---: | ---: |
| System load at start / highest | 13.45 / 13.45 | 10.03 / 10.06 | 8.96 / 10.35 | 15.46 / 20.44 |
| Page median / p95 (ms) | 16.700 / 16.800 | 16.700 / 16.800 | 16.700 / 16.700 | 16.700 / 16.800 |
| Page above 20 ms | 2/361 (0.55%) | 2/361 (0.55%) | 1/361 (0.28%) | 16/359 (4.46%) |
| GPU median / p95 (ms) | 15.149 / 15.900 | 15.517 / 16.236 | 15.310 / 16.171 | 15.617 / 18.427 |
| GPU above 20 ms | 0/180 | 0/180 | 0/180 | 0/180 |
| Composite median (ms) | 0.434 | 0.462 | 0.439 | 0.461 |
| Renderer walk peak and rest (MB) | 1450.54 | 1445.29 | 1453.25 | 1447.94 |
| Driver peak before walk (MB) | 2288.10 | 2222.70 | 2209.53 | 2166.73 |
| Driver walk peak (MB) | 1954.79 | 1888.14 | 1946.53 | 1954.26 |
| Driver at rest, median (MB) | 1891.28 | 1888.14 | 1895.41 | 1885.25 |

The driver figures sample the browser GPU process every 50 ms in
decimal MB. All four maxima occurred during preparation after loading
the stand, 8.49–9.72 s from page start. The walks began at 17.77–24.65 s.
The earlier 2432 MB peak did not recur. B2 includes other work raising
system load to 20.44. Keep its slower intervals in the result. The
different loads prevent isolating the lighting cost from that tail.
These times precede the later join with #539.

### Earlier checks under load

One paired moving creek walk at 2560 × 1440, four samples,
one lock hold. System load 21.3 → 19.0 → 14.8. Same headless browser.

| Measurement | Base | Changed |
| --- | ---: | ---: |
| Page median / p95 (ms) | 16.7 / 16.7 | 16.7 / 16.8 |
| Over 20 ms | 3/361 | 5/361 |
| Card median / p95 (ms) | 16.352 / 17.174 | 16.311 / 16.988 |
| Over 20 ms | 0/180 | 0/180 |
| Composite median (ms) | 0.434 | 0.458 |
| Renderer at rest (MB) | 1455.3 | 1450.1 |
| Driver at startup / rest (MB) | 2046.7 / 1897.0 | 2383.7 / 1898.7 |

The code adds no resources or bytes to either vertex format. The
driver's higher transient peak prompted the matched walks above.

The short repeat after the coverage fixes missed the timing targets.
At system load 71.75 → 83.25 the page took 16.6 ms median and 66.615 ms
at p95, with 102 of 298 intervals over 20 ms (34.23%). The card took
16.941 and 19.444 ms, with 6 of 180 frames over 20 ms (3.33%). The
composite took 0.459 ms median. The driver reported 2432.0 MB at peak
and 1961.5 MB at rest. Renderer allocations reached 1596.9 MB. These
figures come from a separate launch at a much higher system load.

## Other live views

Headless WebGPU. Orbiting the beech in Studio changed the image and
kept the page responsive. In the growing valley at 390 × 844 the eight
trees grew over 391 steps and four close meshes arrived. Moving the
camera brought in a fifth. Playback survived a resize to 375 × 812.
Neither page reported a browser error. This checks streaming and
interaction on a small stand. It does not time the full valley.
