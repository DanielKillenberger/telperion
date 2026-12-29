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
promotion, apply the share of the whole stroke to its parts. The signed
fraction uses seven bits and two tag bits of the normal, in the lane that
holds the root valley on a tube. A cut face still reads its own seven bits.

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

## Cost

Provisional. One paired moving creek walk at 2560 × 1440, four samples,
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
driver's higher transient peak needs a quiet repeat before a verdict.

## Other live views

Headless WebGPU. Orbiting the beech in Studio changed the image and
kept the page responsive. In the growing valley at 390 × 844 the eight
trees grew over 391 steps and four close meshes arrived. Moving the
camera brought in a fifth. Playback survived a resize to 375 × 812.
Neither page reported a browser error. This checks streaming and
interaction on a small stand. It does not time the full valley.
