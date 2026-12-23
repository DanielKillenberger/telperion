---
id: every-library-tree-opens-and-turns-smoothly-in-the-browser
title: Every library tree opens and turns smoothly in the browser
---

## Goal

Every tree the library offers opens in the Studio without losing the graphics device, and turns without becoming a slide show.

Measured on 23 Dec 2026 on branch `species/two-hundred` (f23581fad, on the owner's MacBook, not pushed), production build, Chrome with WebGPU on an M3 Max, 1440 x 900 at Retina density: 4 of 191 species end in "the GPU device was lost" (70 French tamarisk, 150 Monterey cypress, 151 Western red cedar, 152 Hinoki cypress), and 30 of the others need more than 100 ms per frame while turning, the worst 1 to 2 seconds (135 Cedar of Lebanon, 132 Alpine krummholz pine, 20 Common gorse). Built-in trees are touched too: Yoshino cherry 127 ms, Scots pine 94 ms. The full table is that branch's `STUDIO.md`, evidence folder `the-library-opens-with-over-two-hundred-species`.

## Acceptance Criteria

- **R1:** The cause of the lost device is named from a run, not from reading: which pass, which buffer or how much time on the card. The cause of the slow turning is named the same way, for the worst three trees and one built-in tree. Before a fix is built, both go to the host with the numbers.
- **R2:** The four crashing species open and turn in Chrome on the M3 Max at Retina density, in three runs each.
- **R3:** On the same machine and view, no species of the 191 needs more than 50 ms per frame while turning, or the result names each one that does, its number before and after, and why.
- **R4:** At rest every tree draws as it does now: the finished still is compared before and after for the four, the worst three and three built-in species, close and whole.
- **R5:** A machine that cannot draw a tree is told so in plain words and the page stays usable; the device is never lost without a message.
- **R6:** No species branch, no tree-specific limit, and no cap on how much a tree may grow (AGENTS.md, "No artificial limits").
- **R7:** The desktop's RTX 3080 numbers for the four, the worst three and three built-in species, before and after.

## Boundaries

- The renderer, not the species: no parameter row of a species changes to make it cheaper.
- No stand-ins or impostors (owner, 22 Dec 2026).
- Publishing species belongs to `the-library-opens-with-over-two-hundred-species`.

## Decision Context

- Set by the host, 23 Dec 2026, from the owner's aim that the library opens with about 200 species and that people add their own: a tree anyone can add can hit the same crash.
- The species builder suspects how very many tiny leaves are drawn, because fewer pixels help much. Removing flowers or halving leaflets did not solve it. Neither is proven.
- 50 ms is the host's choice: about 20 pictures a second on a strong laptop. The owner may move it.

## Open Questions

- Whether one cause explains both the crash and the slow turning. R1 answers it.
