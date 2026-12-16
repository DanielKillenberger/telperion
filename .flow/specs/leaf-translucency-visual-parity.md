---
id: leaf-translucency-visual-parity
title: Preserve backlit needles and compare leaf faces under equal light
after: [engine-agnostic-leaf-translucency]
---

## Goal

Resolve the first independent visual veto on PR 251. Keep the same
botanical rows, transmission coefficient, atlas, draw passes and UE graph.

## Acceptance Criteria

- Reproduce the seed-42 backlit spruce crop at (525,545), 65×20. Restore
  dark green needles in both browser and native Studio. Check birch, oak,
  maple, streamed forest, volumetric contrast and exact zero-light black.
- Eliminate the false shadow on the 10 cm oak tip without disabling tree
  shadowing. Inspect both faces and a separate backlit exposure.
- Verify face identity with red upper and blue lower pigment controls in
  both engines. Rotate the sun with the camera to compare the faces.
- Repeat cross-family review, 14 live UE checks, post-SHIP gallery and
  [paired measurements](../evidence/engine-agnostic-leaf-translucency/RESULT.md).

## Decision Context

The veto crop reproduced at median (1,3,1) with 68.1% of pixels at most
10 in all channels. Adjacent foliage and ground can return light even
when the leaf is in shadow. The neutral reflection of this broad field
uses the cosine-weighted Schlick average, faded out for a disabled coating.

A diagnostic draw encoded screen occlusion, contact and sun map in RGB.
Only sun map visibility dropped at the tip. The visible mesh curls while
its shadow caster stays uncurled. Evaluate shadow visibility at that
caster, keeping the screen-space tests on the visible mesh. The old
tip box had 1.94% and 2.40% sub-55 gray pixels. Face markers independently
confirmed both signs. The old lower shot had the sun behind it.

Regression bounds for the fixed framing allow some branches in the
spruce crop (under 15% dark, median green over 30 and dominant) and
under 0.5% dark tip pixels. These are image checks, never growth limits.

## Friction

15 Dec 2026. The offscreen batch exited 143 after saving both birch
shots. Resuming at spruce with the existing per-preset command cost
about 15 seconds and preserved all earlier captures. Cause unknown.
