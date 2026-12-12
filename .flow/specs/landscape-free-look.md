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

## Results

Landscape now turns around the eye, dollies along the view and translates both points together for pan, flight and terrain correction. The desktop hint names the controls. Grove keeps orbit by default. A return to the tour now follows the shorter yaw arc and stays continuous as the destination moves through the opposite heading.

The live drag moved the eye less than 10⁻¹³ m, down from 17.43 m. All eight camera tests and three competition tests passed, as did TypeScript. Independent Main Codex review found a Grove floor clamp regression and a half-turn tour flip. Both reproduced in tests and both were fixed. The second round returned SHIP on `89608bef4`. Only evidence and spec text follow that review. The PR reports the full gate on the final commit.

## Friction

The embedded browser had no WebGPU adapter. The queued Vulkan reproduction waited one 30-second admission interval and the guards waited a minute behind live QA. Use the scripted runner for telemetry. These are local operational issues and require no repository change.
