# R1: where the lit pass spends its time

Master `2b87f7229`, 1,000 unique trees, 2560x1440, RTX 3080, slow turn, wind 0.5, card alone. Each number is the median of 240 pictures, in ms on the card. Repeats of the same variant agree within about 1 %; variants with changed shaders within about 2 %, so a difference under 0.4 ms (above) or 0.9 ms (ground) proves nothing. Nothing is built: every "candidate" below is a measuring variant in scratch code (`raw/tools/measuring.patch`, not in git).

## The split

| | above | ground |
|---|---|---|
| **whole picture** | **19.78** | **35.60** |
| all passes but the lit one | 6.3 | 8.0 |
| lit pass | 13.49 | 27.58 |
| of it leaves | 10.87 | 24.68 |
| of it wood | 2.30 | 2.66 |
| of it sky and ground | 0.32 | 0.24 |
| whole picture, camera still | 17.79 | 33.25 |

| leaves | above | ground |
|---|---|---|
| geometry alone, no pixel shaded | 2.58 | 11.94 |
| the rest: pixels | 8.3 | 12.7 |
| triangles | 5.67 M | 34.19 M |
| near trees (16): all / geometry | 0.94 / 0.35 | 16.82 / 8.90 |
| mid trees: all / geometry | 3.07 / 0.52 | 7.40 / 2.63 |
| far trees: all / geometry | 7.01 / 1.72 | 1.09 / 0.41 |
| no wind: whole picture | 18.43 | 31.36 |
| no wind: leaf geometry | 2.06 | 9.37 |

| how often a pixel is shaded | above | ground |
|---|---|---|
| leaf pixels shaded | 16.9 M | 20.7 M |
| pixels covered by leaves | 1.95 M | 1.08 M |
| **shaded per covered pixel** | **8.7** | **19** |
| shaded pixels that are seen in the end | 4.73 M (28 %) | 2.6 M (12 %) |

| parts of the leaf's pixel shader, each left out alone: ms saved | above | ground |
|---|---|---|
| looking up which leaf, shoot and tree this is | 3.07 | 5.15 |
| relief (curl and normal) | 1.68 | 3.56 |
| sun shadow maps | 0.52 | 1.53 |
| screen occlusion | 0.49 | 0.89 |
| leaf textures (the cut-out) | 0.24 | 1.15 |
| light through the leaf | 0.17 | about 0 |
| sky map, haze | about 0 | about 0 |
| all shading together | 8.42 | 13.94 |

The parts overlap, so they do not add up to the last line.

**Why hidden leaves are shaded.** The leaf shader writes which of the pixel's four samples it covers, and depth with it. With that output the card does not reject hidden pixels before shading them. With it taken out as a test (300 trees, above), 3.04 M pixels were shaded instead of 5.18 M. This is also why drawing near leaves first gains nothing: bands at 4, 12 and 30 m made it slower, 20.5, 21.5 and 23.2 ms above.

## The savings

"Bound" is the whole picture. Measured means a variant that did the drawing; computed means arithmetic on the numbers above.

| saving | above | ground | how known | picture |
|---|---|---|---|---|
| today | 19.78 | 35.60 | measured | |
| **A. Each leaf prepared once.** A compute pass works out a drawn leaf's wind and looks; corners and pixels read one record | 16.99 | 28.26 | measured, without the compute pass (guess: 0.1 to 0.25) | expected the same within rounding, not checked |
| **B. Depth first.** Leaves draw their outline, then again, shading only what is seen | 17.3 to 17.6 | 36.8 to 38.0 | measured | expected the same, comparison queued |
| **A + B** | **15.31** | 29.85 | measured, same omission | expected the same, not checked |
| **A + B + C. Leaves hidden behind the first round's depth are left out of the second** | about 15.3 | about 23.5 | computed | expected the same if the test only drops what is certainly hidden |
| D. As C, and the first round starts from the leaves seen in the last picture | not worked out | about 18 | computed | expected the same only if newly seen leaves are drawn in the same picture |
| E. Wind fades out beyond 25 m | 19.29 | 32.19 | measured, alone | changes: far leaves stop moving |
| F. As E, and leaf pose too | 18.77 | 30.64 | measured, alone | changes |
| G. Finer conifer step | no change (measured) | not measured yet | open | changes |
| H. Drawing near leaves first | worse | not alone; with A 27.67 | measured | same |

C rests on a count in one picture: on the ground 27 % of the leaf triangles belong to a leaf that is seen at all, above 57 %. For the spruce shoots of 552 triangles on the ground it is 15 % (5,091 of 34,654 shoots), and they alone cost 6.1 ms.

Declined: a picture of leaf numbers that is shaded afterwards. WebGPU cannot multisample the 32-bit integer formats, the 64-bit one that can costs 118 MB at four samples, over R4, and the triangle's number is an optional feature.

## Still open

- **B against today, pixel by pixel,** with today drawn twice as the noise floor: queued, sharing the card.
- **G on the ground:** not measured. It joins the first long timed run after the choice, because alone it would hold the card longer for growing than for timing.

Neither decides the recommendation: G changes the picture, and a B that failed the comparison would have to be fixed before review anyway (R3).

## Recommendation

Build A + B, then C.

- **Above:** about 15.4 to 15.6 with the compute pass, under the 16.7 bar by about 1 ms.
- **Ground:** about 23.5 to 24 at best. The bar is not reached. What then holds it is the first round's geometry (about 9 ms), the other passes (8.0) and wood (2.7).
- **B needs C on the ground.** With A alone the ground is 28.3; B by itself puts 1.6 ms back.
- **Risk to the picture:** small. Both rounds must place each corner identically, or leaves flicker; one record read by both helps. C's test must err towards drawing.
- **Risk to memory:** a record of 64 bytes for the 0.98 M leaves drawn is about 63 MB, inside R4. That holds only if the buffer follows the number drawn; sized for the worst case, as today's list is, it could pass 0.1 GB.
- **D** is the next step if 23.5 is not enough. It is more machinery, so it is a decision of its own.
- **E, F and G** change the picture and are not needed for the bar above.

## What the timed runs cost the card

From the queue's log: eight runs held the card alone for 32.6 minutes. Growing the 1,000 trees and settling the first picture took about 1.6 minutes of each run above and 1.2 on the ground, worked out from runs with 1, 2, 11 and 40 variants, since the program does not time it. That is about 12 minutes, 36 %. A variant takes about 8 s above and 14 s on the ground, so growing was 12 to 24 % of the runs with 40 variants, a third to a half of those with 7 to 11, and over 80 % of those with one or two. The runs asked for 12 GB and used 3.3 at most.

# What A, B and C brought

Same wood, card, size and turn; card alone, one run of the new program and one of today's (base `2b87f7229`), 26 Dec 2026. Median of 240 pictures, each variant twice; the two agree within 0.3 ms.

| ms on the card | above | ground |
|---|---|---|
| today | 19.4 | 35.0 |
| A | 18.0 | 28.7 |
| **A + B** | **15.9** | **28.8** |
| A + B + C | 16.8 | 29.0 |

95 of 100 pictures of A + B from above take at most 16.1 ms. Card memory rises by 80 MB with all three.

**C does not pay.** Leaf triangles that its test leaves in the shading round, wind still:

| kept | above | ground | beech at 2 m | spruce at 2 m |
|---|---|---|---|---|
| as built | 99 % | 95 % | 90 % | 96 % |
| looking at every pixel pair | 99 % | 93 % | 85 % | 94 % |
| the same with bounds half as large, which could lose leaves | 98 % | 90 % | 74 % | 88 % |

R1 counted 27 % of the ground's leaf triangles in leaves that are seen at all. The computed 23.5 ms took it that the rest could be found. It cannot: a leaf is hidden by many others together, with gaps beside it, and a bound around the leaf shows through the gaps. The 552-triangle shoots, 18 of 37.6 million triangles on the ground, all stay.

The host left C out on 26 Dec 2026; A + B is what is built.

**D was not built either, from the same count.** Its first round would draw the leaves seen in the last picture. The others must then be tested against this picture's depth, with C's test, which keeps nearly all of them. It would save at most 7 % of one geometry round on the ground, about what the test costs.

Neither is worth another try as long as a leaf is tested by a bound around it. What would change that is a way to know, in the same picture and without drawing it, that a leaf's own outline is hidden.

**The picture.** Pixels of 3.7 million that differ by more than 8 of 255, wind still, camera moved 2 cm between pictures, seven views of three pictures; each variant repeats to the pixel:

| | most, any view | largest group of pixels |
|---|---|---|
| A + B against A | 314 | 2 (above) |
| C against A + B | 0 | |
| A + B + C against today | 5,408 (0.15 %) | 12 (A + B, ground) |

With wind, two small forests in step at 640x480: C against A + B 0 pixels, A + B against A at most 1.

# The heaviest shapes in one round

A second run on the same day, the card quiet for each timed stretch, each variant twice:

| ms on the card | above | ground |
|---|---|---|
| A + B | 15.5 | 28.3 |
| and shapes from 500 triangles on placed and shaded at once | 15.6 | **26.0** |
| the same from 140 on | 15.6 | 26.0 |
| the same from 60 on | 15.6 | 28.0 |
| A + B with the finer conifer step (G) | 15.5 | 28.5 |

Built, with the limit at 300: this wood has no shape between 144 and 552 triangles. With the limit at 500 the picture is the same as A + B's to the pixel in 20 of 21 pictures; in the other, A + B differs from itself by as much, because a tree was still arriving. G gains nothing on the ground either and is dropped.

**Before and after, whole picture:** from above 19.4 to 15.5 ms, the bar of 16.7 is met. On the ground 35.0 to 26.0 ms, the bar is not met. (The review then cost 0.2 to 0.3 ms: "As built, after review".)

**What holds the ground at 26.0:** the lit pass takes 20.1 ms, the shadow 2.3, the ground's surface and wood 2.0, choosing and recording leaves 1.5. In the lit pass it is the leaf geometry first. The spruce shoots of 552 triangles are 18.0 of the 37.6 million leaf triangles, and shapes of 64 and 70 triangles another 11.6 million. The 16 near trees carried 8.9 of the 11.9 ms of leaf geometry before this work.

**What to measure next for the ground.** First, how large the triangles of the 552-triangle shoots are on the screen, by distance: if most cover less than a pixel, a coarser shape nearer to the eye looks the same, and that is a question of the detail factor's rule for shoots, not of the renderer. Second, the lit pass with those shoots at 144 triangles, as an upper bound, since they are half of all leaf triangles. Third, how much of the 20.1 ms is still shading hidden parts of near shoots, now that they are shaded at once: the same picture with one flat colour for them says it. If the bound of the second is under 5 ms, no change of shape alone reaches 16.7, and the other passes (5.9 ms) have to give as well.

# As built, after review

The review found that equal depth does not say whose a sample is: where two leaves are equally near, the shading round coloured samples that a leaf's own cutout had given up. The round now keeps the cutout, and every level is drawn in its old order. A third run, the card quiet for each timed stretch, each variant twice, the second time in brackets:

| ms on the card | above | ground |
|---|---|---|
| before the review | 16.1 (16.3) | 26.7 (26.9) |
| with each leaf's own cutout | 16.3 (16.5) | 26.8 (27.0) |
| **and in the old order, as built** | **16.3 (16.5)** | **27.0 (27.1)** |

The fix costs 0.2 ms above and 0.2 to 0.3 on the ground. Every pass of this run, the shadow and the choosing of leaves too, was slower than in the run before (shadow 1.9 against 1.7 ms), so its figures compare with each other, not with the tables above.

**Today and as built in one job** (today, built, today; other jobs paused for each timed stretch but still holding card memory, and the desktop drawing meanwhile; four of today's stretches, which the queue called disturbed, are left out):

| ms on the card | above | ground |
|---|---|---|
| today (base `2b87f7229`) | 19.6 | 35.5 to 36.3 |
| **as built** | **16.6 to 16.7** | **28.1 to 28.7** |

So the picture from above is under 16.7 ms by 0.2 to 0.4 ms on a calm card and only just on a busy one; 95 of 100 pictures took at most 16.8 ms calm and 17.7 busy. The saving is 3 to 4 ms above and 7 to 9 on the ground, whichever run one takes.

**The picture:** wind still, the same 21 pictures at 2560x1440. As built, two rounds equal one round to the pixel in all of them, where up to 314 pixels differed before; the beech's first picture differs from itself by 27, because a tree was still arriving, and by the same 27 here. Against today at most 5,131 of 3.7 million pixels (0.14 %) differ by more than 8 of 255.

**Memory:** the records take 70.6 MB in this wood, at 68 bytes a leaf. They are kept to 95 MB, some 1.4 million leaves; leaves past that are worked out where they are drawn, as all were before.
