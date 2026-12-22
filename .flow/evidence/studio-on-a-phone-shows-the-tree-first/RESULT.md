# Result: Studio on a phone shows the tree first

Measured on 22 Dec 2026 in headless Chrome with the tree drawn on an RTX 3080, emulating a phone (touch, three device pixels to a CSS pixel). The chat's browser has no WebGPU here. "Covered" is the share of the screen where a finger would meet a control instead of the tree; "frame" is the height left between the top row and the bottom bar.

| Screen, resting | Covered before | after | Frame before | after |
|---|---|---|---|---|
| 390 x 844 | 62.4 % | 15.6 % | 32.5 % | 79.9 % |
| 375 x 812 | 64.5 % | 16.4 % | 29.8 % | 79.1 % |
| 320 x 568 | 81.6 % | 23.8 % | 22.9 % | 70.1 % |
| 844 x 390, on its side | 44.5 % | 16.9 % | not measured | 69.7 % |
| Blend, 390 x 844 | 30.4 % | 14.3 % | 80.7 % | 80.9 % |
| Two Trees, 390 x 844 | 32 % | 18.2 % | 63.6 % | 77.5 % |

Hidden, one button remains and covers 1.2 %. With a notch of 47 px and a home bar of 34 px the frame at 390 x 844 is 72.4 %.

Pictures looked at by eye: [before and after](before-after.jpg), [every sheet at 390](sheets-390.jpg), [every sheet at 375](sheets-375.jpg), [320 px, on its side, and a tablet](small-and-side.jpg), [desktop before and after](desktop.jpg).

The desktop at 1280 x 900 is the same picture as before: with the panel hidden no pixel differs by more than 3 %, and with it open, in Blend and in Two Trees, under 0.1 % of them do, all in thumbnails still loading, the build time in the header, drifting petals and the light cycle's clock. `tests/browser/studio-growth.mjs` passes there.

`node tests/browser/studio-phone.mjs` repeats the measurement and checks each sheet at these four sizes and at 667 x 375 and 320 x 480 (`docs/gpu-tests.md`). It passes at all of them, with every folded section of the editing panel open; with the tree drawn it passes at the first five.

## Where everything went

Taps from the resting view.

| Function on a phone before | Now | Taps |
|---|---|---|
| Age slider and number | the bottom bar | 0 |
| One year back or on, 10 / 40 / 80 / 150 / 250 years | Grow | 2 |
| Grow from here and Pause, Grow In, Play Year | Grow | 2 |
| Seed, Reroll | Grow | 2 |
| Daylight, Overcast, Backlight, Low sun | Light | 2 |
| Wind | Motion | 2 |
| Orbit, Push branches | Motion | 2 |
| Whole, Bare, Leaf, Reframe | View | 2 |
| Colliders and their readout | View | 2 |
| Trees, Blend, Sculpt, All Traits, AI Fit, Scene | Edit, then the tab | 2; what is inside a tab, 3 |
| Species list from the breadcrumb | the name at the top left | 1 |
| Grove, Landscape, Share, Two Trees, Export, the credit | Menu | 2 |
| Obstacle and pruning chip, View carving | under the top row, when there is one | 1 |
| Placing an obstacle or a cut | the same line under the top row | as before |
| Blend: weights | the bottom bar | 0 |
| Blend: breadcrumbs to each species | Menu | 2 |
| Blend: light, push, colliders | Light, Motion, View | 2 |
| Two Trees: play, scrub, time and phase | the bottom bar | 0 |
| Two Trees: jump to a phase, speed | Light | 2 |
| Two Trees: choose either tree | Trees | 2 |
| Two Trees: Frame both, zoom | View | 2 |
| Two Trees: the list of single trees | Trees, One tree in Studio | 2 |
| Two Trees: Share, Back | the bar, the top left | 1 |

New is Hide, one tap, and Show in the same corner.

## What differs from the host's design

- The five buttons are Grow, Light, Motion, View and Edit. Seed sits with Grow, since both decide which tree stands there, and Colliders with View.
- The tree is framed by turning the eye and stepping it back, never by resizing the canvas. Resizing would rebuild the render targets at every step; turning glides in a third of a second at the screen's own rate.
- On its side a phone has no height to give, so sheets stand at the right and the tree moves left.
- The name at the top left opens the species list, one tap to another tree.
- The controls are opaque instead of blurred glass. A blur over a moving picture is paid for on every frame.

## Landscape and Grove on a phone (looked at, not changed)

- **Landscape, 390 x 844.** The bottom block takes 37 % of the height. The growth progress lies over the frame-rate row. The chapter buttons are 24 px tall with labels under 12 px, the light, tree-count and wind buttons 31 px. It has Hide, but its label carries the H key.
- **Grove, 390 x 844.** The bottom block takes a third of the height and runs to the right edge. Buttons are 32 px tall and sliders 16 px. The hint names Shift, the scroll wheel and WASD. There is no way to hide the controls.

## Seen and not changed

- Just after the page opens, the picture can stand at the scale figure's legs for a moment before the tree is there. It was seen once before this change and once after.
- `tests/browser/public-library.mjs` no longer reaches its end on master, because publishing now needs a live picture and the test holds the renderer pending (`FRICTION.md`).
