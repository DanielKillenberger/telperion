---
id: a-large-tree-arrives-without-stopping-the-page
title: A large tree arrives without stopping the page
---

## Goal

When the page takes in a very large grown tree it stands still for about 1.6 s (measured 27 Dec 2026 on the desk with the tree c_s8uyb6-c7ph at age 75, a packet of 319 MiB; see the result of packing-a-tree-for-the-page-takes-little-more-than-the-tree). After this, a visitor can go on turning and tapping while such a tree arrives.

## Acceptance Criteria

- **R1:** The 1.6 s are split into their parts by measurement (reading, clusters, buffers, first draw), for the heavy tree and for three ordinary species.
- **R2:** The longest gap between frames while a tree is taken in is at most 50 ms on the desk for all of them, and the time until the tree stands does not grow by more than a tenth.
- **R3:** The page's memory does not rise above what it takes today.
- **R4:** The pictures are the same to the byte.
- **R5:** Twelve new trees of the explorer stand within 4 s in the middle of ten sheets, on this machine when it is quiet (6.6 s on 27 Dec 2026 at load 25).
- **R6:** The explorer's likeness also weighs a tree's outline, so that at most 1 of 12 trees on a sheet reads as a known kind, judged by eye on 10 sheets, and checked on the 49 pairs the likeness was checked on.

## Boundaries

- No change to growth or to the packet's meaning.
- The Studio and the landscape share one way of making a tree ready; no second one is written.
- No tree is thinned or refused for its size.

## Decision Context

- Host, 28 Dec 2026: parked. It concerns the heaviest trees only as far as is known; ordinary species are measured first (R1), and if none of them stops the page noticeably this stays parked.
- Host, 28 Dec 2026: R5 and R6 come from a-very-large-tree-does-not-stop-the-studio, which asked for the same thing and is closed in favour of this one. That spec's text holds what was measured on 27 Dec 2026.

## Open Questions

- How long ordinary species stop the page is unknown.
