---
id: leaf-macro-wood-and-highlights
title: Keep supporting wood and red highlights in macro views
after: [backlit-leaf-radiometry]
---

## Goal

The Round 3 visual review found unsupported petioles and clipped red
highlights. In seed 42 oak and maple the first macro frame had curve
overrun bits 3 and zero wood triangles. Birch interior lost most of
its wood. Drawing again at the same near plane restored all three.
The browser can go idle before it consumes curve demand feedback.

## Acceptance Criteria

- Draw the supporting wood in native stills and the settled browser after
  a close camera change. Preserve per-device budgets and the idle canvas.
- Keep the shared coefficient intact. Adapt bright red transmission for
  UE ACES without changing presets or species logic. Target less than
  1% of red foliage at R=255 in the maple cluster. Preserve glowing
  lamina, darker veins and the 14 live guards.
- Inspect post-SHIP paired macros, browser and whole-tree controls.
  Record [measurements](../evidence/engine-agnostic-leaf-translucency/RESULT.md).

## Decision Context

In a live fixed-camera UE sweep, the unchanged diffuse term alone had
zero clipped pixels. With transmission enabled 10,418 pixels clipped.
At 90% input 2,168 clipped, at 80% 38 and at 75% none. Use a continuous
shoulder on strong red dominance in the engine adapter. Preserve the hue
and leave neutral, green and weak transmission unchanged.

## Friction

16 Dec 2026. Stock headless Chromium lacked a hardware adapter. Using
the installed Chromium headless shell explicitly took 15 seconds of
setup and passed the 12-preset browser harness. Keep this local
executable override on the QA workstation.
