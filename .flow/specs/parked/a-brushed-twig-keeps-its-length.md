---
id: a-brushed-twig-keeps-its-length
title: A brushed twig keeps its length
---

## Goal

A twig pushed by a hand is drawn out by about 5 %, more the further it reaches. It should bend and keep its length.

## Acceptance Criteria

- **R1** The longest twig of each of 16 oaks is brushed and its drawn length stays within 1 %.
- **R2** The wind and the frame time stay as they are.

## Boundaries

- The touch only, not the wind's law.

## Decision Context

- Measured 29 Dec 2026: 5.2 % on 16 oaks, 5.3 % on 192, and the same at equal reach before the twig strength law. The solver keeps each line's length, but a side twig that stands across such a line is carried by several lines, each turned by its own amount, and is drawn out between them.

## Open Questions

- Whether a side twig can follow one line only without a break at its foot.
