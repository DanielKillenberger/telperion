---
id: landscape-free-look
title: Turn the landscape camera in place for close tree inspection
after: [continuous-tree-space-r3]
---

## Goal

The operator approved the R3 picture, 12.57575 ms mean and 1,098.06 MiB allocation as shipped, leaving GPU and Far-tree work for follow-up. On the live Creekside view, a 90 px right and 38 px up drag moved the eye 17.43 m. Let the viewer aim in place.

## Acceptance criteria

- Pin the landscape eye while dragging left. Preserve the view distance, yaw and pitch through pose conversion, including steep canopy and creek views. Stop at ±82 degrees.
- Dolly along the look ray without changing focus distance. Right-drag and Shift+drag pan together with the eye. Fly along the camera axes, respecting terrain clearance and returning to the tour. Preserve Grove's default orbit.
- Update the free-flight hint. Exercise the pure controls and the actual landscape, verify typing and 256-tree Vulkan streaming with no errors and moving p95 at most 17 ms. Keep R3 captures intact.
- Obtain independent review, run the full gate and open a PR against master. Leave merge to the coordinator.

## Evidence

See the [camera proof](../evidence/continuous-tree-space-fidelity/SUMMARY.md#landscape-free-look).
