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
