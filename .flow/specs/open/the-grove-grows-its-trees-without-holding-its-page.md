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
- **R3:** The eight trees, when all have arrived, are the same as before: same seeds, and the same picture when each view is opened fresh.
- **R4:** The time to the first visible tree and to all eight is measured before and after, and neither gets longer.
- **R5:** A tree arrives without a flash or a hole. Checked in the live page with the camera moving.

## Boundaries

- No change to the growth or to the look of a tree.
- The code of the home page and of the Landscape is not touched. Their trees come through the one worker path, so the repair of its lost leaf data (Decision Context) reaches their leaves too.

## Decision Context

- The builder of the freeze fix found and measured this and proposed the workers as the remedy. They do not fit unchanged: three small changes to the renderer were needed, below.
- A tree sent by a worker lost its leaf's cross sections on the way, so the renderer guessed where some corners of a leaf go as it changes shape (up to 6.2 cm off on the oak), and the near oak of the close-up was another picture. The worker format now carries them, at 92 to 204 bytes a leaf shape. This changes the leaves of the Landscape's and the Studio's (the home page's) trees to those of a tree grown on the page. The repair stays in: one worker path, and it makes the leaves right everywhere (host, 27 Dec 2026).
- A streamed tree whose detail is ready was drawn near from 0.55 of the near height, which is meant to begin a glide. Where the page glides nothing, as the Grove does, it now waits for the near height, as a tree grown on the page does.
- A view reached from a nearer one may differ from before (118 pixels of the wide view after the opening view, at most 25 of 255): the old Grove kept drawing the twigs of a tree it had drawn near. A view must not depend on where the camera was before, so the new one is right, and a flag to keep a leftover is machinery nobody asked for. The review's finding on it is declined and R3 worded accordingly (host, 27 Dec 2026).
- A tree's place in the forest sets its leaves apart from the next one's, so the trees are placed in the layout's order, whichever worker finishes first.
- The Grove shows how many leaves its trees bear, which the page used to read from the tree it grew; the forest now tells it of a packed one.

## Open Questions

None.
