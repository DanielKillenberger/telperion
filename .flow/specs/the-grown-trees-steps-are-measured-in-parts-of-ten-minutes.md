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

- 28 Dec 2026, host, in the same change: the lock on the card is taken for one tree at a time where a setting names its file, and `release:check` hands it on; `test:three -- --newest` goes on after a red suite; the refusal of the bark's old name points to `engine.open`; a line on white WebGPU screenshots.
- A part is one tree, not a number of minutes: the card is free for others after each, and a failed one costs only itself.
- **What took the time was drawing past the picture.** Every tile was as large as the largest, so the last ones reached far beyond the tree, and larger tiles alone made it slower (WebGL 27 to 35 s for a tree of 25 years, WebGPU 58 to 70 s). Cut evenly, a tree takes 19 s with WebGL at either size, and with WebGPU 34 s at 2,048 pixels and 24 to 27 s at 4,096.
- What CI draws goes through the same tiles; its two trees print the same figures as before.

## Outcome

- **R1:** one spruce of 25 years, both tile sizes, before and after the even cut, both renderers: cover, height and outline the same, light within 0.02 points. The card's runs use 4,096. Compared on one age only.
- **R2, R3, R4:** `STEPS_SEEDS`, `scripts/steps-kept.mjs` and its test. Ten spruces of 25 years were read with WebGL, each waiting its turn for the card, and `STEPS_SEEDS=none` gave the same verdict from the kept ones in a second.
- **That verdict is red, and not by this change.** In the step of 3.20 m the spruce from above is 86.5 % as bright, bound 87 %, mean of the nine trees that have the step. One of them reads 84.78 % with the old code and the new, so the trees of master miss it. No bound was moved; the host has it for the release.
- **R5:** the longest part is one spruce of 40 years with WebGPU, 188 s. The table is in `docs/gpu-tests.md`. Of the 40-year trees two were read with each renderer, tree 0 among them, which is the longest because it alone is read in every step.
- **R6:** the birch and the spruce of nine years print the same figures as master's run.
- **Left open:** a full judgement of the seven grown trees. It runs once on the last commit before the release, as the host decided for `release-0-7-0-is-rehearsed`.

## Friction

- The card's lock is taken in turn, and other jobs hold it for minutes: a tree of half a minute waited up to nine minutes, and ten of them took 40. Not mended here; a job that holds it for less helps everyone, as this change now does.
- A kept tree counts for its commit alone, so a formatting fix threw one away. That is what R3 asks for.
