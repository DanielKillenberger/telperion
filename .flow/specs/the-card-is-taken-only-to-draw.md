---
id: the-card-is-taken-only-to-draw
title: The tree maker takes the graphics card only to draw
after: [the-fit-gives-no-tree-a-second-leader]
---

## Goal

No program waits for the graphics card while the tree maker grows a tree.

## What is known

The picture of all starts (`views::gallery`) took the card once and then grew each start while it held it. `tune serve --learn` draws that picture at its end, and so does the first agent of a new generator. With a 55 m tree among the starts, every other program on the computer stood still meanwhile (host's measurement, 29 Dec 2026). The looks at a tree being made already grow first and then take the card.

## Acceptance Criteria

- **R1** The starts are grown before the card is taken. They are drawn a row of five at a time, so that a picture of thirty starts waits its turn six times and not thirty, and no more than five grown trees stand in memory.

## Boundaries

- One row, not one turn for them all: thirty grown trees would need the memory of thirty.
