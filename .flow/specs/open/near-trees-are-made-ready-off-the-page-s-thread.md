---
id: near-trees-are-made-ready-off-the-page-s-thread
title: "Near trees are made ready off the page's thread"
---

## Goal

In the browser our forest's slowest pictures come from the page's own thread. Taking in the finer mesh of a near tree decodes it in one piece of 40 to 60 ms, and the wind of 16 near trees costs about 4 ms of script in every picture; without near trees the script takes 2.3 ms. While planting from the ground view this gave 123 pictures over 33 ms, against 4 with nothing planted (prototype of 25 Dec 2026, 1,000 trees; `RESULT.md` on branch `prototype/native-trees-in-three`).

## Acceptance Criteria

- **R1:** The finer mesh of a near tree is decoded and prepared in a worker, and handed to the card in slices, so that no single step of it holds the page's thread for more than 4 ms on the owner's machine. The tree shows its coarser state until the finer one is whole; nothing flickers or goes missing.
- **R2:** The wind of near trees costs the page's thread at most 1 ms in a picture with 16 of them, by moving the work to the card or a worker. The sway looks as it does today, shown in a short clip side by side.
- **R3:** With 1,000 trees and the camera turning, script time at 99 % is under 8 ms from the high camera and from the ground, on a processor with nothing else running.
- **R4:** Planting one tree after another while the camera stands on the ground adds no picture over 33 ms that comes from script; before and after are counted on the same run.
- **R5:** A removed tree frees its memory in the worker as well (today 3 to 4 MB stay per tree), shown by planting and removing 500 trees.
- **R6:** The native forest draws as before, the landscape page passes its live check, and review and gate are green.

## Boundaries

- Not here: card time, leaf shading, detail limits and grouping.
- No fewer near trees and no lower detail to reach a number.
- No reliance on `SharedArrayBuffer`, because it needs special headers that a game's host may not send; if it turns out to be the only way, the builder asks the host.

## Decision Context

- Written by the host on 25 Dec 2026 from the prototype's measurements. It is needed for our renderer inside three.js and helps the landscape page by itself.
