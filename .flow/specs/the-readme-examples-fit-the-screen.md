---
id: the-readme-examples-fit-the-screen
title: The README examples fit the screen
after: [the-readme-shows-the-release]
---

## Goal

Help readers inspect the oak and reproduce the cherry example after the first-use check on #619.

## Acceptance Criteria

- **R1** Label the custom cherry and stylized spruce cones. Give the Studio fruit settings and describe how to pan before zooming in on bark.
- **R2** Frame oak seeds 3 and 4 and leave room around the cut face on phones. Redraw the oak, forest and cut when the browser changes size.

## Boundaries

Keep the pasted page small. No changes to the gallery, presets, engine or Studio.

## Decision Context

Daniel requested this follow-up in the same PR, with Astra building and separate Opus QA, skipping code review. The gallery script customizes both presets. The original oak kept a 375 × 812 canvas after resizing to 1280 × 900. Seed 4 lost its top on desktop and the cut face crossed the left edge on a phone. A shared resize handler fits the camera to the shorter side and calls the current draw function.

## Outcome

[Packed examples and visual checks](../evidence/the-readme-examples-fit-the-screen/RESULT.md) passed on 31 Dec 2026. The host handles the Opus recheck.
