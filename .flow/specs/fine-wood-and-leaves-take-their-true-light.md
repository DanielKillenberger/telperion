---
id: fine-wood-and-leaves-take-their-true-light
title: Fine wood and leaves take their true light
after: [the-landscape-is-a-forest-worth-filming-live-in-the-browser]
---

## Goal

In backlight a shoot can look like wire. Across the creek the shaded
layers of a crown merge. Restore the area of fine wood and the light
differences the grown leaves already carry, for every tree.

## Acceptance Criteria

- R1. At four samples keep a widened shoot continuous but let it cover
  only its physical share. Check a slow move in still air and wind against
  a much finer reference. Mean brightness of the hanging spray must be
  within a few percent, with no increase in flicker or visible crawling.
  Keep shadow coverage unchanged. No sorting or extra overdraw.
  Compare the finished hanging spray directly with physical width alone.
- R2. At every distance use each leaf's sky opening and the light passed
  through neighbouring foliage for indirect illumination. Preserve the
  direct light. Read form in the nearer beech and the crowns on the right,
  reserving values below about 8 of 255 for crevices.
  Compare sky share, extended near shade and a gentler combination at
  both poses. Count the same canopy blocking only once.
- R3. Check Studio, the growing valley and the creek. Compare the same
  crops and a short moving view before review. Explain how three.js and
  Unreal handle the two causes. Keep the moving creek at 2560 × 1440
  within 16.7 ms median and 5% over 20 ms with no more memory.

## Boundaries

No change to leaf grouping, growth, species, wind, camera, shadows,
other renderers or scene parameters.

## Decision Context

The host requested this draft stacked on #515 at 7e056653e on 29 Dec
2026, before that change lands. In the frozen study, restoring physical
width changed 20% of a hanging spray by over ten levels. Brightening
young wood changed 3.6%. Sky weighting separated shaded foliage from 74
and 58 to 66 and 41. Keep the difference while easing the darkest shade.

| Check | Evidence |
| --- | --- |
| Width | Moving four-sample view and supersampled physical reference |
| Shade | Same stand and light from both banks |
| Cost | [Measurements](../evidence/fine-wood-and-leaves-take-their-true-light/RESULT.md) |
