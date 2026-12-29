# A cut leaf keeps its size under WebGPU

29 Dec 2026, RTX 3080, headless Chrome, trees of 40 years unless said. Shares of what the same tree shows drawn sharp. "Before" is the code of #509: read on master 58d7bea8c for the beech, the willow and the oak under WebGPU, and before its merge for the rest. The readings after are of ad8d5df13; what follows it are documents and comments.

## The cause (R1)

The smaller copies of the outline read back from the card (`copies.page.mjs`): `WebGPURenderer`'s own and ours agree to one level in 255 at every size, the oak's and the maple's. The maple's outline fills 50.2 % of its square and the cut is at one half. In the last copy, a single texel, three.js' rounding gives 127 of 255 and the mean of four gives 128. A leaf seen edge-on reads that texel: it is gone at 127 and there at 128.

One maple, its 0.8 m step under WebGPU, that one texel alone changed:

| Copies | Covers | Light, sun behind / ahead |
|---|---|---|
| three.js' | 94.1 % | 97.7 / 95.5 % |
| ours, last texel 127 | 94.1 % | 97.9 / 95.9 % |
| ours, last texel 128 | 97.0 % | 101.0 / 101.2 % |

The other cut leaves fill more: oak 62 %, birch 63 %, beech 69 %, willow 78 %. The spec's likely cause, thinner copies, was wrong.

## The maple under both renderers (R2)

Mean of ten trees (nine at 1.13 m), `three-steps`, the maple held to the plain bar (R3). Covered from the side / from above; light with the sun behind / ahead / above.

| Step | WebGPU before | WebGPU | WebGL |
|---|---|---|---|
| 2.26 m | 90.2 / 94.2; 93.0 / 83.0 / 95.9 | 98.9 / 96.1; 100.1 / 95.1 / 97.5 | 98.8 / 96.2; 100.2 / 94.6 / 97.7 |
| 1.6 m | 90.0 / 94.7; 95.5 / 85.6 / 95.6 | 98.5 / 96.2; 101.0 / 96.0 / 97.4 | 98.4 / 96.4; 100.9 / 95.5 / 97.6 |
| 1.13 m | 91.5 / 96.1; 97.9 / 88.1 / 96.3 | 98.3 / 97.3; 103.6 / 98.0 / 97.8 | 98.3 / 97.3; 103.3 / 97.6 / 98.0 |
| 0.8 m | 94.7 / –; 98.0 / 94.3 / – | 97.9 / –; 101.9 / 100.2 / – | 98.0 / –; 101.9 / 100.1 / – |
| 0.56 m | 95.1 / –; 99.5 / 96.5 / – | 97.7 / –; 102.8 / 101.8 / – | 97.7 / –; 100.8 / 101.5 / – |
| 0.4 m | 95.7 / –; 99.1 / 98.6 / – | 97.6 / –; 102.1 / 102.9 / – | 97.6 / –; 99.9 / 102.4 / – |

In software (SwiftShader, one maple of 12 years, 0.4 m step) the change moves nothing: 95.8 % under WebGPU before and after, 94.8 and 94.7 % under WebGL.

## The other cut leaves (R4)

The largest change of any figure at any step, in points:

| Tree | WebGPU | WebGL |
|---|---|---|
| oregon-white-oak | cover 0.1, light 0.2 | cover 0.1, light 0.1 |
| silver-birch | cover 0.1, light 0.2 | cover 0.2, light 0.1 |
| european-beech | cover 0.0, light 0.0 | cover 0.0, light 0.0 |
| weeping-willow | cover 0.0, light 0.1 | cover 0.0, light 0.0 |

The oak and the birch are ten trees each in every step; the beech and the willow one tree at 0.8 m from two sides. The willow's outline there is 2.6 pixels off where the bar is 2, before and after alike; it is not in the release check. The cherry's leaf is not cut.

## Near trees

15 years, whole and close up (`near.page.mjs`), pixels that differ by more than 8 of 255: maple 0.70 and 0.32 % under WebGPU, 0.05 and 0.05 % under WebGL; oak 0.02 and 0.02 %, 0.01 and 0.01 %. By eye they are the same.

## Cost

The copies take 2.2 ms for the first outline and 0.4 ms at the median, and 341 KB of memory for each outline.

## `aAlong`

A broad leaf is slightly folded, and 0.86 % of what it shows is its underside alone: four bytes a vertex for that. A step goes without them below 1 %. Of all steps together that is 351 of 4,760 KB for a birch of 25 years and 102 of 1,734 KB for an oak. The readings above are with it.
