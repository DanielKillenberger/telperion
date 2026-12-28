---
id: packing-a-tree-for-the-page-takes-little-more-than-the-tree
title: Packing a tree for the page takes little more than the tree
---

## Goal

A large tree can be opened in a browser without its memory jumping while it is handed to the page. The live site crashed on the owner's iPhone on 27 Dec 2026; memory is the leading suspect, not proven. One random tree of the explorer (seed 1707934002, age 75) was measured by the website builder: its worker's Wasm memory stood at 811 MiB when the tree was grown and drawn small, and at 2,084 MiB after the retained tree was packed into a packet of 319 MiB. Wasm memory never shrinks, so the worker keeps the 2,084. The page then copies the packet into its own Wasm, which went to 896 MiB and stayed there.

## Acceptance Criteria

- **R1:** The measurement is repeated first from the tree's rows, kept beside this spec's evidence, with what holds the memory at its peak named by part: the grown tree, the drawn tree, the packet, and any copy or vector that doubled while growing.
- **R2:** Packing that tree raises the worker's Wasm memory by at most 1.25 times the packet's size over what the tree itself needed. If R1 shows this cannot be reached without changing the packet's format, the result says so and names what it would take; the format is not changed here.
- **R3:** What the tree itself needs (811 MiB here) is broken down in the result, with any part that is held without being read any more freed at its cause.
- **R4:** Taking the packet into the page's own Wasm holds at most one copy of it besides what is drawn, or the result names the reader that needs a second.
- **R5:** The packet's bytes are the same as before for the 12 known trees and this one, and no tree takes more instructions to build (`scripts/count_instructions.py`).
- **R6:** A test guards the peak: it fails on the state before this change.

## Boundaries

- No limit on how large a tree may grow, and no stand-in or thinned tree.
- No change to what the site does on a phone; `apps/` belongs to the website's own work.
- Native memory may improve along the way but is not a goal.

## Decision Context

- Host, 27 Dec 2026: split from the website's phone fix, which only keeps such trees off a phone's sheet. The fault lies in the engine and also costs desktops memory.
- The numbers in the goal come from the website builder's run in Chromium on Linux; R1 checks them before anything is built on them.

## Open Questions

None.

## Outcome

27 Dec 2026: all six criteria are met, shown in `.flow/evidence/packing-a-tree-for-the-page-takes-little-more-than-the-tree/RESULT.md`. The worker stays at 811 MiB where it went to 2,084, and the page at 478 where it went to 885. Whether memory crashed the iPhone is still not proven.

## Friction

- `tests/browser/studio-growth.mjs` times out: it waits for a note with the word "foliage", which the Studio no longer shows. Reported to the host; the page belongs to the website's own work.
- After a rebuild, a running dev server served the renderer's module twice under two addresses, and the memory of the unused one was read (2 MiB). Two runs. The server is started again after each rebuild; nothing to build.
- The first measuring page drew nothing, and only looking at its picture showed it. Settled here: `page.mjs` waits for whole frames and counts them.
