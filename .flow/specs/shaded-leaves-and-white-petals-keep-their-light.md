---
id: shaded-leaves-and-white-petals-keep-their-light
title: Shaded leaves stay shaded, and white petals stay white
---

## Goal

Two picture tests, `lobe_shade` and `petal_white`, fail on the owner's RTX 3080 and are right to fail. Since #251 a leaf deep in its own cluster gets half of the open sky's light, and a white petal takes on the green light that leaves pass to each other. The drawing is fixed, so both tests pass as they were written.

## Acceptance Criteria

- **R1:** `lobe_shade` passes on the RTX 3080 with its test unchanged.
- **R2:** `petal_white` passes on the RTX 3080 with its test unchanged.
- **R3:** The owner's chat has seen before and after stills and agreed to the look.
- **R4:** `[inferred]` The forest path draws as before: it has no shade within a cluster and no petals.

## Boundaries

- No tolerance, expected picture or fixture changes.
- `thinning` and `prefix_lod` fail for another reason, too much cover on distant crowns, and get a pull request of their own.

## Decision Context

- **R3 was given on 23 Dec 2026:** "yes, land the leaf light fix as its own pull request."
- **The sky beside a leaf** is now cut by what its own cluster leaves of it, the same share its other light already takes.
- **A petal returns its own colour,** where a leaf returns the colour of leaf tissue.

## Open Questions

None.
