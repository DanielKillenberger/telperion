---
id: the-forest-s-fade-keeps-the-cover
title: The forest's fade from one leaf shape to the next keeps the cover
---

## Goal

A spruce shoot in the forest covers as much while it fades from one shape to a simpler one as it does before and after. Today both shapes are drawn smaller halfway and stand in the same place, so the shoot's cover drops to 0.77 of the full shoot's at 16 m.

## Acceptance Criteria

- **R1:** From 5 to 200 m the simpler shapes and the fades between them cover at least 0.95 of what the full spruce shoot does, as the mean over eight sides. The test of the distant spruce asks for it; its floor was 0.75.
- **R2:** The lowest cover from any single one of the eight sides is reported beside it.
- **R3:** At both ends of a fade exactly one shape is drawn, as before.

## Boundaries

- Only the size of two shapes during a fade changes: no leaf shape, no distance at which a fade starts, no parameter.
- Stacked on `a-leaf-is-drawn-at-the-length-its-species-gives-it`.

## Decision Context

- **24 Dec 2026, the owner's chat:** "Mend the fade so that cover stays at 0.95 or more", as a second pull request, with cover reported both ways.
- **The rule.** The two shapes were drawn at `cos` and `sin` of the way over, which keeps the sum of their areas but not what they cover, because they overlap. They are now drawn at the square roots of those.
- **The test samples a shoot evenly.** Far off, a needle is thinner than a twelfth of a pixel, and the old samples read the same shape as 0.89 at 58 m and 1.00 at 48 m. It now takes about 3,000 samples to a metre of the shoot at every distance.

## Open Questions

None.
