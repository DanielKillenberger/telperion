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
- 25 Dec 2026, host on the design: the wind of all near trees steps in one worker of its own and is drawn one picture late. A tree goes resident only with its own pose, a late answer never reaches another tree, a late request covers the whole time passed, and stills can wait for an exact time. R5 is shown in the worker; removing a tree from the picture belongs to the three.js spec.
- 25 Dec 2026, host on R4: the picture that a growing forest array still costs ships as R4's open rest and gets its own spec, `a-growing-forest-never-copies-itself-whole`. Numbers: `.flow/evidence/near-trees-are-made-ready-off-the-page-s-thread/RESULT.md`.
- 25 Dec 2026, builder: 1,024 trees stand for R3's 1,000, because the page offers 256 and 1,024.

## Friction

Five entries, in the evidence folder's `FRICTION.md`:

- The base checkout with borrowed `node_modules`: no change; a second checkout installs its own, and the driver stops on a page error.
- 1,024 trees need 10 GB (14 GB on master): the driver's header says so.
- Waiting for the card alone: settled by the queue's ranks (#382).
- The shell guard refusing scratch work: a setting of the owner's machine, reported and not specced.
- A port another checkout's server held: proposed for the host, one line in a script that serves and measures: refuse a port that already answers.
