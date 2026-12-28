---
id: a-page-that-has-never-drawn-a-tree-draws-one-soon
title: A page that has never drawn a tree draws one soon
---

## Goal

A visitor who has never opened a Telperion page waits for the graphics driver to compile its shaders before the first tree appears. A second visit is quick, because the driver keeps them. Every check of ours runs on a machine that has them already, so none shows the first visit.

Measured on 28 Dec 2026 with an RTX 3080 (driver 620.85.02), a Ryzen 9 5950X and headless Chromium 153, other work running beside it:

| The landscape's first tree | Driver has no shaders | Driver has them |
| --- | --- | --- |
| master at #496 | 7.1 and 6.5 s | 1.5 to 1.7 s |
| with the pine's layered bark (#498) | 7.4 and 7.3 s | 1.9 to 2.0 s, one first load 3.7 s |

The landscape's own check allows 5 s (`tests/browser/landscape.mjs`). It passes only where the driver has the shaders. That is so without the new bark too.

A second wait comes when a forest gets its first tree with shedding bark, such as a Scots pine. Its wood shaders are compiled then, and the next frame waits for them. In our own renderer, outside the browser and with the driver's store off, that takes:

- 3.5 to 6.5 s for shedding bark as on master;
- 5 to 8 s with the layered bark.

What was tried in #498: a page's bark map was compiled twice over, and is now compiled once (about 2.7 s to 1.3 s). Calling the wood's surface once from a loop cut its compile from 7.1 to 4.2 s with equal pictures, but drew a near plane tree 48 % slower, so it was dropped.

## Acceptance Criteria

- **R1 The first visit is measured.** One command starts the landscape with an empty shader store and gives the time to the first tree, and which programs the time went to.
- **R2 The first tree comes soon.** With an empty store it appears within a time the owner sets, on the machine above.
- **R3 No frozen frame.** A shedding tree planted into a running forest does not stop the picture while its shaders compile.
- **R4 Nothing is paid for it later.** Near and far frames cost what they did, and the pictures are the same.

## Boundaries

- No limit is changed here: the check keeps its 5 s until R2 is settled.
- Time to grow a tree and to load the page's files is not part of this.

## Decision Context

- Written from what the bark work measured in #498. Parked: nobody has asked for it to be built.

## Open Questions

- How long may a first visit take?
- May a tree stand in plainer bark until its own is compiled? The principles forbid a fallback, so this is the owner's to decide.
- How long is it on a laptop, a phone, and on AMD, Intel and Apple hardware? Unknown.
