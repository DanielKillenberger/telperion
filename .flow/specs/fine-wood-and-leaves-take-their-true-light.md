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
  Keep shadow sampling unchanged. No sorting or extra overdraw.
  Compare the finished hanging spray directly with physical width alone.
  Test the tapered Studio shoot and eight streamed shoots against two
  independent patterns at 64 samples. Keep the old threshold wherever
  both the physical control and the product support it. Else check every
  row against the control's light, with no blank rows. Check each row's
  greatest jump in a slow pan and in wind. Show failures for the old
  dark lines, the first dotted trial and missing tips. Resolve both
  controls to the display before reading. Use the same pixels for the
  pair and all three views. A shoot that cannot fit fails. Reject an
  extra jump of about 0.009 at the centre and across a pixel border.
  Require positive loss on every expected row in all three images.
  Check a taper across the minimum width, dead wood and a twig split
  between two gathered levels against the same physical control.
- R2. At every distance use each leaf's sky opening and the light passed
  through neighbouring foliage for indirect illumination. Preserve the
  direct light. Read form in the nearer beech and the crowns on the right,
  reserving values below about 8 of 255 for crevices.
  Compare sky share, extended near shade and a gentler combination at
  both poses. Count the same canopy blocking only once. Apply the new
  weight to sky alone. A downward-facing leaf over fixed ground keeps
  the ground return's original exposure and ambient shade.
- R3. Check Studio, the growing valley and the creek. Compare the same
  crops and a short moving view before review. Explain how three.js and
  Unreal handle the two causes. Keep the moving creek at 2560 × 1440
  within 16.7 ms median and 5% over 20 ms with no more memory.

## Boundaries

No change to leaf grouping, growth, species, wind, camera, shadow sampling,
other renderers or scene parameters.

## Decision Context

The host requested this draft stacked on #515 at 7e056653e on 29 Dec
2026, before that change lands. In the frozen study, restoring physical
width changed 20% of a hanging spray by over ten levels. Brightening
young wood changed 3.6%. Sky weighting separated shaded foliage from 74
and 58 to 66 and 41. Keep the difference while easing the darkest shade.

The owner on 29 Dec 2026 said “physical twig width is SO much better”.
The host accepted the continuous handoff between the gathered twig and
its own shoot. Both the shadow and the colour draw lose the duplicate
strip at the edge of a wide view. Only the colour draw weights the light
by physical width. The quiet timing and peak memory comparison follow
review, in the slot reserved by the host.

After the gust failed, the host approved the common measurement window
on 29 Dec 2026. The trace and both earlier readings are in the evidence.
The zero excess limit and the brightness and width checks stand.

Known gap, 29 Dec 2026. A shoot with no counterpart at the next level
can look too dark during the split. It failed a separate two-shoot
draw. The host declined a more complex composite while the moving
creek held its limits for brightness and flicker. See the
[handoff measurements](../evidence/fine-wood-and-leaves-take-their-true-light/RESULT.md#known-gap-from-the-second-review-contracts-s3).

Three.js uses mesh widths and neighbour light. Missing the new sky weighting is a known gap.
Unreal uses mesh widths, native light and subsurface scattering, with sky occlusion bounded below at 0.12.

| Check | Evidence |
| --- | --- |
| Width | Moving four-sample view and supersampled physical reference |
| Shade | Same stand and light from both banks |
| Cost | [Measurements](../evidence/fine-wood-and-leaves-take-their-true-light/RESULT.md) |
