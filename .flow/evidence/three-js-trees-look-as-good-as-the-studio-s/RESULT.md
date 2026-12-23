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
| Oak | not measured / 1.5 / 5.6 / 1.9 | 1.3 / 1.2 / 1.2 / 0.4 |
| Birch | 14.0 / 2.5 / 2.4 / 2.1 | 2.3 / 2.1 / 1.9 / 1.6 |
| Scots pine | 12.8 / 7.4 / 9.7 / 6.6 | 17.3 / 7.6 / 10.3 / 6.0 |
| Cherry | 17.1 / 12.7 / 13.4 / 8.9 | 16.6 / 14.2 / 15.1 / 10.7 |
| Spruce | 24.9 / 12.7 / 12.8 / 11.4 | 25.1 / 11.8 / 13.8 / 10.5 |

The first view of a tree is the noisiest: the pine's whole view took 11.9 ms in the next run, the birch's 14 ms before was a cold start. The added light costs at most about 2 ms on these trees, most on the cherry.
WebGPU now: cherry 29.1 / 26.1 / 27.7 / 22.5, spruce 45.2 / 31.5 / 33.4 / 30.8; the spruce took 45.5 / 32.9 / 34.1 / 34.2 before.

At a phone's 1170 by 2532 pixels, on a processor slowed six times but the same graphics card, one run each, whole / leaves / backlit / bark: oak 11.7 / 3.3 / 8.9 / 1.9 ms before and 11.5 / 5.5 / 9.1 / 5.3 now, birch 15.6 / 6.2 / 10.3 / 5.9 before and 13.7 / 14.4 / 11.7 / 8.9 now. These runs scatter by several milliseconds. They show that the processor's share stays under about 6 ms; they say nothing about a phone's graphics chip, which nobody has measured.

### Checks

- WebGPU against WebGL, mean difference: at most 0.013 of the range (spruce, cherry), 0.005 (oak).
- One merged mesh against the tree it was merged from: 0.5 of 255. Mean colour eight times further away: within 5% in each channel; with a quarter of the leaves at twice their size, within 3% (`tests/browser/three-light.mjs`, in CI).
- The Studio's own stills after its shaders moved into the shared source: 12 stills of oak, pine and birch, no difference (largest mean 7e-10).
