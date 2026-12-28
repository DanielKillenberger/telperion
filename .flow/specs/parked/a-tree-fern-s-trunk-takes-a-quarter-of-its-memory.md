---
id: a-tree-fern-s-trunk-takes-a-quarter-of-its-memory
title: "A tree fern's trunk takes a quarter of its memory"
after: [a-tree-fern-s-coarse-steps-take-over-as-near-as-other-trees-do]
---

Draft, not ready: the host has not set its bars.

## Goal

A tree fern's leaves take 0.1 MB a plant on the card and its wood 1.1 to 1.8 MB. Most of that is the mat of fibre and the bases of fallen fronds, which are stored and drawn as limbs of their own. They are stored once for many plants, or as a surface, so a wood of ferns is bounded by what is seen of it.

## Acceptance Criteria

- **R1** [inferred] A hundred tree ferns hold 45 MB of wood or less on the card, where they hold 108.
- **R2** [inferred] One plant's wood is 6,000 triangles or fewer at 50 m, where it is 11,680.
- **R3** [inferred] The trunk looks as accepted at 3 m and at 10 m, beside today's picture.
- **R4** [inferred] The 12 shipped trees are the same to the pixel, the date palm with its leaf bases among them.

## Boundaries

- No species branch. Fibre and leaf bases stay grown organs with their own seed.
- The leaves' cost is another spec's.

## Decision Context

Measured on 28 Dec 2026 on an Apple M3 Max, seed 1 and on.

| Ferns | Wood | Without fibre | Without fibre and leaf bases | Leaves |
|---|---|---|---|---|
| 100 | 108 MB | 76 MB | 44 MB | 11.8 MB |
| 200 | 351 MB | 350.5 MB | 286 MB | 21.1 MB |
| 300 | 378 MB | | | 30.4 MB |

The step between 100 and 200 is a buffer that grows by doubling, so 200 says little about one plant.

| One plant's wood, triangles | 3 m | 10 m | 30 m | 50 m |
|---|---|---|---|---|
| All | 105,771 | 36,702 | 15,325 | 11,680 |
| Without fibre and leaf bases | 88,838 | 25,730 | 8,837 | 5,192 |

Trunks and stalks take 4.6 ms of the 30.8 of thirty ferns at eye height, and 7.7 of the 50 of a hundred.

## Open Questions

- Is one fibre stored once and placed many times, as a leaf is, or do fibre and bases become relief of the trunk's own surface beyond a few metres? *(owner: host)* Neither was tried.
- What bars does the host want for R1 and R2? The numbers above are what is left when fibre and bases cost nothing.
