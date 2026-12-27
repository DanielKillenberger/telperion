---
id: a-tree-that-stands-costs-its-worker-no-growth-memory
title: A tree that stands costs its worker no growth memory
---

## Goal

A forest of 1,024 unique trees in the browser gives back the memory that only growing needed, so that the browser comes within reach of 1.5 GB.

Owner, 26 Dec 2026, on memory: "too much memory and time per frame", and the bar for 1,000 unique trees: at most 1.5 GB in the browser.

Measured by `a-growing-forest-never-copies-itself-whole` (#397, 26 Dec 2026, landscape page, 1,024 trees, one run, MiB): the whole browser 6,349, of it the Wasm memory of the 12 tree workers 5,913. In use inside the workers are 3,327, the growth sessions kept for each tree. A worker holds 363 to 518, of which 241 to 324 is in use, because Wasm memory never shrinks. The page's own Wasm is 26.

## Acceptance Criteria

- **R1** First, before building: a table of what a kept session is made of, by part and per tree, and a list of who reads a session after its tree has reached the age asked for (`apps/landscape/landscape-worker.ts`, `landscape-pool.ts`, `landscape-growth.ts`: growing on, refining a near tree to its full mesh, leaving the forest). Sent to the host before R2.
- **R2** A tree that stands at its asked age holds no memory in a worker beyond what R1 shows is still read. If the tree is asked to grow on, it does so and is the same tree as today; the time that costs is measured and reported.
- **R3** A worker whose memory is mostly empty gives it back. Since Wasm memory cannot shrink, that means a new worker in its place. No picture is held up by it: no script task over 33 ms in 12 planting runs.
- **R4** At 1,024 trees the browser holds at most 1.5 GB two seconds after the last tree stands, and the highest moment while planting is reported. If 1.5 GB is not reached, the result says what remains and what it would take.
- **R5** The time from an empty page to the last tree is at most 5 % longer than on master, three runs each.
- **R6** Every tree is the same as on master, by the existing digest checks, at the asked age and grown on by ten years.
- **R7** The live landscape check passes (`docs/gpu-tests.md`, "Live harness proof").

## Boundaries

- Growth stays the product: every tree is still grown from its seed through the one cycle, and showing the years on the way stays possible. No shortcut that changes the tree.
- No fewer workers as the cure; that only moves the cost to waiting.
- Memory on the card (2,706 MiB) is not part of this.
- No cap on how many trees or how large.

## Decision Context

- The builder of #397 proposed both halves: let go of a settled tree's growth data, and replace a worker after its largest moment.
- `our-renderer-draws-unique-trees-inside-a-three-js-game` R7 asks for the same 1.5 GB and builds on this.
- A tree is grown again from its seed, not from a small kept state (builder, 27 Dec 2026): 73 ms at the median and 0.8 s at most, against a second form of the tree to keep right. Only its family and each year's neighbour crowns are kept.
- On a Mac memory is the sum of `footprint` over the browser's processes without the graphics process, which also holds the card's memory there.
- R4 is missed on the owner's desk (27 Dec 2026): 2,292 and 2,032 MiB two seconds after the last tree, against 1,536; master holds 9,843. The rest is the workers that grow and refine near trees for the running tour. It is not repaired here (host, 27 Dec 2026): `a-growing-tree-needs-a-fraction-of-today-s-memory` limits that work by size, lands after this one and has to prove R4 on the desk. It did, the same day: 1,328 and 1,227 MiB. R3 and R7 hold there.

Result: `.flow/evidence/a-tree-that-stands-costs-its-worker-no-growth-memory/RESULT.md`
