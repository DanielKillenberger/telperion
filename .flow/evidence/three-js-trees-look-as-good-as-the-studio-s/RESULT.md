# Result

The work lands in three pull requests, agreed with the host on 23 Dec 2026: colour and light (A), baked bark and leaf patterns (B), bark marks close up (C). This file grows with them.

## R1: what a person sees first

From the pairs before (columns 1 and 2 of the sheets), in order:

1. No light comes through leaves: against the sun, crowns were nearly black where the Studio's glow.
2. One bark colour from root to twig: a pine's old trunk was orange, a birch's twigs were white.
3. The crown's inside was as bright as its outside, wood most of all.
4. Bark is smooth where the Studio's has plates, furrows and peeling.
5. Leaves have no pattern: no veins, no mottle.
6. Bark marks, seen only within a few metres.

A covers 1 to 3 and the coloured eye of petals, B covers 4 and 5, C covers 6.

## A: colour and light

Same tree (seed 42), camera, sun, sky and exposure. Each group of three is the Studio, three.js before, three.js now. The rows are oak, birch, Scots pine, cherry in bloom, spruce.

- `a-whole-and-leaves.jpg` and `a-backlit-and-bark.jpg`: three.js's own `AgXToneMapping`.
- `a-studio-tone.jpg`: before and now under the Studio's tone curve, which shows what the tone mapping alone changes. three.js's AgX takes more colour out than the Studio's.

What still differs: patterns (B, C), a flower's stalk, which three.js does not draw, and the finest twigs of a whole tree, which the Studio widens to a pixel and three.js drops.

### Cost

Median of 15 frames at 1200 by 1200 on an RTX 3080, ms a frame for whole / leaves / backlit / bark, shadow map not redrawn:

| Tree | WebGL before | WebGL now |
|---|---|---|
| Oak | not measured / 1.5 / 5.6 / 1.9 | 1.5 / 1.3 / 1.3 / 0.5 |
| Birch | 14.0 / 2.5 / 2.4 / 2.1 | 2.5 / 2.1 / 1.8 / 1.6 |
| Scots pine | 12.8 / 7.4 / 9.7 / 6.6 | 14.1 / 8.1 / 11.1 / 6.3 |
| Cherry | 17.1 / 12.7 / 13.4 / 8.9 | 18.4 / 14.3 / 15.4 / 10.6 |
| Spruce | 24.9 / 12.7 / 12.8 / 11.4 | 28.0 / 13.3 / 15.3 / 11.3 |

The same view scatters by 1 to 5 ms between runs, the first view of a tree most: the pine's whole view took 17.3 and 11.9 ms in earlier runs, and the birch's 14 ms before was a cold start. The added light costs up to about 3 ms on these trees, most on the spruce, against the sun and as a whole.
WebGPU now: cherry 28.4 / 25.7 / 27.0 / 21.8, spruce 46.2 / 31.1 / 33.6 / 30.1; the spruce took 45.5 / 32.9 / 34.1 / 34.2 before. Only these two, the heaviest, were timed on a quiet machine.

At a phone's 1170 by 2532 pixels, on a processor slowed six times but the same graphics card, one run each, whole / leaves / backlit / bark: oak 11.7 / 3.3 / 8.9 / 1.9 ms before and 11.5 / 5.5 / 9.1 / 5.3 now, birch 15.6 / 6.2 / 10.3 / 5.9 before and 13.7 / 14.4 / 11.7 / 8.9 now. These runs scatter by several milliseconds. They show that the processor's share stays under about 6 ms; they say nothing about a phone's graphics chip, which nobody has measured.

### Checks

- WebGPU against WebGL, mean difference: at most 0.013 of the range (spruce, cherry), 0.005 (oak).
- One merged mesh against the tree it was merged from: 0.5 of 255. Mean colour eight times further away: within 5% in each channel; with a quarter of the leaves at twice their size, within 3% (`tests/browser/three-light.mjs`, in CI).
- The gate on this machine stays red on known failures, so it never closed in one run. What ran, by part: the full gate at c1e92d94e passed 1,568 of 1,578; at bdabab225 the 13 tests that had failed in earlier runs ran again and 8 passed. The render and materials crates then ran whole at bdabab225, one test at a time: 600 of 604 pass. The four that fail are `lobe_shade`, `petal_white`, `prefix_lod` and `thinning`; the commit this branch last merged (705bbb494) fails the same four with the same readings. `concurrent_request` hung in graphics driver 620.85.02 there; it passes at b7c8a6e5e, which has master's repair (#337). CI ran the core crate's suites at 028e6e81c, and that crate has not changed since.
- The Studio's own stills after its shaders moved into the shared source: 12 stills of oak, pine and birch, no difference (largest mean 7e-10).

## B: bark and leaves up close

Same trees, cameras and light as in A. The rows are spruce, oak, Scots pine, birch, cherry in bloom.

- `b-bark.jpg`: the Studio, three.js after A, three.js now, the last two under three.js's own `AgXToneMapping`.
- `b-leaves.jpg`: the Studio, three.js now under the Studio's tone curve, three.js now under `AgXToneMapping`.

What still differs, by what a person sees first:

1. three.js's AgX takes more colour out than the Studio's tone curve. Under the same curve the leaves match.
2. Birch and cherry bark do not peel, and pores are missing (C).
3. Flower stalks and cups are missing (C).
4. A trunk's outline against the sky stays straight where the Studio's follows the bark's relief, and a fork shows the seam where one limb enters the other (`b-fork-seam.jpg`, the cherry's fork, the Studio left, three.js right). Both are the mesh's, not the material's.
5. The bark's finest grain is softer: 512 texels against the Studio's 1,024.

### Cost

Median of 15 frames at 1200 by 1200 on an RTX 3080, ms a frame for whole / leaves / backlit / bark, shadow map not redrawn:

| Tree | WebGL after A | WebGL now | WebGPU now |
|---|---|---|---|
| Oak | 1.5 / 1.3 / 1.3 / 0.5 | 13.1 / 2.4 / 2.4 / 0.9 | 14.1 / 11.4 / 8.5 / 4.3 |
| Birch | 2.5 / 2.1 / 1.8 / 1.6 | 3.7 / 3.9 / 5.1 / 1.8 | 24.3 / 5.8 / 3.8 / 3.8 |
| Scots pine | 14.1 / 8.1 / 11.1 / 6.3 | 13.9 / 10.5 / 12.9 / 8.6 | 27.0 / 21.8 / 25.8 / 19.6 |
| Cherry | 18.4 / 14.3 / 15.4 / 10.6 | 18.6 / 15.8 / 16.6 / 10.9 | 31.0 / 27.7 / 29.0 / 22.6 |
| Spruce | 28.0 / 13.3 / 15.3 / 11.3 | 28.4 / 16.5 / 19.7 / 11.7 | 50.4 / 37.4 / 43.2 / 31.3 |

The first view of a small tree is timed on a card that has not clocked up: the oak's whole view took 13 ms here, 4.5 to 14 ms in other runs. WebGPU after A was timed for two trees: cherry 28.4 / 25.7 / 27.0 / 21.8, spruce 46.2 / 31.1 / 33.6 / 30.1. The patterns cost about 1 to 4 ms a frame under WebGL and up to 10 ms under WebGPU, most on the spruce, whose needles overlap many deep.

At a phone's 1170 by 2532 pixels, on a processor slowed six times but the same graphics card, one run each, whole / leaves / backlit / bark, with the maps and with `maps: false`:

| Tree | With maps | Without |
|---|---|---|
| Oak | 5.3 / 5.4 / 11.0 / 10.1 | 4.5 / 3.3 / 3.2 / 2.6 |
| Birch | 10.3 / 7.0 / 13.8 / 15.0 | 10.4 / 11.9 / 16.9 / 4.2 |
| Cherry | 24.7 / 16.8 / 16.6 / 14.7 | 25.3 / 17.3 / 15.7 / 12.7 |

Bark that fills a phone's screen is the costliest pixel: 7 to 11 ms more on this card at these clocks. No real phone was measured. `maps: false` is the switch.

Baking takes 1.9 s for bark and 0.1 s for leaves at 512 texels, in a worker (Node, this machine); bark at 1,024 takes 7.3 s. Downloads: `three-bark.js` 107 KB, 40 KB compressed.

### Checks

- WebGPU against WebGL, mean difference: at most 0.015 of the range (Scots pine's needles close up), at most 0.004 on bark.
- The wood drawn as an instance that is turned, scaled and moved, against the same wood placed plainly (oak, four views): at most 0.00001 of the range under WebGL and WebGPU.
- One merged mesh, under the public `merged` material, against its tree: 0.6 of 255. Mean colour near, far and with fewer larger leaves: within 8% in every channel. Far away, with and without maps: within 3% (`tests/browser/three-light.mjs`, in CI).
- The same merged material on an unmerged tree under WebGPU: no error, at most 0.0004 of the range from the usual one (oak, cherry, pine).
- The Studio's own stills after its bark shader moved into the shared source: 12 stills of oak, pine and birch, no pixel differs from 4e5777318's. After the leaf formulas both sides read moved there too, all 20 stills of the five trees are unchanged, and so are three.js's 20.
- The needles of a spray took one hue together until the pictures showed a yellow spruce spray; each now has its own, as in the Studio.
- A consumer's own Vite build of `telperion/three` from `dist/` starts the worker and reaches `tree.ready` in 1.9 s; the call to `buildThreeTree` itself takes 16 ms.
- The live check ran in the headless hardware runner, because the MergeFoundry browser has no hardware graphics.
- At 0291a9233, on this machine: the render, materials, wasm, export and ffi crates without the four binaries below, one test at a time, 668 of 668. The gate itself stays red: `lobe_shade`, `petal_white`, `prefix_lod` and `thinning` fail on this card as they do on master, and `tests/gifts.test.ts` "refuses a concurrent design based on a stale revision" failed once under load and passed three times alone. This branch touches neither. The core crate's suites ran green in CI at b3dfb3137, and that crate has not changed since.

## C: bark marks and flower stalks

`c-bark.jpg` (birch, cherry, and a Scots pine given shedding rows, which no preset has) and `c-flowers.jpg` (cherry close, cherry, Laurelin): the Studio left, three.js right, from the same place under the same light, with the Studio's own tone curve.

- The pores, curled strips and shed patches stand where the Studio has them, mark for mark, on every bark compared.
- A flower's stalk, its cup and the rachis a cluster hangs from have the Studio's place, thickness and colour.
- Laurelin and Telperion glow in the Studio and stand in ordinary light here. Their inner wood is darker for it, most on Telperion. This is the largest difference left on these two trees.
- A merged tree's flowers have no stalks, and a stalk casts no shadow.

### Cost

Median of 15 frames at 1200 by 1200 on an RTX 3080, ms a frame for whole / leaves / backlit / bark:

| Tree | WebGL after B | WebGL now | WebGPU after B | WebGPU now |
|---|---|---|---|---|
| Birch | 3.7 / 3.9 / 5.1 / 1.8 | 3.8 / 4.4 / 3.5 / 1.9 | 24.3 / 5.8 / 3.8 / 3.8 | 7.1 / 6.2 / 5.9 / 4.1 |
| Cherry | 18.6 / 15.8 / 16.6 / 10.9 | 21.3 / 18.0 / 19.3 / 11.9 | 31.0 / 27.7 / 29.0 / 22.6 | 33.8 / 31.5 / 32.1 / 24.8 |

The cherry in full bloom, with the stalks and without them in turn, two runs each under WebGL: 20.2 and 20.7 against 18.5 and 18.5 whole, 18.4 and 18.8 against 16.3 and 16.7 close. The stalks of 131,335 flowers cost about 2 ms, in the vertex stage. The marks cost nothing that shows above the spread between runs.

Laurelin draws in 8.4 ms whole and Telperion in 6.8 ms under WebGL, 14.0 and 9.7 ms under WebGPU. No phone was measured.

Downloads, each fetched only for a tree that needs it: `three-marks.js` 31.5 KB, 9.9 KB compressed; `three-stalk.js` 10.1 KB, 3.9 KB compressed.

### Checks

- The Studio's own stills after its stalk shader moved into the shared source: 24 stills of seven trees, no pixel differs.
- Oak, pine and spruce, whose bark has no marks, against B: at most 0.00001 of the range.
- The live check ran in the headless hardware runner, because the MergeFoundry browser has no hardware graphics.
- Drawn before its maps and shaders have come and pictured after, against a tree first drawn once it is ready (cherry, birch, Laurelin): no pixel differs under WebGL or WebGPU.

### After taking in master (24 Dec 2026)

The five trees' 40 stills under WebGL and WebGPU are unchanged, pixel for pixel, from before #342 to #349 came in. On Laurelin and Telperion only the petals moved, by at most 0.11 % of the range on average: that is #342's rule, a petal returns its own colour. Their stalks keep a leaf's green light, as in the Studio, and did not move.
