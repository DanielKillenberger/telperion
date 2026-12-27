# What was measured, 27 December 2026

Pictures of the crown's middle at 1000 x 1100, 260 x 400 pixels of it. The reference is the same view at 4 x 4 the pixels, averaged in linear light. The step is the mean difference in brightness between neighbouring pixels, of 255. A pixel is very dark under 20 of 255. "Today" is the same build with the new rule switched off. Unless a line says otherwise, the pictures are the native Studio's, on master at 65de9ba90.

## The cause

| What was changed, on the live site's build | Step | Very dark |
|---|---|---|
| Nothing | 24.1 | 1.29 % |
| Screen occlusion off | 24.1 | 1.29 % |
| Sun's shadow off | 24.6 | 1.29 % |
| Needles one flat colour | 22.1 | 1.29 % |
| Wood painted magenta | - | 0.00 % |

The very dark pixels are wood. A shoot thinner than a pixel is a flat strip with the normals of its two sides at its edges, and a sample took the light of one point across it.

## Since when

| Build | Tree | Step, reference | Very dark, reference |
|---|---|---|---|
| Release 0.1.0, 22 September, the first | Norway spruce | 14.2, 7.0 | 38.5 %, 10.3 % |
| Release 0.1.4, 25 September | Norway spruce | 12.1, 7.3 | 29.0 %, 8.1 % |
| Site of 25 December | Dawn redwood | 25.8, - | 1.60 %, - |
| Live site, 27 December | Dawn redwood | 24.1, 9.5 | 1.29 %, 0.00 % |

The first release has the fault. With its wood painted magenta its very dark share falls from 38.5 % to 12.6 %. The fault did not grow since 25 December. The two releases were drawn on their own pages, so their numbers compare with their own reference only.

## Before and after

| Tree, view | Step today | New | Reference | Very dark today | New | Reference | Mean green against the reference, today | New |
|---|---|---|---|---|---|---|---|---|
| Dawn redwood, whole | 26.1 | 16.3 | 8.9 | 1.73 % | 0.04 % | 0.00 % | -9 % | -1 % |
| Dawn redwood, half the distance | 31.7 | 18.8 | 11.7 | 2.66 % | 0.41 % | 0.05 % | -22 % | -13 % |
| Norway spruce, whole | 18.6 | 17.4 | 12.5 | 1.84 % | 1.60 % | 0.62 % | 0 % | 0 % |
| Norway spruce, half | 18.8 | 17.3 | 12.2 | 2.69 % | 2.42 % | 0.96 % | -6 % | -6 % |
| Scots pine, whole | 11.7 | 11.1 | 7.3 | 0.34 % | 0.30 % | 0.06 % | -3 % | -2 % |
| Scots pine, half | 9.6 | 9.4 | 6.7 | 0.38 % | 0.37 % | 0.18 % | -1 % | -1 % |
| Oregon white oak, whole | 14.3 | 13.7 | 11.3 | 4.29 % | 4.18 % | 3.14 % | +4 % | +5 % |
| Oregon white oak, half | 10.4 | 10.1 | 9.5 | 8.17 % | 8.10 % | 7.55 % | +4 % | +4 % |

The mean is of linear green, each rule against its own reference. On the landing branch of #455, whose bark is new, the dawn redwood seen whole reads 25.8 today and 16.6 with the rule, 9.1 in the reference. Its mean there is 1.3 % off in red, 0.8 % in green and 2.3 % in blue; at half the distance 18 %, 12 % and 34 %, all too dark.

| Elsewhere, dawn redwood whole | Step today | New | Reference | Very dark today | New | Reference |
|---|---|---|---|---|---|---|
| Our forest, a tree near the camera | 28.5 | 22.3 | 12.8 | 6.4 % | 3.4 % | 0.4 % |
| Our forest, middle distance | 28.0 | 21.5 | 13.6 | 7.6 % | 4.8 % | 0.4 % |
| three.js, WebGLRenderer | 24.3 | 23.0 | 10.8 | - | 0.5 % | - |
| three.js, WebGPURenderer | 24.4 | 23.8 | 10.3 | - | 0.4 % | 0.1 % |

The forest rows are from the landing branch. The forest had a rule for thin shoots since #183, which still took the light of one point; it now asks the shared one. In three.js a shoot is not widened, so few of a crown's pixels are wood.

A shoot that leans into the view needs its course read apart from its cross-section, because the forest's strip has a raised middle. Without that a shoot leaning 45 degrees still read 0.85 to 1.54 of its middle row in the forest; with it, 0.71 to 1.29.

## In the browser

The Studio, the grove and the landscape were opened in a headless Chromium with WebGPU at 1280 x 900, and turned: no error, no failed request, 60 frames a second in the grove and 59 in the landscape. The chat's own browser has no WebGPU adapter.

## The camera turning

The mean change of a pixel from one picture to the next, of 255, over six pictures turned by about a tenth of a pixel at the crown's edge.

| Tree | Today | New | Reference |
|---|---|---|---|
| Dawn redwood | 11.0 | 6.3 | 3.1 |
| Norway spruce | 4.0 | 3.6 | 2.0 |

No frame reads another, so nothing can smear or ghost.

## What it costs

The vegetation pass on an RTX card at 1920 x 1080, the median of four rounds of 120 frames, today and new in turn.

| Tree, view | Today | New | |
|---|---|---|---|
| Dawn redwood, whole | 5.29 ms | 4.97 ms | -6 % |
| Dawn redwood, half the distance | 17.46 ms | 17.75 ms | +2 % |
| Dawn redwood, near | 41.29 ms | 40.16 ms | -3 % |
| Oregon white oak, whole | 1.80 ms | 1.79 ms | -1 % |
| Oregon white oak, half | 2.34 ms | 2.35 ms | 0 % |
| Oregon white oak, near | 3.09 ms | 3.14 ms | +2 % |

## What stays, and what was tried against it

With every needle and every shoot one flat colour the dawn redwood still reads 8.2, so four samples leave little below the bar of 11.2.

| On top of the new rule | Step, whole |
|---|---|
| Nothing | 16.3 |
| The sun averaged over the ways a needle can turn | 15.7 |
| The same, and what passes through a needle averaged over its two faces | 17.9 |
| Every needle one flat colour | 13.7 |
| One constant shadow on wood and needles | 13.3 |
| Shoots at their true width | 15.6 |

At half the distance the crown stays 13 % too dark because a shoot is widened to about a pixel, so that it does not break into beads (#225), and hides needles behind it. At true width its mean is 2 % from the reference's.
