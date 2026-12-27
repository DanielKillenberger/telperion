---
id: the-grown-trees-steps-are-measured-in-parts-of-ten-minutes
title: "The grown trees' steps are measured in parts of ten minutes"
after: [a-norway-spruce-is-as-full-as-a-healthy-one-in-the-open]
---

## Goal

`STEPS_TREES="webgpu norway-spruce" npm run test:three -- three-steps` holds the card for about 50 minutes. If the card fills up on the way, the whole run is lost. Afterwards the same check runs in parts of at most ten minutes, a failed part costs one tree, and every reading and every bound stays.

## What is known

- Measured on 27 Dec 2026 on the RTX 3080, ten trees each: the spruce at 25 years took 383 s with WebGL and 772 s with WebGPU, the one at 40 years 1,158 s and 2,264 s. Unreal held part of the card meanwhile.
- `three-steps.page.mjs` draws the reference tree at 480 pixels a metre in tiles of 2,048 pixels, and each tile draws the whole tree again. Counted from the code: 25 tiles a view at 40 years, about 9,400 drawings of the whole tree in the run. At 25 years it is 9 tiles and about 2,800.
- With tiles of 4,096 pixels the count is 9 tiles and about 3,200 drawings at 40 years, 4 and about 1,600 at 25. That needs about 0.8 GB more of the card, by calculation.
- That WebGPU run ran out of memory on the card. Three.js reported it to the console and went on, and the readings came out as NaN or Infinity on some of the trees.
- The trees of a run are independent. Only the bounds on the mean need all ten.
- Unknown until measured: whether both tile sizes read the same, and the times with the larger one. The builder of the spec named above measures both and adds them here.

## Acceptance Criteria

- **R1:** One tree read with both tile sizes, on both renderers, gives the same cover, outline and brightness to 0.1 percentage points. If not, the tiles stay and only the parts are built.
- **R2:** A run can be asked for some of a species' ten trees. Each finished tree is kept, and a last command that draws nothing judges all ten with the bounds of today.
- **R3:** A kept tree counts only for the commit, the renderer and the settings it was read with. A changed tree, page or package is read again.
- **R4:** A tree whose drawing reported a graphics error, or whose reading holds a value that is no number, is not kept. The run says "inconclusive", names the tree, and fails.
- **R5:** No part of the spruce, at either age, takes more than ten minutes on the RTX 3080 with either renderer. The measured times stand in `docs/gpu-tests.md`.
- **R6:** What CI draws, its parts and its bounds stay as they are.

## Boundaries

- No bound moves, no tree or step is left out, and the reference stays as sharp as it is.
- Reading one reference for several near steps is not part of this: the camera stands at another distance for each, so the reading would change.

## Decision Context

- 27 Dec 2026, host: 50 minutes is too long for one block on a shared card. Larger tiles after a comparison, and parts by tree, belong in the test itself.

## Open Questions

None.
