---
id: the-moving-forest-keeps-its-edges
title: The moving forest keeps its edges
after: [the-forest-keeps-its-startup-memory-down]
---

## Goal

Moving through a backlit canopy exposes light and dark dots that last
one frame. The effect is visible on distant stems and nearby grass too.
The owner asked for calm edges in a moving view on 29 December 2026.

## Acceptance Criteria

- Compare the same camera path at fixed times in still air at 2560 × 1440.
  Follow the picture's movement before measuring the part of a pixel's
  change that reverses on the very next frame. Keep the browser check.
  On the outward turn the RMS limits in 8-bit limited-range luma are 3.55
  in crowns, 1.58 on the stem bank and 1.59 on the grass.
- Hold the detail fixed to isolate the cause. Repeat with the normal
  arrival of detail. Check the stationary picture, leaves against sky
  and grass at full size. No trailing image or sudden jump in sharpness.
- Ease the same filter between two pixels when the view changes, 1.5
  pixels when only wind advances and zero when both are still. A paused
  wind clock counts as still. Keep offset captures and larger backing
  pictures independent of this filter.
- Measure the cost in memory and frame time. The moving page on the test
  card must keep a median of at most 16.7 ms with at most 5% over 20 ms.
  One live drawing supplies the displayed picture.

## Decision Context

The host requested a stack on #566 because both changes use the last
colour target. Keep the underlying samples and the grade. Try spatial
reconstruction in display light first. If it has to depend on movement,
ease it over about a third of a second. [Measurements](../evidence/the-moving-forest-keeps-its-edges/RESULT.md).

## Review refinements

The projected view determines movement. Keep the ramp across a canvas
resize and bridge updates from a 30 Hz pointer on a faster display.
Offset reference draws neither advance nor use this ramp. The retained
browser check starts with the loaded stand, just as the existing capture
helper does. It locks selection for its fixed-detail comparison and
leaves it free for the page's normal upload path.

On 30 December the host selected the intermediate width for wind alone
from four simultaneous views of the same breeze. Leave the still-air
walking limits unchanged and keep a single transition with no history
of earlier pictures.
