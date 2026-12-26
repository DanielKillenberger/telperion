---
id: the-grove-grows-its-trees-without-holding-its-page
title: The Grove grows its trees without holding its page
---

## Goal

A visitor to the Grove can scroll and click from the first moment. Today the page grows its eight trees on its own page thread, on every visit, in pieces of 0.4 to 1.3 s; the longest task took 2.8 s on master, measured on 27 Dec 2026 under a load of about 50 on 32 threads.

The host asked for this when the first-visit browser freeze was fixed. That fix removed the wait for the graphics process and left this one, which holds only the Grove's own tab.

## Acceptance Criteria

- **R1:** The first-visit test of the freeze fix also fails on the Grove's longest page-thread task. The limit is set from the figure the Landscape reaches in the same run, and the test is red on the base.
- **R2:** The Grove's trees grow in workers, through the code the Landscape already uses. No second worker path is added.
- **R3:** The eight trees, when all have arrived, are the same as before: same seeds, same picture.
- **R4:** The time to the first visible tree and to all eight is measured before and after, and neither gets longer.
- **R5:** A tree arrives without a flash or a hole. Checked in the live page with the camera moving.

## Boundaries

- No change to the growth or to the look of a tree.
- The home page and the Landscape are not touched.

## Decision Context

- The builder of the freeze fix found and measured this and proposed the workers as the remedy. That they fit the Grove unchanged is not checked yet.

## Open Questions

None.
